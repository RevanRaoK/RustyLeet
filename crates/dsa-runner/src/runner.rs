use std::fs;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::{Duration, Instant};

use crate::errors::{Phase, RunnerError, parse_diagnostic_location};
use crate::probe::{ToolInfo, Toolchain};
use crate::process::{
    COMPILE_TIMEOUT, OUTPUT_CAP, ProcessRequest, RUN_TIMEOUT, TempDir, run_process,
};

pub use crate::errors::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompilerChoice {
    Auto,
    Gnu,
    Clang,
}

#[derive(Debug, Clone)]
pub struct RunRequest {
    pub language: Language,
    pub source: PathBuf,
    pub stdin: String,
    pub sanitize: bool,
    pub compiler: CompilerChoice,
}

#[derive(Debug, Clone)]
pub struct RunResult {
    pub language: Language,
    pub compiler: String,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub duration_ms: u128,
}

#[derive(Debug, Clone, Copy)]
pub struct ExecLimits {
    pub timeout: Duration,
    pub compile_timeout: Duration,
    pub output_cap: usize,
}

impl Default for ExecLimits {
    fn default() -> Self {
        Self {
            timeout: RUN_TIMEOUT,
            compile_timeout: COMPILE_TIMEOUT,
            output_cap: OUTPUT_CAP,
        }
    }
}

pub trait LanguageRunner {
    fn language(&self) -> Language;
    fn run<'a>(
        &'a self,
        req: &'a RunRequest,
        toolchain: &'a Toolchain,
        limits: &'a ExecLimits,
    ) -> Pin<Box<dyn Future<Output = Result<RunResult, RunnerError>> + Send + 'a>>;
}

pub struct Cpp20Runner;
pub struct C17Runner;
pub struct Python3Runner;
pub struct JavaRunner;

impl LanguageRunner for Cpp20Runner {
    fn language(&self) -> Language {
        Language::Cpp20
    }

    fn run<'a>(
        &'a self,
        req: &'a RunRequest,
        toolchain: &'a Toolchain,
        limits: &'a ExecLimits,
    ) -> Pin<Box<dyn Future<Output = Result<RunResult, RunnerError>> + Send + 'a>> {
        Box::pin(run_native(req, toolchain, limits, Language::Cpp20, "c++20"))
    }
}

impl LanguageRunner for C17Runner {
    fn language(&self) -> Language {
        Language::C17
    }

    fn run<'a>(
        &'a self,
        req: &'a RunRequest,
        toolchain: &'a Toolchain,
        limits: &'a ExecLimits,
    ) -> Pin<Box<dyn Future<Output = Result<RunResult, RunnerError>> + Send + 'a>> {
        Box::pin(run_native(req, toolchain, limits, Language::C17, "c17"))
    }
}

impl LanguageRunner for Python3Runner {
    fn language(&self) -> Language {
        Language::Python3
    }

    fn run<'a>(
        &'a self,
        req: &'a RunRequest,
        toolchain: &'a Toolchain,
        limits: &'a ExecLimits,
    ) -> Pin<Box<dyn Future<Output = Result<RunResult, RunnerError>> + Send + 'a>> {
        Box::pin(run_python(req, toolchain, limits))
    }
}

impl LanguageRunner for JavaRunner {
    fn language(&self) -> Language {
        Language::Java
    }

    fn run<'a>(
        &'a self,
        req: &'a RunRequest,
        toolchain: &'a Toolchain,
        limits: &'a ExecLimits,
    ) -> Pin<Box<dyn Future<Output = Result<RunResult, RunnerError>> + Send + 'a>> {
        Box::pin(run_java(req, toolchain, limits))
    }
}

pub fn runner_for(language: Language) -> Box<dyn LanguageRunner> {
    match language {
        Language::Cpp20 => Box::new(Cpp20Runner),
        Language::C17 => Box::new(C17Runner),
        Language::Python3 => Box::new(Python3Runner),
        Language::Java => Box::new(JavaRunner),
    }
}

pub async fn run_snippet(
    req: &RunRequest,
    toolchain: &Toolchain,
    limits: &ExecLimits,
) -> Result<RunResult, RunnerError> {
    let runner = runner_for(req.language);
    runner.run(req, toolchain, limits).await
}

/// Compile/prepare the snippet once and execute it once per stdin input.
pub async fn run_snippet_cases(
    req: &RunRequest,
    inputs: &[String],
    toolchain: &Toolchain,
    limits: &ExecLimits,
) -> Result<Vec<RunResult>, RunnerError> {
    match req.language {
        Language::Cpp20 => {
            run_native_cases(req, toolchain, limits, Language::Cpp20, "c++20", inputs).await
        }
        Language::C17 => {
            run_native_cases(req, toolchain, limits, Language::C17, "c17", inputs).await
        }
        Language::Python3 => run_python_cases(req, toolchain, limits, inputs).await,
        Language::Java => run_java_cases(req, toolchain, limits, inputs).await,
    }
}

