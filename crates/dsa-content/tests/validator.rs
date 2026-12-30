use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use dsa_content::sheet_loader::load_and_validate_sheet;
use dsa_content::{
    ContentPaths, load_curriculum, load_sheet, load_sheet_validated, validate_chapter,
};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

const SLUG: &str = "sorting/merge-sort";

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(tag: &str) -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "rustyleet-validator-{tag}-{}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

struct Fixture {
    _root: TempRoot,
    paths: ContentPaths,
}

impl Fixture {
    fn new(tag: &str) -> Self {
        let root = TempRoot::new(tag);
        let paths = ContentPaths::new(root.path.clone());
        fs::create_dir_all(paths.content_dir().join("sorting")).unwrap();
        fs::write(
            paths.content_dir().join("curriculum.json"),
            r#"{"volumes":[{"number":0,"slug":"sorting","title":"Sorting","summary":"Sort it.","chapters":[{"slug":"sorting/merge-sort","title":"Merge Sort","summary":"Split and merge.","est_minutes":30,"advanced":false,"snippet_dir":"sorting/merge-sort"}]}]}"#,
        )
        .unwrap();
        fs::write(
            paths.content_dir().join("topics.json"),
            r#"{"topics":[{"id":"sorting","title":"Sorting","blurb":"Order things.","volume_slug":"sorting","art":"topic-sorting.svg","advanced":false}]}"#,
        )
        .unwrap();
        fs::write(paths.lesson_path(SLUG), lesson()).unwrap();
        let dir = paths.snippet_dir(SLUG);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("solution.cpp"),
            "#include <algorithm>\n#include <vector>\nint solve(int x) { return x + 1; }\n",
        )
        .unwrap();
        fs::write(
            dir.join("solution.c"),
            "#include <stdint.h>\n#include <stdlib.h>\nint solve(int x) { return x + 1; }\n",
        )
        .unwrap();
        fs::write(
            dir.join("solution.py"),
            "def solve(x: int) -> int:\n    \"\"\"Solve.\"\"\"\n    return x + 1\n",
        )
        .unwrap();
        fs::write(
            dir.join("Solution.java"),
            "public class Solution {\n    static int solve(int x) { return x + 1; }\n}\n",
        )
        .unwrap();
        fs::write(
            dir.join("tests.json"),
            r#"{"cases":[{"name":"basic","stdin":"1\n","expected_stdout":"2\n"}]}"#,
        )
        .unwrap();
        fs::write(dir.join("trace.json"), trace()).unwrap();
        Self { _root: root, paths }
    }

    fn file(&self, name: &str) -> PathBuf {
        self.paths.snippet_dir(SLUG).join(name)
    }

    fn write_trace(&self, body: &str) {
        fs::write(self.file("trace.json"), body).unwrap();
    }

    fn write_lesson(&self, body: &str) {
        fs::write(self.paths.lesson_path(SLUG), body).unwrap();
    }
}

fn lesson() -> String {
    String::from(
        "---\ntitle: Merge Sort\nvolume: sorting\nslug: sorting/merge-sort\nsummary: Split and merge.\nest_minutes: 30\nadvanced: false\n---\n## Why\n\nText.\n\n:::visualizer kind=array_1d\n:::\n\n## Optimal\n\n:::proof\nBecause it works.\n:::\n\n## Mistakes\n\n:::callout\nWatch bounds.\n:::\n\n## Practice\n\nTry it.\n",
    )
}

fn trace() -> String {
    String::from(
        r#"{"kind":"array_1d","steps":[{"step_index":0,"narration":"start","line_map":{"cpp":2,"c":3,"py":2,"java":2},"array":[1,2]}]}"#,
    )
}

fn trace_with_step(step_index: usize, cpp: usize, c: usize, py: usize, java: usize) -> String {
    format!(
        r#"{{"kind":"array_1d","steps":[{{"step_index":{step_index},"narration":"start","line_map":{{"cpp":{cpp},"c":{c},"py":{py},"java":{java}}},"array":[1,2]}}]}}"#
    )
}

fn problem_json(id: u32, chapter: &str) -> String {
    format!(
        r#"{{"id":{id},"slug":"problem-{id}","title":"Problem {id}","description":"Original.","difficulty":"Easy","tags":["arrays","sorting"],"related_chapter":"{chapter}","primary_link":{{"platform":"LeetCode","url":"https://leetcode.com/problems/problem-{id}/","is_free":true}}}}"#
    )
}

