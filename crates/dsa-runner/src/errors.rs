use std::fmt;

/// Leaner-facing language choices for v1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Language {
    Cpp20,
    C17,
    Python3,
    Java,
}

impl Language {
    pub const ALL: [Language; 4] = [
        Language::Cpp20,
        Language::C17,
        Language::Python3,
        Language::Java,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Language::Cpp20 => "C++20",
            Language::C17 => "C17",
            Language::Python3 => "Python 3.12",
            Language::Java => "Java",
        }
    }

    pub fn source_filename(self) -> &'static str {
        match self {
            Language::Cpp20 => "solution.cpp",
            Language::C17 => "solution.c",
            Language::Python3 => "solution.py",
            Language::Java => "Solution.java",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Compile,
    Run,
}

#[derive(Debug)]
pub enum RunnerError {
    MissingTool {
        language: Language,
        tool: &'static str,
        hint: String,
    },
    CompileFailed {
        language: Language,
        compiler: String,
        diagnostics: String,
        first_error_line: Option<u32>,
    },
    Timeout {
        phase: Phase,
        seconds: u64,
        partial_stdout: String,
        partial_stderr: String,
    },
    OutputLimitExceeded {
        phase: Phase,
        limit_bytes: usize,
    },
    Io(std::io::Error),
}

fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::Compile => "Compilation",
        Phase::Run => "Execution",
    }
}

fn install_advice(tool: &str) -> &'static str {
    match tool {
        "g++" | "gcc" | "clang++" | "clang" => {
            "Install a C/C++ compiler: GCC (`g++`/`gcc`, e.g. `sudo apt install build-essential`) or Clang (`clang++`/`clang`, e.g. `sudo apt install clang`), then reopen RustyLeet."
        }
        "python3" => {
            "Install Python 3.12 or newer (e.g. `sudo apt install python3`) and make sure `python3` is on PATH."
        }
        "uv" => "Install uv from https://docs.astral.sh/uv/ or keep using `python3`.",
        "javac" | "java" => {
            "Install a JDK 17 or newer (e.g. `sudo apt install openjdk-25-jdk` or `brew install openjdk`) and make sure it is on PATH."
        }
        _ => "Install it and make sure it is on PATH.",
    }
}

fn needs_install_advice(tool: &str, hint: &str) -> bool {
    let lower = hint.to_ascii_lowercase();
    if !lower.contains("install") {
        return true;
    }
    match tool {
        "g++" | "gcc" | "clang++" | "clang" => {
            !(lower.contains("gcc") && lower.contains("clang"))
        }
        _ => false,
    }
}

impl fmt::Display for RunnerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunnerError::MissingTool {
                language,
                tool,
                hint,
            } => {
                let hint = hint.trim();
                write!(
                    f,
                    "{}: required tool `{}` was not found on PATH.",
                    language.label(),
                    tool
                )?;
                if !hint.is_empty() {
                    write!(f, " {hint}")?;
                }
                if needs_install_advice(tool, hint) {
                    write!(f, " {}", install_advice(tool))?;
                }
                Ok(())
            }
            RunnerError::CompileFailed {
                language,
                compiler,
                diagnostics,
                first_error_line,
            } => {
                let diagnostics = diagnostics.trim();
                let shown = if diagnostics.is_empty() {
                    "(no compiler output)"
                } else {
                    diagnostics
                };
                match first_error_line {
                    Some(line) => write!(
                        f,
                        "{} compilation with {} failed at line {line}. Diagnostics:\n{shown}",
                        language.label(),
                        compiler
                    ),
                    None => write!(
                        f,
                        "{} compilation with {} failed. Diagnostics:\n{shown}",
                        language.label(),
                        compiler
                    ),
                }
            }
            RunnerError::Timeout {
                phase,
                seconds,
                partial_stdout,
                partial_stderr,
            } => {
                write!(
                    f,
                    "{} timed out after {} s (limit: {} s).",
                    phase_name(*phase),
                    seconds,
                    seconds
                )?;
                if !partial_stdout.is_empty() {
                    write!(f, " Partial stdout:\n{}", partial_stdout.trim_end())?;
                }
                if !partial_stderr.is_empty() {
                    write!(f, " Partial stderr:\n{}", partial_stderr.trim_end())?;
                }
                Ok(())
            }
            RunnerError::OutputLimitExceeded {
                phase,
                limit_bytes,
            } => write!(
                f,
                "{} output exceeded the {} KB limit ({} bytes).",
                phase_name(*phase),
                limit_bytes.div_ceil(1024),
                limit_bytes
            ),
            RunnerError::Io(err) => write!(f, "I/O error while running local toolchain: {err}"),
        }
    }
}

impl std::error::Error for RunnerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RunnerError::Io(err) => Some(err),
            _ => None,
        }
    }
}