fn create_workdir(req: &RunRequest, language: Language) -> Result<TempDir, RunnerError> {
    let dir = TempDir::create("rustyleet-run").map_err(RunnerError::Io)?;
    let destination = dir.path().join(language.source_filename());
    fs::copy(&req.source, destination).map_err(RunnerError::Io)?;
    Ok(dir)
}

fn with_phase(err: RunnerError, phase: Phase) -> RunnerError {
    match err {
        RunnerError::Timeout {
            seconds,
            partial_stdout,
            partial_stderr,
            ..
        } => RunnerError::Timeout {
            phase,
            seconds,
            partial_stdout,
            partial_stderr,
        },
        RunnerError::OutputLimitExceeded { limit_bytes, .. } => {
            RunnerError::OutputLimitExceeded { phase, limit_bytes }
        }
        other => other,
    }
}

fn combine_output(stdout: &[u8], stderr: &[u8]) -> String {
    let mut combined = String::from_utf8_lossy(stdout).into_owned();
    if !combined.is_empty() && !stderr.is_empty() {
        combined.push('\n');
    }
    combined.push_str(&String::from_utf8_lossy(stderr));
    combined
}

async fn compile(
    dir: &Path,
    tool: &ToolInfo,
    args: Vec<String>,
    language: Language,
    limits: &ExecLimits,
) -> Result<(), RunnerError> {
    let output = run_process(ProcessRequest {
        program: tool.path.clone(),
        args,
        cwd: dir.to_path_buf(),
        stdin: Vec::new(),
        timeout: limits.compile_timeout,
        output_cap: limits.output_cap,
    })
    .await
    .map_err(|err| with_phase(err, Phase::Compile))?;
    if output.exit_code == 0 {
        return Ok(());
    }
    let diagnostics = combine_output(&output.stdout, &output.stderr);
    let first_error_line = parse_diagnostic_location(&diagnostics).map(|(line, _)| line);
    Err(RunnerError::CompileFailed {
        language,
        compiler: tool.program.clone(),
        diagnostics,
        first_error_line,
    })
}

fn decode_output(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

async fn execute(
    program: PathBuf,
    args: Vec<String>,
    dir: &Path,
    req: &RunRequest,
    limits: &ExecLimits,
    compiler: String,
) -> Result<RunResult, RunnerError> {
    let started = Instant::now();
    let output = run_process(ProcessRequest {
        program,
        args,
        cwd: dir.to_path_buf(),
        stdin: req.stdin.as_bytes().to_vec(),
        timeout: limits.timeout,
        output_cap: limits.output_cap,
    })
    .await?;
    Ok(RunResult {
        language: req.language,
        compiler,
        stdout: decode_output(&output.stdout),
        stderr: decode_output(&output.stderr),
        exit_code: output.exit_code,
        duration_ms: started.elapsed().as_millis(),
    })
}

async fn execute_inputs(
    program: PathBuf,
    args: Vec<String>,
    dir: &Path,
    req: &RunRequest,
    inputs: &[String],
    limits: &ExecLimits,
    compiler: String,
) -> Result<Vec<RunResult>, RunnerError> {
    let mut results = Vec::with_capacity(inputs.len());
    for input in inputs {
        let mut case_req = req.clone();
        case_req.stdin = input.clone();
        results.push(
            execute(
                program.clone(),
                args.clone(),
                dir,
                &case_req,
                limits,
                compiler.clone(),
            )
            .await?,
        );
    }
    Ok(results)
}

async fn run_native_cases(
    req: &RunRequest,
    toolchain: &Toolchain,
    limits: &ExecLimits,
    language: Language,
    std_flag: &str,
    inputs: &[String],
) -> Result<Vec<RunResult>, RunnerError> {
    let (gnu, clang, gnu_name, clang_name, auto_name, hint) = match language {
        Language::Cpp20 => (
            &toolchain.gpp,
            &toolchain.clangpp,
            "g++",
            "clang++",
            "g++/clang++",
            "Install a C++ compiler: GCC (`g++`) or Clang (`clang++`), then reopen RustyLeet.",
        ),
        _ => (
            &toolchain.gcc,
            &toolchain.clang,
            "gcc",
            "clang",
            "gcc/clang",
            "Install a C compiler: GCC (`gcc`) or Clang (`clang`), then reopen RustyLeet.",
        ),
    };
    let missing = |tool: &'static str| RunnerError::MissingTool {
        language,
        tool,
        hint: hint.to_string(),
    };
    let compiler_tool = match req.compiler {
        CompilerChoice::Gnu => gnu.as_ref().ok_or_else(|| missing(gnu_name))?,
        CompilerChoice::Clang => clang.as_ref().ok_or_else(|| missing(clang_name))?,
        CompilerChoice::Auto => gnu
            .as_ref()
            .or(clang.as_ref())
            .ok_or_else(|| missing(auto_name))?,
    };

    let dir = create_workdir(req, language)?;
    let binary = "solution";
    let mut args = vec![format!("-std={std_flag}")];
    if req.sanitize {
        args.extend(
            [
                "-O1",
                "-g",
                "-fsanitize=address,undefined",
                "-fno-omit-frame-pointer",
                "-Wall",
                "-Wextra",
            ]
            .map(String::from),
        );
    } else {
        args.extend(["-O2", "-Wall", "-Wextra"].map(String::from));
    }
    args.extend([
        language.source_filename().to_string(),
        "-o".to_string(),
        binary.to_string(),
    ]);

    compile(dir.path(), compiler_tool, args, language, limits).await?;
    execute_inputs(
        dir.path().join(binary),
        Vec::new(),
        dir.path(),
        req,
        inputs,
        limits,
        compiler_tool.program.clone(),
    )
    .await
}

