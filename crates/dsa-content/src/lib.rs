//! Disk content paths, markdown/directive parsing, sheet loading, and validation.

pub mod markdown;
pub mod paths;
pub mod sheet_loader;
pub mod validator;

pub use markdown::{
    Block, CalloutBlock, Frontmatter, LessonDoc, MarkdownError, ProofBlock, Section,
    VisualizerBlock, parse_lesson,
};
pub use paths::ContentPaths;
pub use sheet_loader::{load_and_validate_sheet, load_sheet};
pub use validator::{TestCase, TestFile, ValidationReport, validate_chapter};

use anyhow::{Context, Result, bail};
use dsa_core::curriculum::{Chapter, Curriculum, TopicCard, Volume};
use dsa_core::sheet::SheetProblem;
use dsa_core::trace::Trace;
use serde::Deserialize;

const EXPECTED_SHEET_COUNT: usize = 520;

#[derive(Deserialize)]
struct VolumesFile {
    volumes: Vec<Volume>,
}

#[derive(Deserialize)]
struct TopicsFile {
    topics: Vec<TopicCard>,
}

/// Load `content/curriculum.json` and `content/topics.json`, then validate both.
pub fn load_curriculum(paths: &ContentPaths) -> Result<Curriculum> {
    let curriculum_path = paths.content_dir().join("curriculum.json");
    let source = std::fs::read_to_string(&curriculum_path)
        .with_context(|| format!("failed to read curriculum {}", curriculum_path.display()))?;
    let volumes: VolumesFile = serde_json::from_str(&source)
        .with_context(|| format!("failed to parse curriculum {}", curriculum_path.display()))?;

    let topics_path = paths.content_dir().join("topics.json");
    let source = std::fs::read_to_string(&topics_path)
        .with_context(|| format!("failed to read topics {}", topics_path.display()))?;
    let topics: TopicsFile = serde_json::from_str(&source)
        .with_context(|| format!("failed to parse topics {}", topics_path.display()))?;

    let curriculum = Curriculum {
        volumes: volumes.volumes,
        topics: topics.topics,
    };
    curriculum.validate().map_err(|errors| {
        anyhow::anyhow!(
            "curriculum validation failed:\n{}",
            errors
                .iter()
                .map(|err| format!("  - {err}"))
                .collect::<Vec<_>>()
                .join("\n")
        )
    })?;
    Ok(curriculum)
}

/// Load and validate `sheet/problems.json` against the curriculum (expected 520).
pub fn load_sheet_validated(paths: &ContentPaths) -> Result<Vec<SheetProblem>> {
    let curriculum = load_curriculum(paths)?;
    let chapters: Vec<String> = curriculum
        .volumes
        .iter()
        .flat_map(|vol| vol.chapters.iter().map(|ch: &Chapter| ch.slug.clone()))
        .collect();
    load_and_validate_sheet(&paths.sheet_path(), &chapters, EXPECTED_SHEET_COUNT)
}

/// Load and parse a lesson markdown file, verifying its frontmatter slug.
pub fn load_lesson(paths: &ContentPaths, chapter_slug: &str) -> Result<LessonDoc> {
    let path = paths.lesson_path(chapter_slug);
    let source = std::fs::read_to_string(&path)
        .with_context(|| format!("failed to read lesson {}", path.display()))?;
    let doc = parse_lesson(&source).map_err(|err| anyhow::anyhow!("{}: {err}", path.display()))?;
    if doc.frontmatter.slug != chapter_slug {
        bail!(
            "lesson {} has frontmatter slug '{}' but expected '{chapter_slug}'",
            path.display(),
            doc.frontmatter.slug
        );
    }
    Ok(doc)
}

/// Load and deserialize a chapter's trace.json.
pub fn load_trace(paths: &ContentPaths, chapter_slug: &str) -> Result<Trace> {
    let path = paths.snippet_dir(chapter_slug).join("trace.json");
    let source = std::fs::read_to_string(&path)
        .with_context(|| format!("failed to read trace {}", path.display()))?;
    serde_json::from_str(&source)
        .with_context(|| format!("failed to parse trace {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    struct TempRoot {
        path: PathBuf,
    }

    impl TempRoot {
        fn new(tag: &str) -> Self {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "rustyleet-content-{tag}-{}-{id}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    const LESSON: &str = "---\ntitle: Merge Sort\nvolume: sorting\nslug: sorting/merge-sort\nsummary: Split and merge.\nest_minutes: 30\nadvanced: false\n---\n## Why\n\nText.\n";

    #[test]
    fn load_lesson_reads_file_and_checks_slug() {
        let root = TempRoot::new("lesson");
        let paths = ContentPaths::new(root.path().to_path_buf());
        fs::create_dir_all(paths.content_dir().join("sorting")).unwrap();
        fs::write(paths.lesson_path("sorting/merge-sort"), LESSON).unwrap();

        let doc = load_lesson(&paths, "sorting/merge-sort").unwrap();
        assert_eq!(doc.frontmatter.title, "Merge Sort");
        assert_eq!(doc.sections.len(), 1);

        fs::write(
            paths.lesson_path("sorting/mismatch"),
            LESSON.replace("sorting/merge-sort", "wrong/slug"),
        )
        .unwrap();
        let err = load_lesson(&paths, "sorting/mismatch")
            .unwrap_err()
            .to_string();
        assert!(err.contains("wrong/slug"), "{err}");

        let missing = load_lesson(&paths, "sorting/missing")
            .unwrap_err()
            .to_string();
        assert!(missing.contains("failed to read lesson"), "{missing}");
    }

    #[test]
    fn load_trace_reads_and_deserializes_json() {
        let root = TempRoot::new("trace");
        let paths = ContentPaths::new(root.path().to_path_buf());
        let dir = paths.snippet_dir("sorting/merge-sort");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("trace.json"), r#"{"kind":"array_1d","steps":[]}"#).unwrap();
        let trace = load_trace(&paths, "sorting/merge-sort").unwrap();
        assert_eq!(trace.kind().as_str(), "array_1d");
        assert_eq!(trace.step_count(), 0);

        fs::write(dir.join("trace.json"), r#"{"kind":"nope","steps":[]}"#).unwrap();
        let err = load_trace(&paths, "sorting/merge-sort")
            .unwrap_err()
            .to_string();
        assert!(err.contains("failed to parse trace"), "{err}");

        let missing = load_trace(&paths, "sorting/missing")
            .unwrap_err()
            .to_string();
        assert!(missing.contains("failed to read trace"), "{missing}");
    }
}
