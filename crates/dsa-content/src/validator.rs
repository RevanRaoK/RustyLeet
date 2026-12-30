//! Chapter validation: lesson directives, tests, trace steps, and line maps.

use std::collections::HashSet;
use std::fs;

use anyhow::{Result, bail};
use dsa_core::trace::Trace;
use serde::{Deserialize, Serialize};

use crate::markdown::{Block, LessonDoc, parse_lesson};
use crate::{ContentPaths, load_curriculum};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestCase {
    pub name: String,
    pub stdin: String,
    pub expected_stdout: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestFile {
    pub cases: Vec<TestCase>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationReport {
    pub chapter: String,
    pub checks: Vec<String>,
}

struct SourceFile {
    file: &'static str,
    content: String,
}

fn read_source(
    dir: &std::path::Path,
    file: &'static str,
    errors: &mut Vec<String>,
) -> Option<String> {
    let path = dir.join(file);
    match fs::read_to_string(&path) {
        Ok(content) => Some(content),
        Err(err) => {
            errors.push(format!("missing snippet file {}: {err}", path.display()));
            None
        }
    }
}

fn line_count(source: &str) -> usize {
    source.lines().count()
}

fn validate_lesson(
    chapter_slug: &str,
    paths: &ContentPaths,
    errors: &mut Vec<String>,
    checks: &mut Vec<String>,
) -> Option<LessonDoc> {
    let path = paths.lesson_path(chapter_slug);
    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(err) => {
            errors.push(format!("failed to read lesson {}: {err}", path.display()));
            return None;
        }
    };
    let doc = match parse_lesson(&source) {
        Ok(doc) => doc,
        Err(err) => {
            errors.push(format!("lesson {} failed to parse: {err}", path.display()));
            return None;
        }
    };
    checks.push(format!("lesson parses: {}", path.display()));

    let slug_ok = doc.frontmatter.slug == chapter_slug;
    if !slug_ok {
        errors.push(format!(
            "frontmatter slug '{}' does not match chapter '{chapter_slug}'",
            doc.frontmatter.slug
        ));
    }
    let mut volume_ok = true;
    match load_curriculum(paths) {
        Ok(curriculum) => {
            if let Some((volume, _chapter)) = curriculum.find_chapter(chapter_slug) {
                if doc.frontmatter.volume != volume.slug {
                    volume_ok = false;
                    errors.push(format!(
                        "frontmatter volume '{}' does not match curriculum volume '{}'",
                        doc.frontmatter.volume, volume.slug
                    ));
                }
            } else {
                volume_ok = false;
                errors.push(format!(
                    "chapter '{chapter_slug}' is not listed in curriculum"
                ));
            }
        }
        Err(err) => {
            volume_ok = false;
            errors.push(format!("failed to load curriculum: {err}"));
        }
    }
    if slug_ok && volume_ok {
        checks.push(String::from("frontmatter slug and volume match curriculum"));
    }

    let mut visualizer_kinds = Vec::new();
    let mut proof_count = 0usize;
    let mut callout_count = 0usize;
    for section in &doc.sections {
        for block in &section.blocks {
            match block {
                Block::Visualizer(vis) => visualizer_kinds.push(vis.kind),
                Block::Proof(_) => proof_count += 1,
                Block::Callout(_) => callout_count += 1,
                Block::Markdown(_) => {}
            }
        }
    }

    if proof_count >= 1 {
        checks.push(String::from("lesson has proof directive"));
    } else {
        errors.push(String::from("lesson is missing a :::proof block"));
    }
    if callout_count >= 1 {
        checks.push(String::from("lesson has callout directive"));
    } else {
        errors.push(String::from("lesson is missing a :::callout block"));
    }
    if doc.has_section("Practice") {
        checks.push(String::from("lesson has Practice section"));
    } else {
        errors.push(String::from(
            "lesson is missing a section matching 'Practice'",
        ));
    }

    Some(doc)
}

fn validate_tests(dir: &std::path::Path, errors: &mut Vec<String>, checks: &mut Vec<String>) {
    let path = dir.join("tests.json");
    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(err) => {
            errors.push(format!("missing snippet file {}: {err}", path.display()));
            return;
        }
    };
    let tests: TestFile = match serde_json::from_str(&source) {
        Ok(tests) => tests,
        Err(err) => {
            errors.push(format!("tests.json failed to parse: {err}"));
            return;
        }
    };
    if tests.cases.is_empty() {
        errors.push(String::from(
            "tests.json must contain at least one test case",
        ));
    }
    let mut names = HashSet::new();
    for case in &tests.cases {
        if case.name.trim().is_empty() {
            errors.push(String::from(
                "tests.json contains a test case with an empty name",
            ));
            continue;
        }
        if !names.insert(case.name.as_str()) {
            errors.push(format!(
                "tests.json has duplicate test case name '{}'",
                case.name
            ));
        }
    }
    if !tests.cases.is_empty() {
        checks.push(format!("tests.json has {} case(s)", tests.cases.len()));
    }
}

