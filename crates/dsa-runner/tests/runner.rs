use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use dsa_runner::{
    CompilerChoice, ExecLimits, Language, RunRequest, RunnerError, Toolchain, run_snippet,
    run_snippet_cases,
};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

struct Fixture {
    dir: PathBuf,
    source: PathBuf,
}

impl Fixture {
    fn new(extension: &str, source: &str) -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("rustyleet-test-runner-{}-{id}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("source.{extension}"));
        fs::write(&path, source).unwrap();
        Self { dir, source: path }
    }

    fn source(&self) -> PathBuf {
        self.source.clone()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn request(
    language: Language,
    source: &Path,
    stdin: &str,
    sanitize: bool,
    compiler: CompilerChoice,
) -> RunRequest {
    RunRequest {
        language,
        source: source.to_path_buf(),
        stdin: stdin.to_string(),
        sanitize,
        compiler,
    }
}

fn run(req: &RunRequest, toolchain: &Toolchain) -> Result<dsa_runner::RunResult, RunnerError> {
    smol::block_on(run_snippet(req, toolchain, &ExecLimits::default()))
}

#[test]
fn cpp20_echoes_reversed_three_ints() {
    let tc = dsa_runner::probe_toolchains();
    if tc.gpp.is_none() && tc.clangpp.is_none() {
        eprintln!("skip cpp20_echoes_reversed_three_ints: no C++ compiler");
        return;
    }
    let fix = Fixture::new(
        "cpp",
        r#"#include <algorithm>
#include <iostream>
#include <vector>

int main() {
    std::vector<int> values(3);
    for (int& value : values) {
        if (!(std::cin >> value)) return 1;
    }
    std::reverse(values.begin(), values.end());
    for (std::size_t i = 0; i < values.size(); ++i) {
        if (i > 0) std::cout << ' ';
        std::cout << values[i];
    }
    std::cout << '\n';
    return 0;
}
"#,
    );
    let req = request(
        Language::Cpp20,
        &fix.source(),
        "1 2 3\n",
        false,
        CompilerChoice::Auto,
    );
    let result = run(&req, &tc).expect("C++20 run should succeed");
    assert_eq!(result.language, Language::Cpp20);
    assert!(!result.compiler.is_empty());
    assert_eq!(result.exit_code, 0);
    assert_eq!(result.stdout, "3 2 1\n");
    assert!(result.stderr.is_empty(), "{}", result.stderr);
}

#[test]
fn c17_midpoint_sort() {
    let tc = dsa_runner::probe_toolchains();
    if tc.gcc.is_none() && tc.clang.is_none() {
        eprintln!("skip c17_midpoint_sort: no C compiler");
        return;
    }
    let fix = Fixture::new(
        "c",
        r#"#include <stdint.h>
#include <stdio.h>

static int midpoint(int l, int r) {
    return l + (r - l) / 2;
}

static void sort_two(int *a, int *b) {
    if (*a > *b) {
        int tmp = *a;
        *a = *b;
        *b = tmp;
    }
}

int main(void) {
    int values[4];
    if (scanf("%d %d %d %d", &values[0], &values[1], &values[2], &values[3]) != 4) {
        return 1;
    }
    int mid = midpoint(0, 3);
    (void)mid;
    for (int i = 0; i < 4; ++i) {
        for (int j = i + 1; j < 4; ++j) {
            sort_two(&values[i], &values[j]);
        }
    }
    printf("%d %d %d %d\n", values[0], values[1], values[2], values[3]);
    return 0;
}
"#,
    );
    let req = request(
        Language::C17,
        &fix.source(),
        "9 1 4 2\n",
        false,
        CompilerChoice::Auto,
    );
    let result = run(&req, &tc).expect("C17 run should succeed");
    assert_eq!(result.language, Language::C17);
    assert_eq!(result.exit_code, 0);
    assert_eq!(result.stdout, "1 2 4 9\n");
}

#[test]
fn python3_typed_function() {
    let tc = dsa_runner::probe_toolchains();
    if tc.python3.is_none() && tc.uv.is_none() {
        eprintln!("skip python3_typed_function: no Python runner");
        return;
    }
    let fix = Fixture::new(
        "py",
        r#"import sys

def double_all(values: list[int]) -> list[int]:
    return [value * 2 for value in values]

def main() -> None:
    values = [int(token) for token in sys.stdin.read().split()]
    print(" ".join(str(value) for value in double_all(values)))

if __name__ == "__main__":
    main()
"#,
    );
    let req = request(
        Language::Python3,
        &fix.source(),
        "1 2 3\n",
        false,
        CompilerChoice::Auto,
    );
    let result = run(&req, &tc).expect("Python run should succeed");
    assert_eq!(result.language, Language::Python3);
    assert_eq!(result.exit_code, 0);
    assert_eq!(result.stdout, "2 4 6\n");
}

#[test]
fn java_solution_class() {
    let tc = dsa_runner::probe_toolchains();
    if tc.javac.is_none() || tc.java.is_none() {
        eprintln!("skip java_solution_class: no JDK");
        return;
    }
    let fix = Fixture::new(
        "java",
        r#"import java.util.Scanner;

public class Solution {
    public static void main(String[] args) {
        Scanner scanner = new Scanner(System.in);
        int a = scanner.nextInt();
        int b = scanner.nextInt();
        System.out.println(a + b);
    }
}
"#,
    );
    let req = request(
        Language::Java,
        &fix.source(),
        "20 22\n",
        false,
        CompilerChoice::Auto,
    );
    let result = run(&req, &tc).expect("Java run should succeed");
    assert_eq!(result.language, Language::Java);
    assert_eq!(result.exit_code, 0);
    assert_eq!(result.stdout.trim(), "42");
}

#[test]
fn cpp20_compile_error_extracts_first_error_line() {
    let tc = dsa_runner::probe_toolchains();
    if tc.gpp.is_none() && tc.clangpp.is_none() {
        eprintln!("skip cpp20_compile_error_extracts_first_error_line: no C++ compiler");
        return;
    }
    let fix = Fixture::new(
        "cpp",
        "int main() {\n    int value = ;\n    return value;\n}\n",
    );
    let req = request(
        Language::Cpp20,
        &fix.source(),
        "",
        false,
        CompilerChoice::Auto,
    );
    let err = run(&req, &tc).expect_err("compile should fail");
    match err {
        RunnerError::CompileFailed {
            language,
            compiler,
            diagnostics,
            first_error_line,
        } => {
            assert_eq!(language, Language::Cpp20);
            assert!(!compiler.is_empty());
            assert!(!diagnostics.is_empty());
            assert_eq!(first_error_line, Some(2));
        }
        other => panic!("expected CompileFailed, got {other:?}"),
    }
}

#[test]
fn forced_clang_with_empty_toolchain_is_missing_tool() {
    let fix = Fixture::new("cpp", "int main() { return 0; }\n");
    let req = request(
        Language::Cpp20,
        &fix.source(),
        "",
        false,
        CompilerChoice::Clang,
    );
    let err = run(&req, &Toolchain::default()).expect_err("clang++ is unavailable");
    match err {
        RunnerError::MissingTool { language, tool, .. } => {
            assert_eq!(language, Language::Cpp20);
            assert!(tool.contains("clang++"), "{tool}");
        }
        other => panic!("expected MissingTool, got {other:?}"),
    }
}

#[test]
fn python3_infinite_loop_times_out() {
    let tc = dsa_runner::probe_toolchains();
    if tc.python3.is_none() && tc.uv.is_none() {
        eprintln!("skip python3_infinite_loop_times_out: no Python runner");
        return;
    }
    let fix = Fixture::new("py", "while True:\n    pass\n");
    let req = request(
        Language::Python3,
        &fix.source(),
        "",
        false,
        CompilerChoice::Auto,
    );
    let limits = ExecLimits {
        timeout: Duration::from_millis(100),
        ..ExecLimits::default()
    };
    let err = smol::block_on(run_snippet(&req, &tc, &limits)).expect_err("should time out");
    assert!(
        matches!(err, RunnerError::Timeout { .. }),
        "expected Timeout, got {err:?}"
    );
}

#[test]
fn python3_output_cap_is_enforced() {
    let tc = dsa_runner::probe_toolchains();
    if tc.python3.is_none() && tc.uv.is_none() {
        eprintln!("skip python3_output_cap_is_enforced: no Python runner");
        return;
    }
    let fix = Fixture::new("py", "print('x' * 200_000, flush=True)\n");
    let req = request(
        Language::Python3,
        &fix.source(),
        "",
        false,
        CompilerChoice::Auto,
    );
    let limits = ExecLimits {
        output_cap: 1024,
        ..ExecLimits::default()
    };
    let err = smol::block_on(run_snippet(&req, &tc, &limits)).expect_err("should exceed cap");
    assert!(
        matches!(
            err,
            RunnerError::OutputLimitExceeded {
                limit_bytes: 1024,
                ..
            }
        ),
        "expected OutputLimitExceeded, got {err:?}"
    );
}

#[test]
fn python3_nonzero_exit_returns_result() {
    let tc = dsa_runner::probe_toolchains();
    if tc.python3.is_none() && tc.uv.is_none() {
        eprintln!("skip python3_nonzero_exit_returns_result: no Python runner");
        return;
    }
    let fix = Fixture::new("py", "import sys\nprint('partial')\nsys.exit(3)\n");
    let req = request(
        Language::Python3,
        &fix.source(),
        "",
        false,
        CompilerChoice::Auto,
    );
    let result = run(&req, &tc).expect("nonzero exit is still a RunResult");
    assert_eq!(result.exit_code, 3);
    assert_eq!(result.stdout, "partial\n");
}

#[test]
fn run_cases_executes_every_input_and_returns_results_in_order() {
    let tc = dsa_runner::probe_toolchains();
    if tc.python3.is_none() && tc.uv.is_none() {
        eprintln!(
            "skip run_cases_executes_every_input_and_returns_results_in_order: no Python runner"
        );
        return;
    }
    let fix = Fixture::new(
        "py",
        "import sys\nline = sys.stdin.readline().strip()\nprint(f'got:{line}')\n",
    );
    let req = request(
        Language::Python3,
        &fix.source(),
        "",
        false,
        CompilerChoice::Auto,
    );
    let inputs = vec![
        "first\n".to_string(),
        "second\n".to_string(),
        "\n".to_string(),
    ];
    let results = smol::block_on(run_snippet_cases(
        &req,
        &inputs,
        &tc,
        &ExecLimits::default(),
    ))
    .expect("batch cases should run");
    assert_eq!(results.len(), 3);
    assert_eq!(results[0].stdout, "got:first\n");
    assert_eq!(results[1].stdout, "got:second\n");
    assert_eq!(results[2].stdout, "got:\n");
    assert!(results.iter().all(|result| result.exit_code == 0));
    assert!(
        results
            .iter()
            .all(|result| result.language == Language::Python3)
    );
    assert!(!results[0].compiler.is_empty());
}

#[test]
fn cpp20_sanitizer_reports_out_of_bounds_write() {
    let tc = dsa_runner::probe_toolchains();
    if tc.gpp.is_none() && tc.clangpp.is_none() {
        eprintln!("skip cpp20_sanitizer_reports_out_of_bounds_write: no C++ compiler");
        return;
    }
    let fix = Fixture::new(
        "cpp",
        r#"#include <iostream>

int main() {
    int values[4] = {1, 2, 3, 4};
    volatile int index = 4;
    values[index] = 99;
    std::cout << values[0] << '\n';
    return 0;
}
"#,
    );
    let req = request(
        Language::Cpp20,
        &fix.source(),
        "",
        true,
        CompilerChoice::Auto,
    );
    match run(&req, &tc) {
        Ok(result) => {
            assert!(
                result.stderr.contains("AddressSanitizer")
                    || result.stderr.to_lowercase().contains("runtime error"),
                "expected sanitizer diagnostics, got stdout={:?} stderr={:?}",
                result.stdout,
                result.stderr
            );
        }
        Err(RunnerError::CompileFailed { .. }) => {
            eprintln!("skip cpp20_sanitizer_reports_out_of_bounds_write: ASan unavailable");
        }
        Err(other) => panic!("unexpected sanitizer error: {other:?}"),
    }
}
