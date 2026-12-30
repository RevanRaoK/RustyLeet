use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use dsa_content::{ContentPaths, load_curriculum, load_sheet_validated};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .canonicalize()
        .expect("repo root")
}

fn luminance(hex: &str) -> f64 {
    let channel = |idx: usize| -> f64 {
        let byte = u8::from_str_radix(&hex[idx..idx + 2], 16).expect("hex byte") as f64 / 255.0;
        if byte <= 0.04045 {
            byte / 12.92
        } else {
            ((byte + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(0) + 0.7152 * channel(2) + 0.0722 * channel(4)
}

fn contrast(a: &str, b: &str) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (lighter, darker) = if la > lb { (la, lb) } else { (lb, la) };
    (lighter + 0.05) / (darker + 0.05)
}

fn hex_tokens(source: &str) -> Vec<String> {
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i + 7 <= bytes.len() {
        if bytes[i] == b'#' && bytes[i + 1..i + 7].iter().all(u8::is_ascii_hexdigit) {
            tokens.push(source[i + 1..i + 7].to_ascii_uppercase());
            i += 7;
        } else {
            i += 1;
        }
    }
    tokens
}

#[test]
fn curriculum_and_topics_metadata_are_complete() {
    let root = repo_root();
    let paths = ContentPaths::new(root);
    let curriculum = load_curriculum(&paths).expect("curriculum should load and validate");

    assert_eq!(curriculum.volumes.len(), 19);
    let numbers: Vec<u32> = curriculum.volumes.iter().map(|v| v.number).collect();
    let mut expected_numbers: Vec<u32> = (0..=16).collect();
    expected_numbers.extend([18, 19]);
    assert_eq!(numbers, expected_numbers);

    let chapter_count: usize = curriculum.volumes.iter().map(|v| v.chapters.len()).sum();
    assert_eq!(chapter_count, 59);

    let mut advanced = HashSet::new();
    for volume in &curriculum.volumes {
        assert!(!volume.slug.is_empty());
        assert!(!volume.title.trim().is_empty());
        assert!(!volume.summary.trim().is_empty());
        let prefix = format!("{}/", volume.slug);
        for chapter in &volume.chapters {
            assert!(
                chapter.slug.starts_with(&prefix),
                "chapter {} not under volume {}",
                chapter.slug,
                volume.slug
            );
            assert!(!chapter.slug.starts_with("17/"));
            assert_eq!(chapter.snippet_dir, chapter.slug);
            assert!(!chapter.title.trim().is_empty());
            assert!(!chapter.summary.trim().is_empty());
            assert!(
                (8..=25).contains(&chapter.est_minutes),
                "chapter {} est_minutes {} out of 8..=25",
                chapter.slug,
                chapter.est_minutes
            );
            if chapter.advanced {
                advanced.insert(chapter.slug.clone());
            }
        }
    }
    let expected_advanced: HashSet<String> = [
        "sorting/inversions-count",
        "advanced-trees/segment-tree",
        "advanced-trees/fenwick-tree",
        "dp/bitmask-dp",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    assert_eq!(advanced, expected_advanced);

    let volume_slugs: HashSet<&str> = curriculum.volumes.iter().map(|v| v.slug.as_str()).collect();

    assert_eq!(curriculum.topics.len(), 12);
    let mut topic_ids = HashSet::new();
    for (index, topic) in curriculum.topics.iter().enumerate() {
        assert_eq!(topic.id, format!("t{:02}", index + 1));
        assert!(topic_ids.insert(topic.id.as_str()));
        assert!(!topic.title.trim().is_empty());
        assert!(!topic.blurb.trim().is_empty());
        assert!(
            volume_slugs.contains(topic.volume_slug.as_str()),
            "topic {} references unknown volume {}",
            topic.id,
            topic.volume_slug
        );
        let art_path = paths.content_dir().join(&topic.art);
        assert!(
            art_path.is_file(),
            "missing art file {}",
            art_path.display()
        );
        let source = fs::read_to_string(&art_path).expect("read svg");
        for (index, _) in source.match_indices("font-size=\"") {
            let rest = &source[index + "font-size=\"".len()..];
            let end = rest.find('"').expect("font-size value terminator");
            let size: f64 = rest[..end].parse().expect("numeric font-size");
            assert!(
                size >= 12.0,
                "{} has font-size {size} < 12",
                art_path.display()
            );
        }
        assert!(
            source.contains("<svg"),
            "{} lacks <svg>",
            art_path.display()
        );
        assert!(
            source.contains("viewBox=\"0 0 220 96\""),
            "{} lacks 220x96 viewBox",
            art_path.display()
        );
        assert!(
            !source.contains("var("),
            "{} uses CSS var()",
            art_path.display()
        );
        assert!(
            !source.to_ascii_lowercase().contains("currentcolor"),
            "{} uses currentColor",
            art_path.display()
        );
        assert!(
            !source.to_ascii_uppercase().contains("#F4F1EC"),
            "{} uses dark-only #F4F1EC",
            art_path.display()
        );
        let colors = hex_tokens(&source);
        assert!(
            !colors.is_empty(),
            "{} has no color literals",
            art_path.display()
        );
        for color in colors {
            for background in ["101010", "FAF9F7"] {
                let ratio = contrast(&color, background);
                assert!(
                    ratio >= 3.0,
                    "{} color #{color} contrast {ratio:.2} vs #{background} < 3.0",
                    art_path.display()
                );
            }
        }
    }
    assert_eq!(curriculum.topics.iter().filter(|t| t.advanced).count(), 1);
    assert!(
        curriculum
            .topics
            .iter()
            .find(|t| t.id == "t12")
            .is_some_and(|t| t.advanced)
    );

    let figures_dir = paths.content_dir().join("figures");
    let svg_count = fs::read_dir(&figures_dir)
        .expect("figures dir")
        .filter(|entry| {
            entry
                .as_ref()
                .is_ok_and(|e| e.path().extension().is_some_and(|ext| ext == "svg"))
        })
        .count();
    assert_eq!(svg_count, 12);
}

#[test]
fn all_lessons_include_four_language_code_fences() {
    fn has_language_fence(source: &str, language: &str) -> bool {
        source.lines().any(|line| {
            let Some(rest) = line.trim_start().strip_prefix("```") else {
                return false;
            };
            let rest = rest.trim_start();
            rest.strip_prefix(language).is_some_and(|after| {
                !after
                    .chars()
                    .next()
                    .is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '+')
            })
        })
    }

    let root = repo_root();
    let paths = ContentPaths::new(root);
    let curriculum = load_curriculum(&paths).expect("curriculum should load and validate");
    let mut count = 0;
    for volume in &curriculum.volumes {
        for chapter in &volume.chapters {
            count += 1;
            let source = fs::read_to_string(paths.lesson_path(&chapter.slug))
                .unwrap_or_else(|err| panic!("read {}: {err}", chapter.slug));
            for language in ["cpp", "c", "python", "java"] {
                assert!(
                    has_language_fence(&source, language),
                    "{} is missing a ```{language} code fence",
                    chapter.slug
                );
            }
        }
    }
    assert_eq!(count, 59);
}

#[test]
fn repo_sheet_validates() {
    let root = repo_root();
    let paths = ContentPaths::new(root);
    let problems = load_sheet_validated(&paths).expect("sheet should load and validate");
    assert_eq!(problems.len(), 520);
}