/// Extract the first `file:line[:col]: error:` location from compiler output.
pub fn parse_diagnostic_location(diagnostics: &str) -> Option<(u32, Option<u32>)> {
    for line in diagnostics.lines() {
        let idx = line
            .find(": error:")
            .or_else(|| line.find(": fatal error:"));
        let Some(idx) = idx else {
            continue;
        };
        let prefix = line[..idx].trim();
        let mut parts = prefix.rsplitn(3, ':');
        let last = parts.next()?.trim();
        let Some(prev) = parts.next() else {
            continue;
        };
        let prev = prev.trim();
        if let Ok(line_no) = prev.parse::<u32>() {
            let col = last.parse::<u32>().ok();
            return Some((line_no, col));
        }
        if let Ok(line_no) = last.parse::<u32>() {
            return Some((line_no, None));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_metadata() {
        assert_eq!(Language::ALL.len(), 4);
        assert_eq!(Language::Cpp20.label(), "C++20");
        assert_eq!(Language::C17.label(), "C17");
        assert_eq!(Language::Python3.label(), "Python 3.12");
        assert_eq!(Language::Java.label(), "Java");
        assert_eq!(Language::Cpp20.source_filename(), "solution.cpp");
        assert_eq!(Language::C17.source_filename(), "solution.c");
        assert_eq!(Language::Python3.source_filename(), "solution.py");
        assert_eq!(Language::Java.source_filename(), "Solution.java");
    }

    #[test]
    fn parses_gcc_and_clang_locations() {
        assert_eq!(
            parse_diagnostic_location("solution.cpp:12:5: error: 'x' was not declared"),
            Some((12, Some(5)))
        );
        assert_eq!(
            parse_diagnostic_location("solution.cpp:12:5: error: use of undeclared identifier 'x'"),
            Some((12, Some(5)))
        );
    }

    #[test]
    fn parses_java_location_without_column() {
        assert_eq!(
            parse_diagnostic_location("Solution.java:7: error: cannot find symbol"),
            Some((7, None))
        );
    }

    #[test]
    fn parses_after_leading_notes_and_ignores_garbage() {
        let diag = "In file included from main.cpp:1:\nsolution.cpp:3:9: fatal error: missing.h\n";
        assert_eq!(parse_diagnostic_location(diag), Some((3, Some(9))));
        assert_eq!(parse_diagnostic_location("no diagnostics here"), None);
        assert_eq!(
            parse_diagnostic_location("solution.cpp:12:5: warning: unused variable"),
            None
        );
        assert_eq!(parse_diagnostic_location(""), None);
    }

    #[test]
    fn display_missing_tool_is_actionable() {
        let err = RunnerError::MissingTool {
            language: Language::Cpp20,
            tool: "g++",
            hint: String::new(),
        };
        let text = err.to_string();
        assert!(text.contains("C++20"), "{text}");
        assert!(text.contains("g++"), "{text}");
        assert!(text.contains("GCC"), "{text}");
        assert!(text.contains("Clang"), "{text}");
        assert!(text.to_lowercase().contains("install"), "{text}");
    }

    #[test]
    fn display_missing_clang_names_both_options() {
        let err = RunnerError::MissingTool {
            language: Language::Cpp20,
            tool: "clang++",
            hint: "No C++ compiler was found.".into(),
        };
        let text = err.to_string();
        assert!(text.contains("clang++"), "{text}");
        assert!(text.contains("No C++ compiler was found."), "{text}");
        assert!(text.contains("GCC"), "{text}");
        assert!(text.contains("Clang"), "{text}");
    }

    #[test]
    fn display_compile_failed_includes_trimmed_diagnostics_and_line() {
        let err = RunnerError::CompileFailed {
            language: Language::Cpp20,
            compiler: "g++".into(),
            diagnostics: "  solution.cpp:12:5: error: 'x' was not declared\n".into(),
            first_error_line: Some(12),
        };
        let text = err.to_string();
        assert!(text.contains("C++20"), "{text}");
        assert!(text.contains("g++"), "{text}");
        assert!(text.contains("line 12"), "{text}");
        assert!(text.contains("solution.cpp:12:5: error:"), "{text}");
        assert!(!text.contains("  solution.cpp"), "{text}");
    }

    #[test]
    fn display_timeout_and_output_limit_are_actionable() {
        let timeout = RunnerError::Timeout {
            phase: Phase::Run,
            seconds: 2,
            partial_stdout: "hi\n".into(),
            partial_stderr: String::new(),
        };
        let text = timeout.to_string();
        assert!(text.contains("timed out"), "{text}");
        assert!(text.contains("2 s"), "{text}");

        let cap = RunnerError::OutputLimitExceeded {
            phase: Phase::Compile,
            limit_bytes: 64 * 1024,
        };
        let text = cap.to_string();
        assert!(text.contains("64 KB"), "{text}");
    }

    #[test]
    fn io_error_displays_and_exposes_source() {
        use std::error::Error as _;
        let err = RunnerError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "missing file",
        ));
        assert!(err.to_string().contains("missing file"));
        assert!(err.source().is_some());
    }
}
