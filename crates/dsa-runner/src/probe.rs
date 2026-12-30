use std::ffi::OsStr;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const VERSION_TIMEOUT: Duration = Duration::from_secs(2);
const VERSION_OUTPUT_CAP: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolInfo {
    pub program: String,
    pub path: PathBuf,
    pub version: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Toolchain {
    pub gpp: Option<ToolInfo>,
    pub gcc: Option<ToolInfo>,
    pub clangpp: Option<ToolInfo>,
    pub clang: Option<ToolInfo>,
    pub python3: Option<ToolInfo>,
    pub uv: Option<ToolInfo>,
    pub javac: Option<ToolInfo>,
    pub java: Option<ToolInfo>,
}

static CACHE: OnceLock<Toolchain> = OnceLock::new();

/// Probe the process `PATH` once and cache the result.
pub fn probe_toolchains() -> Toolchain {
    CACHE
        .get_or_init(|| {
            let path = std::env::var_os("PATH").unwrap_or_default();
            probe_with_path(&path)
        })
        .clone()
}

/// Probe the supplied `PATH`-style value without caching.
pub fn probe_with_path(path_var: &OsStr) -> Toolchain {
    let dirs: Vec<PathBuf> = std::env::split_paths(path_var)
        .filter(|dir| !dir.as_os_str().is_empty())
        .collect();
    Toolchain {
        gpp: probe_tool("g++", "--version", &dirs),
        gcc: probe_tool("gcc", "--version", &dirs),
        clangpp: probe_tool("clang++", "--version", &dirs),
        clang: probe_tool("clang", "--version", &dirs),
        python3: probe_tool("python3", "--version", &dirs),
        uv: probe_tool("uv", "--version", &dirs),
        javac: probe_tool("javac", "-version", &dirs),
        java: probe_tool("java", "-version", &dirs),
    }
}

fn probe_tool(program: &str, version_arg: &str, dirs: &[PathBuf]) -> Option<ToolInfo> {
    let mut names = vec![program.to_string()];
    if cfg!(windows) {
        for ext in ["exe", "bat", "cmd"] {
            names.push(format!("{program}.{ext}"));
        }
    }
    for dir in dirs {
        for name in &names {
            let candidate = dir.join(name);
            if !candidate.is_file() {
                continue;
            }
            match run_version(&candidate, version_arg) {
                Ok(version) => {
                    return Some(ToolInfo {
                        program: program.to_string(),
                        path: candidate,
                        version: version.unwrap_or_else(|| "unknown".to_string()),
                    });
                }
                Err(_) => continue,
            }
        }
    }
    None
}

/// Returns `Err` only when the process could not be spawned; a nonzero exit,
/// timeout, or empty output yields `Ok(None)` so the caller can still report
/// the discovered path with an "unknown" version.
fn run_version(path: &Path, arg: &str) -> std::io::Result<Option<String>> {
    // Concurrent fork/exec in other threads can briefly hold a just-written
    // script open for writing, surfacing Linux ETXTBSY; retry that transient.
    let mut retries = 0;
    let mut child = loop {
        match Command::new(path)
            .arg(arg)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(child) => break child,
            Err(err) if err.kind() == std::io::ErrorKind::ExecutableFileBusy && retries < 5 => {
                retries += 1;
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(err) => return Err(err),
        }
    };

    let (stdout_tx, stdout_rx) = std::sync::mpsc::channel();
    if let Some(mut pipe) = child.stdout.take() {
        std::thread::spawn(move || {
            let _ = stdout_tx.send(read_capped(&mut pipe));
        });
    }
    let (stderr_tx, stderr_rx) = std::sync::mpsc::channel();
    if let Some(mut pipe) = child.stderr.take() {
        std::thread::spawn(move || {
            let _ = stderr_tx.send(read_capped(&mut pipe));
        });
    }

    let deadline = Instant::now() + VERSION_TIMEOUT;
    let status = loop {
        match child.try_wait()? {
            Some(status) => break Some(status),
            None if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            None => std::thread::sleep(Duration::from_millis(10)),
        }
    };

    if !status.is_some_and(|status| status.success()) {
        // Dropping the receivers detaches the reader threads: a killed or
        // failed tool may have left a descendant holding the pipes open.
        return Ok(None);
    }

    let remaining = || deadline.saturating_duration_since(Instant::now());
    let Ok(stdout) = stdout_rx.recv_timeout(remaining()) else {
        return Ok(None);
    };
    if let Some(line) = first_nonempty_line(&stdout) {
        return Ok(Some(line));
    }
    let Ok(stderr) = stderr_rx.recv_timeout(remaining()) else {
        return Ok(None);
    };
    Ok(first_nonempty_line(&stderr))
}

fn read_capped(mut reader: impl Read) -> Vec<u8> {
    let mut stored = Vec::new();
    let mut buf = [0u8; 1024];
    loop {
        match reader.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                let remaining = VERSION_OUTPUT_CAP.saturating_sub(stored.len());
                if remaining > 0 {
                    stored.extend_from_slice(&buf[..n.min(remaining)]);
                }
            }
        }
    }
    stored
}

