use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use smol::Timer;
use smol::future;
use smol::io::{AsyncReadExt, AsyncWriteExt};
use smol::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, Stdio};

use crate::errors::{Phase, RunnerError};

pub const RUN_TIMEOUT: Duration = Duration::from_secs(2);
pub const COMPILE_TIMEOUT: Duration = Duration::from_secs(30);
pub const OUTPUT_CAP: usize = 64 * 1024;

const READ_CHUNK: usize = 8 * 1024;

pub struct ProcessRequest {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub stdin: Vec<u8>,
    pub timeout: Duration,
    pub output_cap: usize,
}

#[derive(Debug)]
pub struct ProcessOutput {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub exit_code: i32,
}

static NEXT_TEMP_ID: AtomicUsize = AtomicUsize::new(0);

pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    pub fn create(prefix: &str) -> io::Result<Self> {
        let base = std::env::temp_dir();
        loop {
            let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
            let path = base.join(format!("rustyleet-{prefix}-{}-{id}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self { path }),
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(err),
            }
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

struct Shared {
    child: Mutex<Option<Child>>,
    total: AtomicUsize,
    exceeded: AtomicBool,
    stdout: Mutex<Vec<u8>>,
    stderr: Mutex<Vec<u8>>,
    output_cap: usize,
}

impl Shared {
    fn kill(&self) {
        if let Some(child) = self.child.lock().unwrap().as_mut() {
            let _ = child.kill();
        }
    }
}

async fn write_stdin(
    stdin: Option<ChildStdin>,
    data: Vec<u8>,
    shared: &Shared,
) -> Result<(), RunnerError> {
    let Some(mut stdin) = stdin else {
        return Ok(());
    };
    let result = match stdin.write_all(&data).await {
        Ok(()) => stdin.close().await,
        Err(err) => {
            let _ = stdin.close().await;
            Err(err)
        }
    };
    match result {
        Ok(()) => Ok(()),
        Err(err)
            if shared.exceeded.load(Ordering::SeqCst)
                || matches!(
                    err.kind(),
                    io::ErrorKind::BrokenPipe | io::ErrorKind::ConnectionReset
                ) =>
        {
            Ok(())
        }
        Err(err) => Err(RunnerError::Io(err)),
    }
}

async fn read_pipe<R: smol::io::AsyncRead + Unpin>(
    pipe: Option<R>,
    shared: &Shared,
    is_stdout: bool,
) -> Result<(), RunnerError> {
    let Some(mut pipe) = pipe else {
        return Ok(());
    };
    let mut buf = [0u8; READ_CHUNK];
    loop {
        let n = match pipe.read(&mut buf).await {
            Ok(0) => break,
            Ok(n) => n,
            Err(_) if shared.exceeded.load(Ordering::SeqCst) => break,
            Err(err) => return Err(RunnerError::Io(err)),
        };
        let new_total = shared.total.fetch_add(n, Ordering::SeqCst) + n;
        if new_total > shared.output_cap {
            shared.exceeded.store(true, Ordering::SeqCst);
            shared.kill();
            break;
        }
        let sink = if is_stdout {
            &shared.stdout
        } else {
            &shared.stderr
        };
        sink.lock().unwrap().extend_from_slice(&buf[..n]);
    }
    Ok(())
}

async fn run_inner(
    shared: Arc<Shared>,
    stdin_data: Vec<u8>,
    stdin: Option<ChildStdin>,
    stdout: Option<ChildStdout>,
    stderr: Option<ChildStderr>,
) -> Result<ProcessOutput, RunnerError> {
    let wait_status = async {
        let status = {
            let mut guard = shared.child.lock().unwrap();
            let child = guard.as_mut().expect("child handle present");
            child.status()
        };
        status.await.map_err(RunnerError::Io)
    };
    let readers = future::zip(
        read_pipe(stdout, &shared, true),
        read_pipe(stderr, &shared, false),
    );
    let writer = write_stdin(stdin, stdin_data, &shared);
    let ((stdin_res, (stdout_res, stderr_res)), status_res) =
        future::zip(future::zip(writer, readers), wait_status).await;
    stdin_res?;
    stdout_res?;
    stderr_res?;
    let status = status_res?;
    if shared.exceeded.load(Ordering::SeqCst) {
        return Err(RunnerError::OutputLimitExceeded {
            phase: Phase::Run,
            limit_bytes: shared.output_cap,
        });
    }
    let stdout = std::mem::take(&mut *shared.stdout.lock().unwrap());
    let stderr = std::mem::take(&mut *shared.stderr.lock().unwrap());
    Ok(ProcessOutput {
        stdout,
        stderr,
        exit_code: status.code().unwrap_or(-1),
    })
}

pub async fn run_process(req: ProcessRequest) -> Result<ProcessOutput, RunnerError> {
    let ProcessRequest {
        program,
        args,
        cwd,
        stdin,
        timeout,
        output_cap,
    } = req;
    let mut cmd = Command::new(&program);
    cmd.args(&args)
        .current_dir(&cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let mut child = cmd.spawn().map_err(RunnerError::Io)?;
    let stdin_pipe = child.stdin.take();
    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();
    let shared = Arc::new(Shared {
        child: Mutex::new(Some(child)),
        total: AtomicUsize::new(0),
        exceeded: AtomicBool::new(false),
        stdout: Mutex::new(Vec::new()),
        stderr: Mutex::new(Vec::new()),
        output_cap,
    });

    enum Outcome {
        Done(Result<ProcessOutput, RunnerError>),
        TimedOut,
    }

    let operation = run_inner(shared.clone(), stdin, stdin_pipe, stdout_pipe, stderr_pipe);
    let outcome = future::or(async { Outcome::Done(operation.await) }, async {
        Timer::after(timeout).await;
        Outcome::TimedOut
    })
    .await;

    match outcome {
        Outcome::Done(result) => result,
        Outcome::TimedOut => {
            shared.kill();
            let child = shared.child.lock().unwrap().take();
            if let Some(mut child) = child {
                let _ = child.status().await;
            }
            let partial_stdout =
                String::from_utf8_lossy(&shared.stdout.lock().unwrap()[..]).into_owned();
            let partial_stderr =
                String::from_utf8_lossy(&shared.stderr.lock().unwrap()[..]).into_owned();
            Err(RunnerError::Timeout {
                phase: Phase::Run,
                seconds: timeout.as_secs(),
                partial_stdout,
                partial_stderr,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::{Phase, RunnerError};
    use crate::probe::probe_toolchains;
    use std::path::{Path, PathBuf};
    use std::time::Instant;

    fn python3() -> Option<PathBuf> {
        probe_toolchains().python3.map(|tool| tool.path)
    }

    fn request(
        py: &Path,
        code: &str,
        stdin: &[u8],
        timeout: Duration,
        output_cap: usize,
        cwd: &Path,
    ) -> ProcessRequest {
        ProcessRequest {
            program: py.to_path_buf(),
            args: vec!["-c".to_string(), code.to_string()],
            cwd: cwd.to_path_buf(),
            stdin: stdin.to_vec(),
            timeout,
            output_cap,
        }
    }

    #[test]
    fn echoes_stdin_and_exits_zero() {
        let Some(py) = python3() else {
            eprintln!("skip echoes_stdin_and_exits_zero: python3 not found");
            return;
        };
        let dir = TempDir::create("echo").unwrap();
        let req = request(
            &py,
            "import sys; sys.stdout.buffer.write(sys.stdin.buffer.read())",
            b"hello stdin\n",
            RUN_TIMEOUT,
            OUTPUT_CAP,
            dir.path(),
        );
        let out = smol::block_on(run_process(req)).unwrap();
        assert_eq!(out.stdout, b"hello stdin\n");
        assert!(out.stderr.is_empty());
        assert_eq!(out.exit_code, 0);
    }

    #[test]
    fn preserves_nonzero_exit_code() {
        let Some(py) = python3() else {
            eprintln!("skip preserves_nonzero_exit_code: python3 not found");
            return;
        };
        let dir = TempDir::create("exit").unwrap();
        let req = request(
            &py,
            "import sys; sys.stderr.write('nope'); sys.exit(7)",
            b"",
            RUN_TIMEOUT,
            OUTPUT_CAP,
            dir.path(),
        );
        let out = smol::block_on(run_process(req)).unwrap();
        assert_eq!(out.exit_code, 7);
        assert_eq!(out.stderr, b"nope");
    }

    #[test]
    fn timeout_kills_sleeping_child() {
        let Some(py) = python3() else {
            eprintln!("skip timeout_kills_sleeping_child: python3 not found");
            return;
        };
        let dir = TempDir::create("timeout").unwrap();
        let req = request(
            &py,
            "import time; time.sleep(5)",
            b"",
            Duration::from_millis(100),
            OUTPUT_CAP,
            dir.path(),
        );
        let start = Instant::now();
        let err = smol::block_on(run_process(req)).unwrap_err();
        let elapsed = start.elapsed();
        assert!(
            matches!(
                err,
                RunnerError::Timeout {
                    phase: Phase::Run,
                    ..
                }
            ),
            "{err:?}"
        );
        assert!(elapsed < Duration::from_secs(3), "{elapsed:?}");
    }

    #[test]
    fn output_cap_kills_chatty_child() {
        let Some(py) = python3() else {
            eprintln!("skip output_cap_kills_chatty_child: python3 not found");
            return;
        };
        let dir = TempDir::create("cap").unwrap();
        let req = request(
            &py,
            "import sys; sys.stdout.write('x' * 200000); sys.stdout.flush()",
            b"",
            RUN_TIMEOUT,
            1024,
            dir.path(),
        );
        let err = smol::block_on(run_process(req)).unwrap_err();
        assert!(
            matches!(
                err,
                RunnerError::OutputLimitExceeded {
                    phase: Phase::Run,
                    limit_bytes: 1024
                }
            ),
            "{err:?}"
        );
    }

    #[test]
    fn preserves_non_utf8_bytes() {
        let Some(py) = python3() else {
            eprintln!("skip preserves_non_utf8_bytes: python3 not found");
            return;
        };
        let dir = TempDir::create("bytes").unwrap();
        let req = request(
            &py,
            "import sys; sys.stdout.buffer.write(bytes([0xff, 0xfe]))",
            b"",
            RUN_TIMEOUT,
            OUTPUT_CAP,
            dir.path(),
        );
        let out = smol::block_on(run_process(req)).unwrap();
        assert_eq!(out.stdout, vec![0xff, 0xfe]);
    }

    #[test]
    fn temp_dir_is_removed_on_drop() {
        let dir = TempDir::create("cleanup").unwrap();
        let path = dir.path().to_path_buf();
        std::fs::write(path.join("file.txt"), b"data").unwrap();
        assert!(path.is_dir());
        drop(dir);
        assert!(!path.exists());
    }
}
