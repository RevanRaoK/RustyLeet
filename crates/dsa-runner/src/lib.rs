//! Toolchain probing and local snippet execution.

pub mod errors;
pub mod probe;
pub mod process;
pub mod runner;

pub use errors::{Phase, RunnerError, parse_diagnostic_location};
pub use probe::{ToolInfo, Toolchain, probe_toolchains, probe_with_path};
pub use runner::{
    CompilerChoice, ExecLimits, Language, LanguageRunner, RunRequest, RunResult, run_snippet,
    run_snippet_cases, runner_for,
};