fn validate_trace(
    dir: &std::path::Path,
    sources: &[SourceFile],
    errors: &mut Vec<String>,
    checks: &mut Vec<String>,
) -> Option<Trace> {
    let path = dir.join("trace.json");
    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(err) => {
            errors.push(format!("missing snippet file {}: {err}", path.display()));
            return None;
        }
    };
    let trace: Trace = match serde_json::from_str(&source) {
        Ok(trace) => trace,
        Err(err) => {
            errors.push(format!("trace.json failed to parse: {err}"));
            return None;
        }
    };

    let count = trace.step_count();
    if count == 0 {
        errors.push(String::from("trace.json must contain at least one step"));
        return Some(trace);
    }
    let mut sequential = true;
    let mut line_maps_ok = true;
    for i in 0..count {
        let meta = trace.step_meta(i).expect("step index within count");
        if meta.step_index != i {
            sequential = false;
            errors.push(format!(
                "trace step {i} has step_index {} (expected {i})",
                meta.step_index
            ));
        }
        let bounds = [
            ("cpp", meta.line_map.cpp, "solution.cpp"),
            ("c", meta.line_map.c, "solution.c"),
            ("py", meta.line_map.py, "solution.py"),
            ("java", meta.line_map.java, "Solution.java"),
        ];
        for (field, value, file) in bounds {
            let source = sources.iter().find(|s| s.file == file);
            let Some(source) = source else { continue };
            let lines = line_count(&source.content);
            if lines == 0 || value < 1 || value > lines {
                line_maps_ok = false;
                errors.push(format!(
                    "trace step {i} line_map.{field}={value} is out of range 1..={lines} ({file})"
                ));
            }
        }
    }
    if sequential {
        checks.push(format!(
            "trace has {count} step(s) with sequential step_index"
        ));
    }
    if line_maps_ok {
        checks.push(String::from(
            "trace line_map entries are within source line bounds",
        ));
    }
    Some(trace)
}

fn validate_visualizer(
    doc: &LessonDoc,
    trace: Option<&Trace>,
    errors: &mut Vec<String>,
    checks: &mut Vec<String>,
) {
    let mut kinds = Vec::new();
    for section in &doc.sections {
        for block in &section.blocks {
            if let Block::Visualizer(vis) = block {
                kinds.push(vis.kind);
            }
        }
    }
    match trace {
        Some(trace) => {
            let expected = trace.kind();
            if kinds.contains(&expected) {
                checks.push(format!(
                    "lesson has visualizer matching trace kind '{}'",
                    expected.as_str()
                ));
            } else if kinds.is_empty() {
                errors.push(format!(
                    "lesson is missing a :::visualizer matching trace kind '{}'",
                    expected.as_str()
                ));
            } else {
                let listed = kinds
                    .iter()
                    .map(|k| k.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                errors.push(format!(
                    "lesson visualizer kind(s) [{listed}] do not match trace kind '{}'",
                    expected.as_str()
                ));
            }
        }
        None => {
            if kinds.is_empty() {
                errors.push(String::from("lesson is missing a :::visualizer"));
            }
        }
    }
}

fn validate_banned_cpp(cpp: &str, errors: &mut Vec<String>, checks: &mut Vec<String>) {
    let mut clean = true;
    if cpp.contains("bits/stdc++.h") {
        clean = false;
        errors.push(String::from(
            "solution.cpp contains banned header 'bits/stdc++.h'",
        ));
    }
    if cpp.contains("using namespace std") {
        clean = false;
        errors.push(String::from(
            "solution.cpp contains banned directive 'using namespace std'",
        ));
    }
    if clean {
        checks.push(String::from("solution.cpp uses portable includes"));
    }
}

/// Validate one chapter, collecting every failure before returning an error.
pub fn validate_chapter(paths: &ContentPaths, chapter_slug: &str) -> Result<ValidationReport> {
    let mut errors: Vec<String> = Vec::new();
    let mut checks: Vec<String> = Vec::new();

    let doc = validate_lesson(chapter_slug, paths, &mut errors, &mut checks);
    let dir = paths.snippet_dir(chapter_slug);

    let mut sources = Vec::new();
    let mut cpp_source = None;
    for file in ["solution.cpp", "solution.c", "solution.py", "Solution.java"] {
        if let Some(content) = read_source(&dir, file, &mut errors) {
            let lines = line_count(&content);
            if lines == 0 || content.trim().is_empty() {
                errors.push(format!("source file {file} is empty"));
            } else {
                checks.push(format!("{file} has {lines} line(s)"));
                if file == "solution.cpp" {
                    cpp_source = Some(content.clone());
                }
                sources.push(SourceFile { file, content });
            }
        }
    }
    if sources.len() == 4 {
        checks.push(String::from("all four source files present and nonempty"));
    }
    if let Some(cpp) = &cpp_source {
        validate_banned_cpp(cpp, &mut errors, &mut checks);
    }

    validate_tests(&dir, &mut errors, &mut checks);
    let trace = validate_trace(&dir, &sources, &mut errors, &mut checks);
    if let Some(doc) = &doc {
        validate_visualizer(doc, trace.as_ref(), &mut errors, &mut checks);
    }

    if !errors.is_empty() {
        let mut message = format!("chapter '{chapter_slug}' failed validation:");
        for error in &errors {
            message.push_str("\n  - ");
            message.push_str(error);
        }
        bail!(message);
    }

    Ok(ValidationReport {
        chapter: chapter_slug.to_string(),
        checks,
    })
}
