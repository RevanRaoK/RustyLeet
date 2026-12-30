//! Lesson frontmatter and directive parsing.

use dsa_core::curriculum::Track;
use dsa_core::trace::TraceKind;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Frontmatter {
    pub title: String,
    pub volume: String,
    pub slug: String,
    pub summary: String,
    pub est_minutes: u32,
    #[serde(default)]
    pub advanced: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LessonDoc {
    pub frontmatter: Frontmatter,
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub id: String,
    pub title: String,
    pub level: u8,
    pub advanced: bool,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Markdown(String),
    Visualizer(VisualizerBlock),
    Callout(CalloutBlock),
    Proof(ProofBlock),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualizerBlock {
    pub kind: TraceKind,
    pub title: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalloutBlock {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofBlock {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownError {
    pub line: usize,
    pub message: String,
}

impl std::fmt::Display for MarkdownError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for MarkdownError {}

impl LessonDoc {
    pub fn visible_sections(&self, track: Track) -> Vec<&Section> {
        self.sections
            .iter()
            .filter(|section| track.includes_advanced() || !section.advanced)
            .collect()
    }

    pub fn has_section(&self, title_contains: &str) -> bool {
        let needle = title_contains.to_lowercase();
        self.sections
            .iter()
            .any(|section| section.title.to_lowercase().contains(&needle))
    }
}

fn error(line: usize, message: impl Into<String>) -> MarkdownError {
    MarkdownError {
        line,
        message: message.into(),
    }
}

fn slugify(title: &str) -> String {
    let mut out = String::new();
    for ch in title.chars() {
        if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

fn unique_id(base: String, used: &mut std::collections::HashSet<String>) -> String {
    let base = if base.is_empty() {
        "section".to_string()
    } else {
        base
    };
    if used.insert(base.clone()) {
        return base;
    }
    let mut n = 2;
    loop {
        let candidate = format!("{base}-{n}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        n += 1;
    }
}

fn in_fence(fence: &mut Option<(char, usize)>, line: &str) -> bool {
    let trimmed = line.trim_start();
    if let Some((marker, len)) = *fence {
        if trimmed.starts_with(marker) {
            let count = trimmed.chars().take_while(|&c| c == marker).count();
            if count >= len && trimmed[count..].trim().is_empty() {
                *fence = None;
            }
        }
        return true;
    }
    let Some(marker) = trimmed.chars().next() else {
        return false;
    };
    if marker != '`' && marker != '~' {
        return false;
    }
    let count = trimmed.chars().take_while(|&c| c == marker).count();
    if count >= 3 {
        *fence = Some((marker, count));
        return true;
    }
    false
}

fn heading_title(line: &str) -> Option<&str> {
    let title = line.trim_start().strip_prefix("## ")?.trim();
    if title.is_empty() { None } else { Some(title) }
}

fn parse_frontmatter(lines: &[&str]) -> Result<(Frontmatter, usize), MarkdownError> {
    if lines.first().is_none_or(|line| line.trim() != "---") {
        return Err(error(
            1,
            "lesson must start with a '---' frontmatter block",
        ));
    }
    let Some(end) = lines
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, line)| line.trim() == "---")
        .map(|(idx, _)| idx)
    else {
        return Err(error(1, "unclosed frontmatter block"));
    };

    let mut title = None;
    let mut volume = None;
    let mut slug = None;
    let mut summary = None;
    let mut est_minutes = None;
    let mut advanced = false;
    let mut seen = std::collections::HashSet::new();

    for (idx, line) in lines.iter().enumerate().take(end).skip(1) {
        let line_no = idx + 1;
        let Some((raw_key, raw_value)) = line.split_once(':') else {
            return Err(error(
                line_no,
                format!("invalid frontmatter line: expected 'key: value', got '{line}'"),
            ));
        };
        let key = raw_key.trim();
        let value = raw_value.trim();
        if key.is_empty() {
            return Err(error(line_no, "frontmatter key cannot be empty"));
        }
        if !seen.insert(key) {
            return Err(error(
                line_no,
                format!("duplicate frontmatter key '{key}'"),
            ));
        }
        match key {
            "title" => title = Some(value.to_string()),
            "volume" => volume = Some(value.to_string()),
            "slug" => slug = Some(value.to_string()),
            "summary" => summary = Some(value.to_string()),
            "est_minutes" => {
                let parsed = value.parse::<u32>().map_err(|_| {
                    error(
                        line_no,
                        format!("invalid est_minutes value '{value}'"),
                    )
                })?;
                est_minutes = Some(parsed);
            }
            "advanced" => {
                advanced = match value {
                    "true" => true,
                    "false" => false,
                    _ => {
                        return Err(error(
                            line_no,
                            format!("invalid advanced value '{value}' (expected true or false)"),
                        ));
                    }
                };
            }
            other => {
                return Err(error(
                    line_no,
                    format!("unknown frontmatter key '{other}'"),
                ));
            }
        }
    }

    let missing = |name: &str| error(1, format!("missing required frontmatter key '{name}'"));
    Ok((
        Frontmatter {
            title: title.ok_or_else(|| missing("title"))?,
            volume: volume.ok_or_else(|| missing("volume"))?,
            slug: slug.ok_or_else(|| missing("slug"))?,
            summary: summary.ok_or_else(|| missing("summary"))?,
            est_minutes: est_minutes.ok_or_else(|| missing("est_minutes"))?,
            advanced,
        },
        end + 1,
    ))
}

fn ensure_current(
    sections: &mut Vec<Section>,
    current: &mut Option<usize>,
    used_ids: &mut std::collections::HashSet<String>,
    frontmatter: &Frontmatter,
) -> usize {
    if let Some(idx) = *current {
        return idx;
    }
    let title = frontmatter.title.clone();
    let id = unique_id(slugify(&title), used_ids);
    sections.push(Section {
        id,
        title,
        level: 2,
        advanced: false,
        blocks: Vec::new(),
    });
    let idx = sections.len() - 1;
    *current = Some(idx);
    idx
}

fn flush_markdown(
    pending: &mut Vec<&str>,
    sections: &mut Vec<Section>,
    current: &mut Option<usize>,
    used_ids: &mut std::collections::HashSet<String>,
    frontmatter: &Frontmatter,
) {
    let text = pending.join("\n");
    let trimmed = text.trim();
    pending.clear();
    if trimmed.is_empty() {
        return;
    }
    let idx = ensure_current(sections, current, used_ids, frontmatter);
    sections[idx]
        .blocks
        .push(Block::Markdown(trimmed.to_string()));
}

fn parse_directive_header(
    trimmed_start: &str,
    line_no: usize,
) -> Result<(String, &str), MarkdownError> {
    let rest = trimmed_start
        .strip_prefix(":::")
        .expect("caller checked prefix")
        .trim_start();
    if rest.is_empty() {
        return Err(error(line_no, "expected directive name after :::"));
    }
    let split = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let name = rest[..split].to_string();
    let attrs = rest[split..].trim();
    Ok((name, attrs))
}

fn parse_attrs(attrs: &str, line_no: usize) -> Result<Vec<(String, String)>, MarkdownError> {
    let chars: Vec<char> = attrs.chars().collect();
    let mut i = 0;
    let mut out: Vec<(String, String)> = Vec::new();
    while i < chars.len() {
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        let key_start = i;
        while i < chars.len() && chars[i] != '=' && !chars[i].is_whitespace() {
            i += 1;
        }
        let key: String = chars[key_start..i].iter().collect();
        if key.is_empty() {
            return Err(error(line_no, "expected attribute name"));
        }
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() || chars[i] != '=' {
            return Err(error(
                line_no,
                format!("expected '=' after attribute '{key}'"),
            ));
        }
        i += 1;
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        let value = if i < chars.len() && chars[i] == '"' {
            i += 1;
            let mut value = String::new();
            let mut closed = false;
            while i < chars.len() {
                let ch = chars[i];
                if ch == '\\' && i + 1 < chars.len() {
                    value.push(chars[i + 1]);
                    i += 2;
                } else if ch == '"' {
                    i += 1;
                    closed = true;
                    break;
                } else {
                    value.push(ch);
                    i += 1;
                }
            }
            if !closed {
                return Err(error(
                    line_no,
                    format!("unterminated quoted value for attribute '{key}'"),
                ));
            }
            if i < chars.len() && !chars[i].is_whitespace() {
                return Err(error(
                    line_no,
                    format!("unexpected character after quoted value for '{key}'"),
                ));
            }
            value
        } else {
            let start = i;
            while i < chars.len() && !chars[i].is_whitespace() {
                i += 1;
            }
            if start == i {
                return Err(error(
                    line_no,
                    format!("missing value for attribute '{key}'"),
                ));
            }
            chars[start..i].iter().collect()
        };
        if out.iter().any(|(existing, _)| existing == &key) {
            return Err(error(
                line_no,
                format!("duplicate attribute '{key}'"),
            ));
        }
        out.push((key, value));
    }
    Ok(out)
}

fn read_directive_body(
    lines: &[&str],
    mut idx: usize,
    opener_line: usize,
    name: &str,
) -> Result<(Vec<String>, usize), MarkdownError> {
    let mut body = Vec::new();
    let mut fence = None;
    while idx < lines.len() {
        let line = lines[idx];
        let is_code = in_fence(&mut fence, line);
        if !is_code {
            if line.trim() == ":::" {
                return Ok((body, idx + 1));
            }
            if line.trim_start().starts_with(":::") {
                return Err(error(
                    idx + 1,
                    format!("nested directives are not allowed (found inside :::{name})"),
                ));
            }
        }
        body.push(line.to_string());
        idx += 1;
    }
    Err(error(
        opener_line,
        format!("unclosed :::{name} directive"),
    ))
}

fn ensure_advanced_section(
    sections: &mut Vec<Section>,
    used_ids: &mut std::collections::HashSet<String>,
) -> usize {
    if let Some(last) = sections.last()
        && last.id == "advanced"
        && last.advanced
    {
        return sections.len() - 1;
    }
    let id = unique_id("advanced".to_string(), used_ids);
    sections.push(Section {
        id,
        title: "Advanced".to_string(),
        level: 2,
        advanced: true,
        blocks: Vec::new(),
    });
    sections.len() - 1
}

fn flush_advanced_markdown(
    pending: &mut Vec<&str>,
    sections: &mut Vec<Section>,
    used_ids: &mut std::collections::HashSet<String>,
    current_inside: &mut Option<usize>,
) {
    let text = pending.join("\n");
    let trimmed = text.trim();
    pending.clear();
    if trimmed.is_empty() {
        return;
    }
    let idx = match *current_inside {
        Some(idx) => idx,
        None => {
            let idx = ensure_advanced_section(sections, used_ids);
            *current_inside = Some(idx);
            idx
        }
    };
    sections[idx]
        .blocks
        .push(Block::Markdown(trimmed.to_string()));
}

fn parse_advanced_body(
    body: &[String],
    sections: &mut Vec<Section>,
    used_ids: &mut std::collections::HashSet<String>,
) -> Option<usize> {
    let mut fence = None;
    let mut pending: Vec<&str> = Vec::new();
    let mut current_inside = None;
    for line in body {
        let line = line.as_str();
        if in_fence(&mut fence, line) {
            pending.push(line);
            continue;
        }
        if let Some(title) = heading_title(line) {
            flush_advanced_markdown(&mut pending, sections, used_ids, &mut current_inside);
            let title = title.to_string();
            let id = unique_id(slugify(&title), used_ids);
            sections.push(Section {
                id,
                title,
                level: 2,
                advanced: true,
                blocks: Vec::new(),
            });
            current_inside = Some(sections.len() - 1);
        } else {
            pending.push(line);
        }
    }
    flush_advanced_markdown(&mut pending, sections, used_ids, &mut current_inside);
    current_inside
}

fn parse_directive_title(
    attrs: &[(String, String)],
    line_no: usize,
    directive: &str,
    default_title: &str,
) -> Result<String, MarkdownError> {
    let mut title = None;
    for (key, value) in attrs {
        match key.as_str() {
            "title" => title = Some(value.clone()),
            other => {
                return Err(error(
                    line_no,
                    format!("unknown attribute '{other}' for {directive}"),
                ));
            }
        }
    }
    Ok(title.unwrap_or_else(|| default_title.to_string()))
}

pub fn parse_lesson(source: &str) -> Result<LessonDoc, MarkdownError> {
    let lines: Vec<&str> = source
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    let (frontmatter, start) = parse_frontmatter(&lines)?;
    let mut sections: Vec<Section> = Vec::new();
    let mut used_ids = std::collections::HashSet::new();
    let mut current: Option<usize> = None;
    let mut pending: Vec<&str> = Vec::new();
    let mut fence = None;
    let mut i = start;

    while i < lines.len() {
        let line = lines[i];
        let line_no = i + 1;
        if in_fence(&mut fence, line) {
            pending.push(line);
            i += 1;
            continue;
        }
        if let Some(title) = heading_title(line) {
            flush_markdown(
                &mut pending,
                &mut sections,
                &mut current,
                &mut used_ids,
                &frontmatter,
            );
            let title = title.to_string();
            let id = unique_id(slugify(&title), &mut used_ids);
            sections.push(Section {
                id,
                title,
                level: 2,
                advanced: false,
                blocks: Vec::new(),
            });
            current = Some(sections.len() - 1);
            i += 1;
            continue;
        }
        let trimmed_start = line.trim_start();
        if line.trim() == ":::" {
            return Err(error(line_no, "unexpected directive closer"));
        }
        if trimmed_start.starts_with(":::") {
            flush_markdown(
                &mut pending,
                &mut sections,
                &mut current,
                &mut used_ids,
                &frontmatter,
            );
            let (name, attrs_str) = parse_directive_header(trimmed_start, line_no)?;
            if !matches!(name.as_str(), "visualizer" | "callout" | "proof" | "advanced") {
                return Err(error(line_no, format!("unknown directive '{name}'")));
            }
            let (body, next) = read_directive_body(&lines, i + 1, line_no, &name)?;
            i = next;
            match name.as_str() {
                "visualizer" => {
                    let attrs = parse_attrs(attrs_str, line_no)?;
                    let mut kind = None;
                    let mut title = None;
                    for (key, value) in attrs {
                        match key.as_str() {
                            "kind" => kind = Some(value),
                            "title" => title = Some(value),
                            other => {
                                return Err(error(
                                    line_no,
                                    format!("unknown attribute '{other}' for visualizer"),
                                ));
                            }
                        }
                    }
                    let Some(kind) = kind else {
                        return Err(error(line_no, "visualizer requires a kind attribute"));
                    };
                    let Some(kind) = TraceKind::parse(&kind) else {
                        return Err(error(
                            line_no,
                            format!("unknown visualizer kind '{kind}'"),
                        ));
                    };
                    if body.iter().any(|line| !line.trim().is_empty()) {
                        return Err(error(
                            line_no,
                            "visualizer directive requires an empty body",
                        ));
                    }
                    let idx = ensure_current(
                        &mut sections,
                        &mut current,
                        &mut used_ids,
                        &frontmatter,
                    );
                    sections[idx]
                        .blocks
                        .push(Block::Visualizer(VisualizerBlock { kind, title }));
                }
                "callout" => {
                    let attrs = parse_attrs(attrs_str, line_no)?;
                    let title = parse_directive_title(&attrs, line_no, "callout", "Watch out")?;
                    let body_text = body.join("\n");
                    let body_text = body_text.trim();
                    if body_text.is_empty() {
                        return Err(error(line_no, "callout directive requires a body"));
                    }
                    let idx = ensure_current(
                        &mut sections,
                        &mut current,
                        &mut used_ids,
                        &frontmatter,
                    );
                    sections[idx]
                        .blocks
                        .push(Block::Callout(CalloutBlock {
                            title,
                            body: body_text.to_string(),
                        }));
                }
                "proof" => {
                    let attrs = parse_attrs(attrs_str, line_no)?;
                    let title = parse_directive_title(&attrs, line_no, "proof", "Why it works")?;
                    let body_text = body.join("\n");
                    let body_text = body_text.trim();
                    if body_text.is_empty() {
                        return Err(error(line_no, "proof directive requires a body"));
                    }
                    let idx = ensure_current(
                        &mut sections,
                        &mut current,
                        &mut used_ids,
                        &frontmatter,
                    );
                    sections[idx]
                        .blocks
                        .push(Block::Proof(ProofBlock {
                            title,
                            body: body_text.to_string(),
                        }));
                }
                "advanced" => {
                    if !attrs_str.is_empty() {
                        let attrs = parse_attrs(attrs_str, line_no)?;
                        if !attrs.is_empty() {
                            return Err(error(
                                line_no,
                                ":::advanced takes no attributes",
                            ));
                        }
                    }
                    if let Some(idx) =
                        parse_advanced_body(&body, &mut sections, &mut used_ids)
                    {
                        current = Some(idx);
                    }
                }
                _ => unreachable!("directive name validated above"),
            }
            continue;
        }
        pending.push(line);
        i += 1;
    }

    flush_markdown(
        &mut pending,
        &mut sections,
        &mut current,
        &mut used_ids,
        &frontmatter,
    );
    Ok(LessonDoc {
        frontmatter,
        sections,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lesson(body: &str) -> String {
        format!(
            "---\ntitle: Lesson Title\nvolume: sorting\nslug: sorting/merge-sort\nsummary: A summary.\nest_minutes: 20\nadvanced: false\n---\n{body}"
        )
    }

    fn full_fixture() -> String {
        lesson(
            "## Why Merge Sort\n\nSorting matters.\n\n- stable\n- predictable\n\n```text\n## not a heading\n:::callout title=\"fake\"\n```\nStill same section.\n\n:::visualizer kind=array_1d title=\"Merge steps\"\n:::\n\n## Brute Force\n\nNaive approach.\n\n:::callout title=\"Careful\"\nWatch the bounds.\n:::\n\n## Bottleneck\n\nRepeated passes.\n\n## Optimal\n\n:::proof title=\"Why it works\"\nEach merge halves.\n:::\n\n:::advanced\n## Deep Dive\n\nMore detail.\n:::\n",
        )
    }

    #[test]
    fn parses_full_fixture_with_frontmatter_sections_and_directives() {
        let doc = parse_lesson(&full_fixture()).unwrap();
        assert_eq!(
            doc.frontmatter,
            Frontmatter {
                title: "Lesson Title".into(),
                volume: "sorting".into(),
                slug: "sorting/merge-sort".into(),
                summary: "A summary.".into(),
                est_minutes: 20,
                advanced: false,
            }
        );
        let titles: Vec<&str> = doc.sections.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(
            titles,
            vec![
                "Why Merge Sort",
                "Brute Force",
                "Bottleneck",
                "Optimal",
                "Deep Dive"
            ]
        );
        let ids: Vec<&str> = doc.sections.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(
            ids,
            vec![
                "why-merge-sort",
                "brute-force",
                "bottleneck",
                "optimal",
                "deep-dive"
            ]
        );
        assert!(doc.sections.iter().all(|s| s.level == 2));
        assert!(
            doc.sections[..4].iter().all(|s| !s.advanced),
            "only Deep Dive should be advanced"
        );
        assert!(doc.sections[4].advanced);

        // Why: markdown with preserved fence + visualizer
        assert_eq!(doc.sections[0].blocks.len(), 2);
        match &doc.sections[0].blocks[0] {
            Block::Markdown(md) => {
                assert!(md.starts_with("Sorting matters."));
                assert!(md.contains("\n\n- stable\n- predictable"));
                assert!(md.contains("## not a heading"));
                assert!(md.contains(":::callout title=\"fake\""));
                assert!(md.ends_with("Still same section."));
            }
            other => panic!("expected markdown, got {other:?}"),
        }
        assert_eq!(
            doc.sections[0].blocks[1],
            Block::Visualizer(VisualizerBlock {
                kind: TraceKind::Array1D,
                title: Some("Merge steps".into()),
            })
        );

        // Brute Force: markdown + callout
        assert_eq!(
            doc.sections[1].blocks,
            vec![
                Block::Markdown("Naive approach.".into()),
                Block::Callout(CalloutBlock {
                    title: "Careful".into(),
                    body: "Watch the bounds.".into(),
                }),
            ]
        );

        // Optimal: proof only
        assert_eq!(
            doc.sections[3].blocks,
            vec![Block::Proof(ProofBlock {
                title: "Why it works".into(),
                body: "Each merge halves.".into(),
            })]
        );

        assert_eq!(
            doc.sections[4].blocks,
            vec![Block::Markdown("More detail.".into())]
        );
    }

    #[test]
    fn crlf_parses_equal_to_lf() {
        let lf = full_fixture();
        let crlf = lf.replace('\n', "\r\n");
        assert_eq!(parse_lesson(&lf).unwrap(), parse_lesson(&crlf).unwrap());
    }

    #[test]
    fn sprint_hides_advanced_sections_and_complete_keeps_them() {
        let doc = parse_lesson(&full_fixture()).unwrap();
        let complete: Vec<&str> = doc
            .visible_sections(Track::Complete)
            .iter()
            .map(|s| s.title.as_str())
            .collect();
        let sprint: Vec<&str> = doc
            .visible_sections(Track::Sprint)
            .iter()
            .map(|s| s.title.as_str())
            .collect();
        assert_eq!(complete.len(), 5);
        assert_eq!(
            sprint,
            vec!["Why Merge Sort", "Brute Force", "Bottleneck", "Optimal"]
        );
        assert!(doc.has_section("merge"));
        assert!(doc.has_section("DEEP"));
        assert!(!doc.has_section("dynamic programming"));
    }

    #[test]
    fn directive_default_titles_and_titles_with_spaces() {
        let source = lesson(
            "## One\n\n:::callout\nWatch it.\n:::\n\n:::proof\nBecause.\n:::\n\n:::visualizer kind=tree_heap_trie\n:::\n",
        );
        let doc = parse_lesson(&source).unwrap();
        assert_eq!(
            doc.sections[0].blocks,
            vec![
                Block::Callout(CalloutBlock {
                    title: "Watch out".into(),
                    body: "Watch it.".into(),
                }),
                Block::Proof(ProofBlock {
                    title: "Why it works".into(),
                    body: "Because.".into(),
                }),
                Block::Visualizer(VisualizerBlock {
                    kind: TraceKind::TreeHeapTrie,
                    title: None,
                }),
            ]
        );
    }

    #[test]
    fn prelude_becomes_implicit_section_titled_by_frontmatter() {
        let source = lesson("Opening paragraphs.\n\nMore text.\n\n## Next\n\nBody.\n");
        let doc = parse_lesson(&source).unwrap();
        assert_eq!(doc.sections.len(), 2);
        assert_eq!(doc.sections[0].title, "Lesson Title");
        assert_eq!(doc.sections[0].id, "lesson-title");
        assert_eq!(doc.sections[0].level, 2);
        assert_eq!(
            doc.sections[0].blocks,
            vec![Block::Markdown("Opening paragraphs.\n\nMore text.".into())]
        );
        assert_eq!(doc.sections[1].id, "next");
    }

    #[test]
    fn blank_prelude_produces_no_implicit_section() {
        let source = lesson("\n\n## First\n\nText.\n");
        let doc = parse_lesson(&source).unwrap();
        assert_eq!(doc.sections.len(), 1);
        assert_eq!(doc.sections[0].title, "First");
    }

    #[test]
    fn duplicate_heading_ids_get_numeric_suffixes() {
        let source = lesson("## Example\n\nA\n\n## Example\n\nB\n\n## Example!\n\nC\n");
        let doc = parse_lesson(&source).unwrap();
        let ids: Vec<&str> = doc.sections.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, vec!["example", "example-2", "example-3"]);
    }

    #[test]
    fn advanced_wrapping_non_heading_content_creates_and_reuses_trailing_section() {
        let source = lesson(
            "## Normal\n\nBody.\n\n:::advanced\nBonus markdown.\n:::\n\n:::advanced\nMore bonus.\n:::\n",
        );
        let doc = parse_lesson(&source).unwrap();
        assert_eq!(doc.sections.len(), 2);
        let adv = &doc.sections[1];
        assert_eq!(adv.id, "advanced");
        assert_eq!(adv.title, "Advanced");
        assert!(adv.advanced);
        assert_eq!(
            adv.blocks,
            vec![
                Block::Markdown("Bonus markdown.".into()),
                Block::Markdown("More bonus.".into()),
            ]
        );
        assert_eq!(doc.visible_sections(Track::Sprint).len(), 1);
    }

    #[test]
    fn frontmatter_advanced_defaults_to_false_and_ignores_surrounding_spaces() {
        let source = "---\ntitle: T\nvolume: v\nslug: v/t\nsummary: s\nest_minutes: 5\n---\n## One\n\nBody.\n";
        let doc = parse_lesson(source).unwrap();
        assert!(!doc.frontmatter.advanced);
        let spaced = "---\ntitle: T\nvolume: v\nslug: v/t\nsummary: s\nest_minutes: 5\nadvanced: true\n---\n## One\n\nBody.\n";
        assert!(parse_lesson(spaced).unwrap().frontmatter.advanced);
    }

    #[test]
    fn unclosed_directive_reports_opener_line() {
        // Header is lines 1..=8; body starts at line 9.
        let err = parse_lesson(&lesson("## One\n\n:::callout\nbody\n")).unwrap_err();
        assert_eq!(err.line, 11);
        assert!(err.message.contains("unclosed"), "{}", err.message);
    }

    #[test]
    fn unknown_directive_reports_line() {
        let err = parse_lesson(&lesson("## One\n\n:::mystery\n:::\n")).unwrap_err();
        assert_eq!(err.line, 11);
        assert!(err.message.contains("mystery"), "{}", err.message);
    }

    #[test]
    fn unknown_visualizer_kind_reports_line() {
        let err =
            parse_lesson(&lesson("## One\n\n:::visualizer kind=spaceship\n:::\n")).unwrap_err();
        assert_eq!(err.line, 11);
        assert!(err.message.contains("spaceship"), "{}", err.message);
    }

    #[test]
    fn nested_directive_reports_inner_line() {
        let err = parse_lesson(&lesson(":::callout\ntext\n:::proof\nx\n:::\n:::\n")).unwrap_err();
        assert_eq!(err.line, 11);
        assert!(err.message.contains("nested"), "{}", err.message);
    }

    #[test]
    fn non_empty_visualizer_body_errors() {
        let err =
            parse_lesson(&lesson("## One\n\n:::visualizer kind=graph\nnot empty\n:::\n"))
                .unwrap_err();
        assert_eq!(err.line, 11);
        assert!(err.message.contains("empty"), "{}", err.message);
    }

    #[test]
    fn missing_directive_body_errors() {
        let callout = parse_lesson(&lesson("## One\n\n:::callout   \n\n:::\n")).unwrap_err();
        assert_eq!(callout.line, 11);
        let proof = parse_lesson(&lesson("## One\n\n:::proof\n:::\n")).unwrap_err();
        assert_eq!(proof.line, 11);
    }

    #[test]
    fn malformed_frontmatter_reports_exact_line() {
        let source = "---\ntitle: T\nvolume: v\nslug: v/t\nsummary: s\nest_minutes: lots\nadvanced: false\n---\n## One\n";
        let err = parse_lesson(source).unwrap_err();
        assert_eq!(err.line, 6);
        assert!(err.message.contains("est_minutes"), "{}", err.message);

        let source = "---\ntitle: T\nvolume v\n---\n";
        let err = parse_lesson(source).unwrap_err();
        assert_eq!(err.line, 3);
    }

    #[test]
    fn frontmatter_unknown_and_duplicate_keys_report_line() {
        let unknown = "---\ntitle: T\nauthor: someone\n---\n";
        let err = parse_lesson(unknown).unwrap_err();
        assert_eq!(err.line, 3);
        assert!(err.message.contains("author"), "{}", err.message);

        let duplicate = "---\ntitle: T\ntitle: U\n---\n";
        let err = parse_lesson(duplicate).unwrap_err();
        assert_eq!(err.line, 3);
        assert!(err.message.contains("duplicate"), "{}", err.message);
    }

    #[test]
    fn frontmatter_structure_errors() {
        assert_eq!(parse_lesson("## No frontmatter\n").unwrap_err().line, 1);
        assert_eq!(parse_lesson("---\ntitle: T\n").unwrap_err().line, 1);
        let missing = "---\ntitle: T\nvolume: v\nslug: v/t\nsummary: s\n---\n";
        let err = parse_lesson(missing).unwrap_err();
        assert!(err.message.contains("est_minutes"), "{}", err.message);
        let bad_bool =
            "---\ntitle: T\nvolume: v\nslug: v/t\nsummary: s\nest_minutes: 5\nadvanced: maybe\n---\n";
        let err = parse_lesson(bad_bool).unwrap_err();
        assert_eq!(err.line, 7);
    }

    #[test]
    fn directive_attribute_errors_report_line() {
        let unknown_attr =
            parse_lesson(&lesson("## One\n\n:::callout mood=\"happy\"\nbody\n:::\n")).unwrap_err();
        assert_eq!(unknown_attr.line, 11);

        let missing_kind = parse_lesson(&lesson("## One\n\n:::visualizer title=\"x\"\n:::\n"))
            .unwrap_err();
        assert_eq!(missing_kind.line, 11);

        let bad_title =
            parse_lesson(&lesson("## One\n\n:::callout title=\"oops\nbody\n:::\n")).unwrap_err();
        assert_eq!(bad_title.line, 11);

        let advanced_attr =
            parse_lesson(&lesson("## One\n\n:::advanced title=\"x\"\n:::\n")).unwrap_err();
        assert_eq!(advanced_attr.line, 11);

        let stray_closer = parse_lesson(&lesson("## One\n\n:::\n")).unwrap_err();
        assert_eq!(stray_closer.line, 11);
    }

    #[test]
    fn hash_headings_inside_callout_and_advanced_do_not_split_sections() {
        let source = lesson(
            ":::callout\n### Sub heading\n\nDetails.\n:::\n\n:::advanced\n## Advanced Heading\n\nContent.\n:::\n",
        );
        let doc = parse_lesson(&source).unwrap();
        assert_eq!(doc.sections.len(), 2);
        assert_eq!(doc.sections[0].title, "Lesson Title");
        assert_eq!(
            doc.sections[0].blocks,
            vec![Block::Callout(CalloutBlock {
                title: "Watch out".into(),
                body: "### Sub heading\n\nDetails.".into(),
            })]
        );
        assert_eq!(doc.sections[1].title, "Advanced Heading");
        assert_eq!(doc.sections[1].id, "advanced-heading");
        assert!(doc.sections[1].advanced);
        assert_eq!(
            doc.sections[1].blocks,
            vec![Block::Markdown("Content.".into())]
        );
    }

    #[test]
    fn empty_advanced_block_creates_nothing() {
        let doc = parse_lesson(&lesson("## One\n\n:::advanced\n\n:::\n")).unwrap();
        assert_eq!(doc.sections.len(), 1);
        assert_eq!(doc.sections[0].blocks.len(), 0);
    }
}