async fn run_native(
    req: &RunRequest,
    toolchain: &Toolchain,
    limits: &ExecLimits,
    language: Language,
    std_flag: &str,
) -> Result<RunResult, RunnerError> {
    run_native_cases(
        req,
        toolchain,
        limits,
        language,
        std_flag,
        std::slice::from_ref(&req.stdin),
    )
    .await?
    .into_iter()
    .next()
    .ok_or_else(|| RunnerError::Io(std::io::Error::other("native run produced no result")))
}

async fn run_python_cases(
    req: &RunRequest,
    toolchain: &Toolchain,
    limits: &ExecLimits,
    inputs: &[String],
) -> Result<Vec<RunResult>, RunnerError> {
    let (program, args, compiler) = if let Some(python) = &toolchain.python3 {
        (
            python.path.clone(),
            vec!["-I".to_string(), "solution.py".to_string()],
            python.program.clone(),
        )
    } else if let Some(uv) = &toolchain.uv {
        (
            uv.path.clone(),
            vec![
                "run".to_string(),
                "python".to_string(),
                "-I".to_string(),
                "solution.py".to_string(),
            ],
            uv.program.clone(),
        )
    } else {
        return Err(RunnerError::MissingTool {
            language: Language::Python3,
            tool: "python3",
            hint: "Install Python 3.12 or newer (or uv) and make sure it is on PATH.".to_string(),
        });
    };

    let dir = create_workdir(req, Language::Python3)?;
    execute_inputs(program, args, dir.path(), req, inputs, limits, compiler).await
}

async fn run_python(
    req: &RunRequest,
    toolchain: &Toolchain,
    limits: &ExecLimits,
) -> Result<RunResult, RunnerError> {
    run_python_cases(req, toolchain, limits, std::slice::from_ref(&req.stdin))
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| RunnerError::Io(std::io::Error::other("python run produced no result")))
}

async fn run_java_cases(
    req: &RunRequest,
    toolchain: &Toolchain,
    limits: &ExecLimits,
    inputs: &[String],
) -> Result<Vec<RunResult>, RunnerError> {
    let Some(javac) = &toolchain.javac else {
        return Err(RunnerError::MissingTool {
            language: Language::Java,
            tool: "javac",
            hint: "Install a JDK 17 or newer and make sure `javac` and `java` are on PATH."
                .to_string(),
        });
    };
    let Some(java) = &toolchain.java else {
        return Err(RunnerError::MissingTool {
            language: Language::Java,
            tool: "java",
            hint: "Install a JDK 17 or newer and make sure `javac` and `java` are on PATH."
                .to_string(),
        });
    };

    let dir = create_workdir(req, Language::Java)?;
    let compile_args = vec![
        "-encoding".to_string(),
        "UTF-8".to_string(),
        Language::Java.source_filename().to_string(),
    ];
    compile(dir.path(), javac, compile_args, Language::Java, limits).await?;

    let class_path = dir.path().to_string_lossy().into_owned();
    execute_inputs(
        java.path.clone(),
        vec!["-cp".to_string(), class_path, "Solution".to_string()],
        dir.path(),
        req,
        inputs,
        limits,
        javac.program.clone(),
    )
    .await
}

async fn run_java(
    req: &RunRequest,
    toolchain: &Toolchain,
    limits: &ExecLimits,
) -> Result<RunResult, RunnerError> {
    run_java_cases(req, toolchain, limits, std::slice::from_ref(&req.stdin))
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| RunnerError::Io(std::io::Error::other("java run produced no result")))
}