#[test]
fn valid_minimal_chapter_passes() {
    let fixture = Fixture::new("valid");
    let report = validate_chapter(&fixture.paths, SLUG).expect("valid chapter should pass");
    assert_eq!(report.chapter, SLUG);
    assert!(!report.checks.is_empty());
    let joined = report.checks.join("\n");
    assert!(joined.contains("line_map"), "{joined}");
    assert!(joined.contains("visualizer"), "{joined}");
}

#[test]
fn zero_and_too_large_line_map_fail_naming_field_and_step() {
    let fixture = Fixture::new("line-map-zero");
    fixture.write_trace(&trace_with_step(0, 0, 2, 2, 2));
    let err = validate_chapter(&fixture.paths, SLUG)
        .unwrap_err()
        .to_string();
    assert!(err.contains("step 0"), "{err}");
    assert!(err.contains("cpp"), "{err}");

    let fixture = Fixture::new("line-map-large");
    fixture.write_trace(&trace_with_step(0, 2, 2, 4, 2));
    let err = validate_chapter(&fixture.paths, SLUG)
        .unwrap_err()
        .to_string();
    assert!(err.contains("step 0"), "{err}");
    assert!(err.contains("py"), "{err}");
    assert!(err.contains("solution.py"), "{err}");
}

#[test]
fn non_sequential_step_index_fails() {
    let fixture = Fixture::new("step-index");
    fixture.write_trace(&trace_with_step(1, 2, 2, 2, 2));
    let err = validate_chapter(&fixture.paths, SLUG)
        .unwrap_err()
        .to_string();
    assert!(err.contains("step_index"), "{err}");
    assert!(err.contains("step 0"), "{err}");
}

#[test]
fn mismatched_visualizer_kind_fails() {
    let fixture = Fixture::new("visualizer");
    fixture.write_lesson(&lesson().replace("kind=array_1d", "kind=grid_2d"));
    let err = validate_chapter(&fixture.paths, SLUG)
        .unwrap_err()
        .to_string();
    assert!(err.contains("visualizer"), "{err}");
    assert!(err.contains("array_1d"), "{err}");
    assert!(err.contains("grid_2d"), "{err}");
}

#[test]
fn missing_solution_java_fails() {
    let fixture = Fixture::new("missing-java");
    fs::remove_file(fixture.file("Solution.java")).unwrap();
    let err = validate_chapter(&fixture.paths, SLUG)
        .unwrap_err()
        .to_string();
    assert!(err.contains("Solution.java"), "{err}");
}

#[test]
fn missing_proof_and_callout_fail_together() {
    let fixture = Fixture::new("missing-directives");
    let stripped = lesson()
        .replace(":::proof\nBecause it works.\n:::\n", "")
        .replace(":::callout\nWatch bounds.\n:::\n", "");
    fixture.write_lesson(&stripped);
    let err = validate_chapter(&fixture.paths, SLUG)
        .unwrap_err()
        .to_string();
    assert!(err.contains("proof"), "{err}");
    assert!(err.contains("callout"), "{err}");
}

#[test]
fn missing_practice_section_fails() {
    let fixture = Fixture::new("missing-practice");
    fixture.write_lesson(&lesson().replace("## Practice", "## Exercises"));
    let err = validate_chapter(&fixture.paths, SLUG)
        .unwrap_err()
        .to_string();
    assert!(err.contains("Practice"), "{err}");
}

#[test]
fn banned_cpp_patterns_fail() {
    let fixture = Fixture::new("banned-bits");
    fs::write(
        fixture.file("solution.cpp"),
        "#include <bits/stdc++.h>\n#include <vector>\nint solve(int x) { return x + 1; }\n",
    )
    .unwrap();
    let err = validate_chapter(&fixture.paths, SLUG)
        .unwrap_err()
        .to_string();
    assert!(err.contains("bits/stdc++.h"), "{err}");

    let fixture = Fixture::new("banned-std");
    fs::write(
        fixture.file("solution.cpp"),
        "#include <algorithm>\nusing namespace std;\nint solve(int x) { return x + 1; }\n",
    )
    .unwrap();
    let err = validate_chapter(&fixture.paths, SLUG)
        .unwrap_err()
        .to_string();
    assert!(err.contains("using namespace std"), "{err}");
}