fn first_nonempty_line(bytes: &[u8]) -> Option<String> {
    String::from_utf8_lossy(bytes)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
            let path =
                std::env::temp_dir().join(format!("rustyleet-probe-{}-{id}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn write_script(dir: &Path, name: &str, body: &str) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    fn path_joined(dirs: &[&Path]) -> std::ffi::OsString {
        std::env::join_paths(dirs).unwrap()
    }

    #[test]
    fn probe_with_path_finds_fake_gpp_and_reads_version() {
        let dir = TempDir::new();
        let gpp = write_script(&dir.0, "g++", "echo 'g++ (Fake) 13.2.0'");
        let path = path_joined(&[&dir.0]);
        let tc = probe_with_path(&path);
        let info = tc.gpp.expect("g++ should be probed");
        assert_eq!(info.program, "g++");
        assert_eq!(info.path, gpp);
        assert_eq!(info.version, "g++ (Fake) 13.2.0");
        assert!(tc.gcc.is_none());
        assert!(tc.clangpp.is_none());
        assert!(tc.python3.is_none());
    }

    #[test]
    fn probe_uses_first_path_entry_for_duplicate_tools() {
        let first = TempDir::new();
        let second = TempDir::new();
        let first_gpp = write_script(&first.0, "g++", "echo 'first'");
        write_script(&second.0, "g++", "echo 'second'");
        let path = path_joined(&[&first.0, &second.0]);
        let tc = probe_with_path(&path);
        let info = tc.gpp.unwrap();
        assert_eq!(info.path, first_gpp);
        assert_eq!(info.version, "first");
    }

    #[test]
    fn nonzero_exit_still_resolves_with_unknown_version() {
        let dir = TempDir::new();
        let gpp = write_script(&dir.0, "g++", "echo 'broken'; exit 1");
        let path = path_joined(&[&dir.0]);
        let tc = probe_with_path(&path);
        let info = tc.gpp.expect("path should still resolve");
        assert_eq!(info.path, gpp);
        assert_eq!(info.version, "unknown");
    }

    #[test]
    fn javac_and_java_use_dash_version_and_stderr() {
        let dir = TempDir::new();
        write_script(
            &dir.0,
            "javac",
            "if [ \"$1\" = \"-version\" ]; then echo 'javac 25' >&2; else exit 2; fi",
        );
        write_script(
            &dir.0,
            "java",
            "if [ \"$1\" = \"-version\" ]; then echo 'openjdk 25' >&2; else exit 2; fi",
        );
        let path = path_joined(&[&dir.0]);
        let tc = probe_with_path(&path);
        assert_eq!(tc.javac.unwrap().version, "javac 25");
        assert_eq!(tc.java.unwrap().version, "openjdk 25");
    }

    #[test]
    fn skips_directories_and_empty_path_entries() {
        let dir = TempDir::new();
        fs::create_dir(dir.0.join("g++")).unwrap();
        let path = path_joined(&[&dir.0]);
        let tc = probe_with_path(&path);
        assert!(tc.gpp.is_none());
        let empty = probe_with_path(std::ffi::OsStr::new(""));
        assert_eq!(empty, Toolchain::default());
    }

    #[test]
    fn timeout_falls_back_to_unknown_without_hanging() {
        let dir = TempDir::new();
        write_script(&dir.0, "python3", "sleep 5; echo 'late'");
        let path = path_joined(&[&dir.0]);
        let start = Instant::now();
        let tc = probe_with_path(&path);
        let elapsed = start.elapsed();
        let info = tc.python3.expect("path should resolve even on timeout");
        assert_eq!(info.version, "unknown");
        assert!(elapsed < Duration::from_secs(4), "{elapsed:?}");
    }

    #[test]
    fn descendant_holding_pipes_cannot_exceed_timeout() {
        let dir = TempDir::new();
        // Background sleep inherits stdout/stderr pipes and outlives the shell.
        write_script(&dir.0, "gcc", "(sleep 5) & exit 0");
        let path = path_joined(&[&dir.0]);
        let start = Instant::now();
        let tc = probe_with_path(&path);
        let elapsed = start.elapsed();
        let info = tc.gcc.expect("path should resolve");
        assert_eq!(info.version, "unknown");
        assert!(elapsed >= Duration::from_millis(1500), "{elapsed:?}");
        assert!(elapsed < Duration::from_secs(4), "{elapsed:?}");
    }

    #[test]
    fn version_output_is_capped() {
        let dir = TempDir::new();
        write_script(
            &dir.0,
            "uv",
            "printf 'v'; i=0; while [ $i -lt 6000 ]; do printf 'x'; i=$((i+1)); done; printf '\\n'",
        );
        let path = path_joined(&[&dir.0]);
        let tc = probe_with_path(&path);
        let info = tc.uv.unwrap();
        assert!(info.version.len() <= 4096, "{}", info.version.len());
    }

    #[test]
    fn probe_toolchains_is_cached_and_does_not_panic() {
        let first = probe_toolchains();
        let second = probe_toolchains();
        assert_eq!(first, second);
    }
}