#[test]
fn bad_frontmatter_and_missing_lesson_fail() {
    let fixture = Fixture::new("frontmatter");
    fixture.write_lesson(&lesson().replace("volume: sorting", "volume: wrong"));
    let err = validate_chapter(&fixture.paths, SLUG)
        .unwrap_err()
        .to_string();
    assert!(err.contains("volume"), "{err}");

    let fixture = Fixture::new("missing-lesson");
    fs::remove_file(fixture.paths.lesson_path(SLUG)).unwrap();
    let err = validate_chapter(&fixture.paths, SLUG)
        .unwrap_err()
        .to_string();
    assert!(err.contains("lesson"), "{err}");
}

#[test]
fn bad_tests_and_empty_source_fail() {
    let fixture = Fixture::new("tests");
    fs::write(fixture.file("tests.json"), r#"{"cases":[]}"#).unwrap();
    let err = validate_chapter(&fixture.paths, SLUG)
        .unwrap_err()
        .to_string();
    assert!(err.contains("tests.json"), "{err}");

    let fixture = Fixture::new("empty-source");
    fs::write(fixture.file("solution.py"), "\n").unwrap();
    let err = validate_chapter(&fixture.paths, SLUG)
        .unwrap_err()
        .to_string();
    assert!(err.contains("solution.py"), "{err}");
}

#[test]
fn cli_chapter_prints_pass_and_exits_one_on_failure() {
    let fixture = Fixture::new("cli");
    let exe = env!("CARGO_BIN_EXE_dsa-validate");
    let ok = Command::new(exe)
        .args(["chapter", SLUG, "--data-root"])
        .arg(fixture.paths.data_root())
        .output()
        .unwrap();
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    assert!(
        String::from_utf8_lossy(&ok.stdout).starts_with("PASS chapter sorting/merge-sort"),
        "{}",
        String::from_utf8_lossy(&ok.stdout)
    );

    let fail = Command::new(exe)
        .args(["chapter", "missing/chapter", "--data-root"])
        .arg(fixture.paths.data_root())
        .output()
        .unwrap();
    assert_eq!(fail.status.code(), Some(1));
    assert!(fail.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&fail.stderr);
    assert!(stderr.contains("FAIL"), "{stderr}");
    assert!(stderr.contains("missing/chapter"), "{stderr}");
}

#[test]
fn load_curriculum_reads_and_validates() {
    let fixture = Fixture::new("curriculum");
    let curriculum = load_curriculum(&fixture.paths).expect("valid curriculum");
    assert_eq!(curriculum.volumes.len(), 1);
    assert_eq!(curriculum.volumes[0].chapters[0].slug, SLUG);
    assert_eq!(curriculum.topics.len(), 1);

    fs::write(
        fixture.paths.content_dir().join("curriculum.json"),
        r#"{"volumes":[{"number":0,"slug":"sorting","title":"Sorting","summary":"Only summary.","chapters":[{"slug":"wrong/slug","title":"Bad","summary":"S.","est_minutes":10,"advanced":false,"snippet_dir":"wrong/slug"}]}]}"#,
    )
    .unwrap();
    let err = load_curriculum(&fixture.paths).unwrap_err().to_string();
    assert!(err.contains("wrong/slug"), "{err}");
}

#[test]
fn sheet_loader_parses_validates_and_reports_all_errors() {
    let root = TempRoot::new("sheet");
    let chapters = vec![String::from(SLUG)];
    let sheet = root.path.join("problems.json");

    let valid = format!("[{}]", problem_json(1, SLUG));
    fs::write(&sheet, &valid).unwrap();
    let parsed = load_sheet(&sheet).unwrap();
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].id, 1);
    assert_eq!(
        load_and_validate_sheet(&sheet, &chapters, 1).unwrap()[0].slug,
        "problem-1"
    );

    let dup = format!("[{},{}]", problem_json(1, SLUG), problem_json(1, SLUG));
    fs::write(&sheet, dup).unwrap();
    let err = load_and_validate_sheet(&sheet, &chapters, 2)
        .unwrap_err()
        .to_string();
    assert!(err.contains("duplicate problem id 1"), "{err}");

    let bad_chapter = format!("[{}]", problem_json(2, "missing/chapter"));
    fs::write(&sheet, bad_chapter).unwrap();
    let err = load_and_validate_sheet(&sheet, &chapters, 1)
        .unwrap_err()
        .to_string();
    assert!(err.contains("related_chapter"), "{err}");
    assert!(err.contains("missing/chapter"), "{err}");

    let err = load_sheet_validated(&Fixture::new("sheet-validated").paths)
        .unwrap_err()
        .to_string();
    assert!(err.contains("failed to read"), "{err}");
}
