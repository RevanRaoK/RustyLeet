//! Split-pane Lesson IDE: prose pane, trace player, code pane, local runner.

use std::collections::BTreeMap;
use std::time::Duration;

use dsa_content::{Block, ContentPaths, LessonDoc};
use dsa_core::curriculum::Track;
use dsa_core::trace::LineMap;
use dsa_runner::{
    CompilerChoice, ExecLimits, Language, RunRequest, RunResult, RunnerError, probe_toolchains,
    run_snippet_cases,
};
use dsa_storage::date::CivilDate;
use gpui_kit::base::StyledExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, ClickEvent, Context, Div, Font, FontStyle, FontWeight, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Orientation, Role, ScrollEvent, StyledText, TextRun, Window,
    canvas, div, img, px, relative, rgb, svg,
};

use crate::keymap::{
    CONTEXT_BUTTON, CONTEXT_LESSON, CONTEXT_SPLIT_HANDLE, SplitEnd, SplitHome, SplitLeft,
    SplitLeftLarge, SplitRight, SplitRightLarge, StepBackward, StepForward, TogglePlay,
};
use crate::shell::{RustyLeetApp, SidebarLayout, text_label};
use crate::state::{CaseRunResult, SplitKey, SplitRatio, apply_split_key, format_split_ratio};
pub use crate::state::{LessonSession, LoadedLesson, RunState, SPEEDS};
use crate::theme::{
    FONT_DISPLAY, FONT_MONO, FONT_SANS, ThemeTokens, flatten_alpha, focus_ring, font_features,
};
use crate::viz;

// Symmetric 2rem horizontal margin inside the prose pane.
const PROSE_MARGIN_X: f32 = 32.0;
const SIDEBAR_DOCKED_WIDTH: f32 = 244.0;
const SPLIT_HANDLE_WIDTH: f32 = 6.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeTab {
    pub language: Language,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProseBlock {
    Heading {
        level: u8,
        text: String,
    },
    Paragraph(String),
    Bullet(Vec<String>),
    Ordered(Vec<(String, String)>),
    Code {
        lang: Option<String>,
        code: String,
    },
    CodeGroup {
        tabs: Vec<CodeTab>,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Image {
        alt: String,
        src: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineSpan {
    Text(String),
    Code(String),
    Bold(String),
    BoldCode(String),
}

pub fn load_lesson_session(
    paths: &ContentPaths,
    chapter_slug: &str,
) -> anyhow::Result<LessonSession> {
    use anyhow::Context as _;

    let doc = dsa_content::load_lesson(paths, chapter_slug)?;
    let trace = dsa_content::load_trace(paths, chapter_slug)?;
    let dir = paths.snippet_dir(chapter_slug);
    let mut sources = BTreeMap::new();
    for language in Language::ALL {
        let path = dir.join(language.source_filename());
        let source = std::fs::read_to_string(&path)
            .with_context(|| format!("failed to read snippet {}", path.display()))?;
        sources.insert(language, source);
    }
    let tests_path = dir.join("tests.json");
    let cases = match std::fs::read_to_string(&tests_path) {
        Ok(source) => {
            let tests: dsa_content::TestFile = serde_json::from_str(&source)
                .with_context(|| format!("failed to parse {}", tests_path.display()))?;
            tests.cases
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(err) => {
            return Err(anyhow::anyhow!(
                "failed to read {}: {err}",
                tests_path.display()
            ));
        }
    };
    let toc_section = doc.sections.first().map(|section| section.id.clone());

    Ok(LessonSession {
        loaded: LoadedLesson {
            chapter_slug: chapter_slug.to_string(),
            doc,
            trace,
            sources,
            cases,
        },
        language: Language::Cpp20,
        step: 0,
        playing: false,
        speed_idx: 1,
        run_state: RunState::Idle,
        toc_section,
        progress_pct: 0.0,
    })
}

pub fn line_for_language(line_map: &LineMap, language: Language) -> usize {
    match language {
        Language::Cpp20 => line_map.cpp,
        Language::C17 => line_map.c,
        Language::Python3 => line_map.py,
        Language::Java => line_map.java,
    }
}

/// Horizontal scroll extent for nowrap monospace code at 12px plus gutter/padding.
pub fn code_pane_content_width(lines: &[&str]) -> f32 {
    let max_chars = lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);
    (max_chars as f32 * 7.5) + 76.0
}

pub fn apply_trace_step(session: &mut LessonSession, delta: i32) {
    let count = session.loaded.trace.step_count();
    if count == 0 {
        session.step = 0;
        session.playing = false;
        return;
    }
    let last = count - 1;
    let next = (session.step as i64 + i64::from(delta)).clamp(0, last as i64) as usize;
    session.step = next;
    if next == last && delta > 0 {
        session.playing = false;
    }
}

pub fn select_featured_case(cases: &[CaseRunResult]) -> Option<&CaseRunResult> {
    cases.iter().find(|case| !case.passed).or_else(|| {
        cases.iter().max_by_key(|case| {
            case.stdin.len() + case.stdout.len() + case.expected.len() + case.name.len()
        })
    })
}

#[cfg(test)]
pub fn advance_run_state(
    session: &mut LessonSession,
    result: Result<RunResult, RunnerError>,
    expected: Option<&str>,
) {
    session.run_state = match result {
        Ok(result) => {
            let passed = expected.map(|expected| {
                result.exit_code == 0 && result.stdout.trim_end() == expected.trim_end()
            });
            let case = CaseRunResult {
                name: expected
                    .map(|_| "case".to_string())
                    .unwrap_or_else(|| "(no expected output)".to_string()),
                stdin: String::new(),
                expected: expected.unwrap_or_default().to_string(),
                stdout: result.stdout.clone(),
                stderr: result.stderr.clone(),
                exit_code: result.exit_code,
                passed: passed.unwrap_or(result.exit_code == 0),
            };
            RunState::Done {
                language: result.language,
                passed,
                passed_count: usize::from(case.passed && passed.is_some()),
                total_count: usize::from(passed.is_some()),
                cases: vec![case],
                stdout: result.stdout.clone(),
                stderr: result.stderr.clone(),
                compiler: result.compiler.clone(),
                duration_ms: result.duration_ms,
            }
        }
        Err(err) => RunState::Failed(err.to_string()),
    };
}

pub fn advance_run_state_cases(
    session: &mut LessonSession,
    language: Language,
    expected_cases: &[dsa_content::TestCase],
    result: Result<Vec<RunResult>, RunnerError>,
) {
    session.run_state = match result {
        Ok(results) => {
            let compiler = results
                .first()
                .map(|result| result.compiler.clone())
                .unwrap_or_default();
            let duration_ms = results.iter().map(|result| result.duration_ms).sum();
            let language = results
                .first()
                .map(|result| result.language)
                .unwrap_or(language);
            let mut case_results = Vec::with_capacity(results.len());
            let mut passed_count = 0usize;
            for (index, run) in results.into_iter().enumerate() {
                let expected_case = expected_cases.get(index);
                let name = expected_case
                    .map(|case| case.name.clone())
                    .unwrap_or_else(|| format!("case {}", index + 1));
                let stdin = expected_case
                    .map(|case| case.stdin.clone())
                    .unwrap_or_default();
                let expected = expected_case
                    .map(|case| case.expected_stdout.clone())
                    .unwrap_or_default();
                let passed = match expected_case {
                    Some(_) => run.exit_code == 0 && run.stdout.trim_end() == expected.trim_end(),
                    None => run.exit_code == 0,
                };
                if passed {
                    passed_count += 1;
                }
                case_results.push(CaseRunResult {
                    name,
                    stdin,
                    expected,
                    stdout: run.stdout,
                    stderr: run.stderr,
                    exit_code: run.exit_code,
                    passed,
                });
            }
            let total_count = expected_cases.len();
            let passed = if total_count == 0 {
                None
            } else {
                Some(passed_count == total_count)
            };
            let featured = select_featured_case(&case_results);
            let stdout = featured.map(|case| case.stdout.clone()).unwrap_or_default();
            let stderr = featured.map(|case| case.stderr.clone()).unwrap_or_default();
            RunState::Done {
                language,
                passed,
                passed_count,
                total_count,
                cases: case_results,
                stdout,
                stderr,
                compiler,
                duration_ms,
            }
        }
        Err(err) => RunState::Failed(err.to_string()),
    };
}

pub fn build_markdown_blocks(text: &str) -> Vec<ProseBlock> {
    fn flush_paragraph(paragraph: &mut Vec<String>, blocks: &mut Vec<ProseBlock>) {
        if !paragraph.is_empty() {
            blocks.push(ProseBlock::Paragraph(paragraph.join(" ")));
            paragraph.clear();
        }
    }

    fn flush_bullets(bullets: &mut Vec<String>, blocks: &mut Vec<ProseBlock>) {
        if !bullets.is_empty() {
            blocks.push(ProseBlock::Bullet(std::mem::take(bullets)));
        }
    }

    fn flush_ordered(ordered: &mut Vec<(String, String)>, blocks: &mut Vec<ProseBlock>) {
        if !ordered.is_empty() {
            blocks.push(ProseBlock::Ordered(std::mem::take(ordered)));
        }
    }

    fn ordered_item(line: &str) -> Option<(String, String)> {
        if line.starts_with([' ', '\t']) {
            return None;
        }
        let trimmed = line;
        let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
        if digits == 0 {
            return None;
        }
        let rest = trimmed[digits..].strip_prefix('.')?;
        if !rest.starts_with(char::is_whitespace) {
            return None;
        }
        let item = rest.trim();
        if item.is_empty() {
            return None;
        }
        Some((format!("{}.", &trimmed[..digits]), item.to_string()))
    }

    fn append_continuation(item: &mut String, continuation: &str) {
        if !item.is_empty() {
            item.push(' ');
        }
        item.push_str(continuation);
    }

    fn heading(line: &str) -> Option<(u8, String)> {
        let trimmed = line.trim_start();
        let level = trimmed.chars().take_while(|&ch| ch == '#').count();
        if !(1..=6).contains(&level) {
            return None;
        }
        let rest = trimmed[level..].strip_prefix(' ')?;
        let title = rest.trim();
        if title.is_empty() {
            None
        } else {
            Some((level as u8, title.to_string()))
        }
    }

    fn image(line: &str) -> Option<(String, String)> {
        let trimmed = line.trim();
        let inner = trimmed.strip_prefix("![")?.strip_suffix(')')?;
        let (alt, src) = inner.split_once("](")?;
        let src = src.trim();
        if src.is_empty() {
            return None;
        }
        Some((alt.trim().to_string(), src.to_string()))
    }

    fn fence_open(line: &str) -> Option<(char, usize, Option<String>)> {
        let trimmed = line.trim_start();
        let marker = trimmed.chars().next()?;
        if marker != '`' && marker != '~' {
            return None;
        }
        let count = trimmed.chars().take_while(|&ch| ch == marker).count();
        if count < 3 {
            return None;
        }
        let info = trimmed[count..].trim();
        let lang = info
            .split_whitespace()
            .next()
            .map(str::to_ascii_lowercase)
            .filter(|value| !value.is_empty());
        Some((marker, count, lang))
    }

    fn split_table_row(line: &str) -> Option<Vec<String>> {
        let trimmed = line.trim();
        if !trimmed.contains('|') {
            return None;
        }
        let mut cells = Vec::new();
        let mut current = String::new();
        let mut in_code = false;
        for ch in trimmed.chars() {
            if ch == '`' {
                in_code = !in_code;
                current.push(ch);
            } else if ch == '|' && !in_code {
                cells.push(std::mem::take(&mut current));
            } else {
                current.push(ch);
            }
        }
        cells.push(current);
        if trimmed.starts_with('|') && cells.first().is_some_and(|cell| cell.trim().is_empty()) {
            cells.remove(0);
        }
        if trimmed.ends_with('|') && cells.last().is_some_and(|cell| cell.trim().is_empty()) {
            cells.pop();
        }
        if cells.is_empty() {
            None
        } else {
            Some(
                cells
                    .into_iter()
                    .map(|cell| cell.trim().to_string())
                    .collect(),
            )
        }
    }

    fn table_delimiter_columns(line: &str) -> Option<usize> {
        let cells = split_table_row(line)?;
        if cells.is_empty() {
            return None;
        }
        for cell in &cells {
            let cell = cell.trim();
            let cell = cell.strip_prefix(':').unwrap_or(cell);
            let cell = cell.strip_suffix(':').unwrap_or(cell);
            if cell.len() < 3 || !cell.chars().all(|ch| ch == '-') {
                return None;
            }
        }
        Some(cells.len())
    }

    let lines: Vec<&str> = text
        .lines()
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    let mut blocks = Vec::new();
    let mut paragraph: Vec<String> = Vec::new();
    let mut bullets: Vec<String> = Vec::new();
    let mut ordered: Vec<(String, String)> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some((marker, fence_len, lang)) = fence_open(line) {
            flush_paragraph(&mut paragraph, &mut blocks);
            flush_bullets(&mut bullets, &mut blocks);
            flush_ordered(&mut ordered, &mut blocks);
            i += 1;
            let mut code_lines = Vec::new();
            while i < lines.len() {
                let candidate = lines[i].trim_start();
                let count = candidate.chars().take_while(|&ch| ch == marker).count();
                if count >= fence_len && candidate[count..].trim().is_empty() {
                    i += 1;
                    break;
                }
                code_lines.push(lines[i]);
                i += 1;
            }
            blocks.push(ProseBlock::Code {
                lang,
                code: code_lines.join("\n"),
            });
            continue;
        }
        if line.trim().is_empty() {
            flush_paragraph(&mut paragraph, &mut blocks);
            flush_bullets(&mut bullets, &mut blocks);
            flush_ordered(&mut ordered, &mut blocks);
            i += 1;
            continue;
        }
        if let Some((level, title)) = heading(line) {
            flush_paragraph(&mut paragraph, &mut blocks);
            flush_bullets(&mut bullets, &mut blocks);
            flush_ordered(&mut ordered, &mut blocks);
            blocks.push(ProseBlock::Heading { level, text: title });
            i += 1;
            continue;
        }
        if let Some((alt, src)) = image(line) {
            flush_paragraph(&mut paragraph, &mut blocks);
            flush_bullets(&mut bullets, &mut blocks);
            flush_ordered(&mut ordered, &mut blocks);
            blocks.push(ProseBlock::Image { alt, src });
            i += 1;
            continue;
        }
        if line.contains('|')
            && i + 1 < lines.len()
            && let Some(headers) = split_table_row(line)
            && let Some(columns) = table_delimiter_columns(lines[i + 1])
            && columns == headers.len()
        {
            flush_paragraph(&mut paragraph, &mut blocks);
            flush_bullets(&mut bullets, &mut blocks);
            flush_ordered(&mut ordered, &mut blocks);
            i += 2;
            let mut rows = Vec::new();
            while i < lines.len() {
                let row_line = lines[i];
                if row_line.trim().is_empty() || !row_line.contains('|') {
                    break;
                }
                let Some(mut cells) = split_table_row(row_line) else {
                    break;
                };
                if cells.len() < headers.len() {
                    cells.resize(headers.len(), String::new());
                } else if cells.len() > headers.len() {
                    cells.truncate(headers.len());
                }
                rows.push(cells);
                i += 1;
            }
            blocks.push(ProseBlock::Table { headers, rows });
            continue;
        }
        let indented = line.starts_with([' ', '\t']);
        if indented && (!bullets.is_empty() || !ordered.is_empty()) {
            let continuation = line.trim();
            if let Some(last) = bullets.last_mut() {
                append_continuation(last, continuation);
            } else if let Some((_, last)) = ordered.last_mut() {
                append_continuation(last, continuation);
            }
            i += 1;
            continue;
        }
        // Only start a list at an unindented line outside a paragraph, so wrapped
        // prose such as "2. ..." or "- 1)" stays in its paragraph.
        if !indented
            && paragraph.is_empty()
            && ordered.is_empty()
            && let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* "))
        {
            bullets.push(item.trim().to_string());
            i += 1;
            continue;
        }
        if !indented
            && paragraph.is_empty()
            && bullets.is_empty()
            && let Some((marker, item)) = ordered_item(line)
        {
            ordered.push((marker, item));
            i += 1;
            continue;
        }
        flush_bullets(&mut bullets, &mut blocks);
        flush_ordered(&mut ordered, &mut blocks);
        paragraph.push(line.trim().to_string());
        i += 1;
    }
    flush_paragraph(&mut paragraph, &mut blocks);
    flush_bullets(&mut bullets, &mut blocks);
    flush_ordered(&mut ordered, &mut blocks);
    group_code_blocks(blocks)
}

fn code_language(info: &str) -> Option<Language> {
    match info.trim().to_ascii_lowercase().as_str() {
        "cpp" | "c++" | "c++20" => Some(Language::Cpp20),
        "c" | "c17" => Some(Language::C17),
        "python" | "py" | "python3" | "python3.12" => Some(Language::Python3),
        "java" => Some(Language::Java),
        _ => None,
    }
}

fn label_language(text: &str) -> Option<Language> {
    let cleaned = text
        .trim()
        .trim_matches(|ch: char| ch == '*' || ch == ':' || ch.is_whitespace());
    match cleaned.to_ascii_lowercase().as_str() {
        "c++20" => Some(Language::Cpp20),
        "c17" => Some(Language::C17),
        "python 3.12+" | "python 3.12" => Some(Language::Python3),
        "java" => Some(Language::Java),
        _ => None,
    }
}

fn label_block_language(block: &ProseBlock) -> Option<Language> {
    match block {
        ProseBlock::Paragraph(text) => label_language(text),
        ProseBlock::Heading { text, .. } => label_language(text),
        _ => None,
    }
}

fn code_block_language(block: &ProseBlock) -> Option<(Language, &str)> {
    match block {
        ProseBlock::Code {
            lang: Some(lang),
            code,
        } => code_language(lang).map(|language| (language, code.as_str())),
        _ => None,
    }
}

fn group_code_blocks(blocks: Vec<ProseBlock>) -> Vec<ProseBlock> {
    let mut grouped = Vec::new();
    let mut index = 0usize;
    while index < blocks.len() {
        let group_start = if let Some((language, _)) = code_block_language(&blocks[index]) {
            Some((index, language))
        } else if let Some(label) = label_block_language(&blocks[index]) {
            if index + 1 < blocks.len()
                && let Some((next_language, _)) = code_block_language(&blocks[index + 1])
                && next_language == label
            {
                Some((index + 1, next_language))
            } else {
                None
            }
        } else {
            None
        };
        let Some((code_index, _)) = group_start else {
            grouped.push(blocks[index].clone());
            index += 1;
            continue;
        };
        let mut tabs = Vec::new();
        let mut cursor = code_index;
        while cursor < blocks.len() {
            if let Some((language, code)) = code_block_language(&blocks[cursor]) {
                if tabs.iter().any(|tab: &CodeTab| tab.language == language) {
                    break;
                }
                tabs.push(CodeTab {
                    language,
                    code: code.to_string(),
                });
                cursor += 1;
                continue;
            }
            if let Some(label) = label_block_language(&blocks[cursor])
                && cursor + 1 < blocks.len()
                && let Some((next_language, _)) = code_block_language(&blocks[cursor + 1])
                && next_language == label
                && !tabs
                    .iter()
                    .any(|tab: &CodeTab| tab.language == next_language)
            {
                cursor += 1;
                continue;
            }
            break;
        }
        if tabs.len() >= 2 {
            tabs.sort_by_key(|tab| {
                Language::ALL
                    .iter()
                    .position(|language| *language == tab.language)
                    .unwrap_or(usize::MAX)
            });
            grouped.push(ProseBlock::CodeGroup { tabs });
            index = cursor;
        } else {
            grouped.push(blocks[index].clone());
            index += 1;
        }
    }
    grouped
}

pub fn selected_code_tab_index(tabs: &[CodeTab], language: Language) -> usize {
    tabs.iter()
        .position(|tab| tab.language == language)
        .unwrap_or(0)
}

pub fn toc_display_label(title: &str) -> String {
    if let Some((before, _)) = title.split_once(':') {
        let short = before.trim();
        if !short.is_empty() {
            return short.to_string();
        }
    }
    title.trim().to_string()
}

pub fn parse_inline(text: &str) -> Vec<InlineSpan> {
    parse_inline_styled(text, false)
}

fn parse_inline_styled(text: &str, bold: bool) -> Vec<InlineSpan> {
    let mut spans = Vec::new();
    let mut buffer = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix('`')
            && let Some(end) = after.find('`')
            && end > 0
        {
            if !buffer.is_empty() {
                let value = std::mem::take(&mut buffer);
                spans.push(if bold {
                    InlineSpan::Bold(value)
                } else {
                    InlineSpan::Text(value)
                });
            }
            let code = after[..end].to_string();
            spans.push(if bold {
                InlineSpan::BoldCode(code)
            } else {
                InlineSpan::Code(code)
            });
            rest = &after[end + 1..];
            continue;
        }
        if let Some(after) = rest.strip_prefix("**")
            && let Some(end) = after.find("**")
            && end > 0
        {
            if !buffer.is_empty() {
                let value = std::mem::take(&mut buffer);
                spans.push(if bold {
                    InlineSpan::Bold(value)
                } else {
                    InlineSpan::Text(value)
                });
            }
            spans.extend(parse_inline_styled(&after[..end], true));
            rest = &after[end + 2..];
            continue;
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        buffer.push(ch);
        rest = &rest[ch.len_utf8()..];
    }
    if !buffer.is_empty() {
        spans.push(if bold {
            InlineSpan::Bold(buffer)
        } else {
            InlineSpan::Text(buffer)
        });
    }
    spans
}

pub fn resolve_toc_section(
    doc: &LessonDoc,
    track: Track,
    selected: Option<&str>,
) -> Option<String> {
    let visible = doc.visible_sections(track);
    if let Some(selected) = selected
        && visible.iter().any(|section| section.id == selected)
    {
        return Some(selected.to_string());
    }
    visible.first().map(|section| section.id.clone())
}

pub fn playback_interval_ms(speed: f32) -> u64 {
    let speed = if speed.is_finite() && speed > 0.0 {
        speed
    } else {
        1.0
    };
    (400.0 / speed) as u64
}

pub fn cycle_speed_index(index: usize) -> usize {
    (index + 1) % SPEEDS.len()
}

pub fn lesson_progress_pct(offset_y: f32, max_y: f32) -> f32 {
    if !offset_y.is_finite() || !max_y.is_finite() {
        return 0.0;
    }
    if max_y <= 0.0 {
        return 100.0;
    }
    ((-offset_y) / max_y).clamp(0.0, 1.0) * 100.0
}

pub fn run_request_for(
    paths: &ContentPaths,
    chapter_slug: &str,
    language: Language,
    stdin: Option<&str>,
) -> RunRequest {
    RunRequest {
        language,
        source: paths
            .snippet_dir(chapter_slug)
            .join(language.source_filename()),
        stdin: stdin.unwrap_or_default().to_string(),
        sanitize: false,
        compiler: CompilerChoice::Auto,
    }
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or(0)
}

fn format_speed(speed: f32) -> String {
    if (speed.fract()).abs() < 1e-6 {
        format!("{speed:.0}×")
    } else {
        format!("{speed}×")
    }
}

fn render_inline_text(
    id: String,
    text: &str,
    tokens: &ThemeTokens,
    color: u32,
) -> gpui_kit::Stateful<Div> {
    let spans = parse_inline(text);
    let plain: String = spans
        .iter()
        .map(|span| match span {
            InlineSpan::Text(value)
            | InlineSpan::Code(value)
            | InlineSpan::Bold(value)
            | InlineSpan::BoldCode(value) => value.as_str(),
        })
        .collect();
    let mut container = div()
        .id(id)
        .aria_label(plain.clone())
        .w_full()
        .min_w(px(0.));
    if plain.is_empty() {
        return container;
    }
    let mut runs = Vec::new();
    for span in spans {
        let (content, family, weight, background) = match span {
            InlineSpan::Text(value) => (value, FONT_SANS, FontWeight::NORMAL, None),
            InlineSpan::Code(value) => {
                (value, FONT_MONO, FontWeight::NORMAL, Some(tokens.surface_2))
            }
            InlineSpan::Bold(value) => (value, FONT_SANS, FontWeight::BOLD, None),
            InlineSpan::BoldCode(value) => {
                (value, FONT_MONO, FontWeight::BOLD, Some(tokens.surface_2))
            }
        };
        if content.is_empty() {
            continue;
        }
        runs.push(TextRun {
            len: content.len(),
            font: Font {
                family: family.into(),
                features: font_features(),
                fallbacks: None,
                weight,
                style: FontStyle::default(),
            },
            color: rgb(color).into(),
            background_color: background.map(|hex| rgb(hex).into()),
            underline: None,
            strikethrough: None,
        });
    }
    container = container.child(StyledText::new(plain).with_runs(runs));
    container
}

fn render_prose_block(
    tokens: &ThemeTokens,
    block: &ProseBlock,
    id: String,
    selected_language: Language,
    cx: &mut Context<RustyLeetApp>,
) -> AnyElement {
    let ring_color = rgb(tokens.accent_text);
    match block {
        ProseBlock::Heading { level, text } => {
            let size = match level {
                1 => 26.0,
                2 => 22.0,
                3 => 18.0,
                _ => 16.0,
            };
            div()
                .id(id.clone())
                .role(Role::Heading)
                .aria_level(*level as usize)
                .w_full()
                .min_w(px(0.))
                .font_family(FONT_DISPLAY)
                .font_weight(FontWeight::BOLD)
                .text_size(px(size))
                .text_color(rgb(tokens.ink))
                .child(text_label(format!("{id}-text"), text.clone()))
                .into_any_element()
        }
        ProseBlock::Paragraph(text) => render_inline_text(id, text, tokens, tokens.ink_secondary)
            .text_size(px(17.))
            .into_any_element(),
        ProseBlock::Bullet(items) => {
            let mut list = div().id(id.clone()).w_full().flex().flex_col().gap(px(4.));
            for (index, item) in items.iter().enumerate() {
                list = list.child(
                    div()
                        .w_full()
                        .min_w(px(0.))
                        .h_flex()
                        .items_start()
                        .gap(px(8.))
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(17.))
                                .text_color(rgb(tokens.ink_muted))
                                .child(text_label(format!("{id}-bullet-{index}"), "•")),
                        )
                        .child(
                            render_inline_text(
                                format!("{id}-item-{index}"),
                                item,
                                tokens,
                                tokens.ink_secondary,
                            )
                            .text_size(px(17.))
                            .flex_1()
                            .min_w(px(0.)),
                        ),
                );
            }
            list.into_any_element()
        }
        ProseBlock::Ordered(items) => {
            let mut list = div().id(id.clone()).w_full().flex().flex_col().gap(px(4.));
            for (index, (marker, item)) in items.iter().enumerate() {
                list = list.child(
                    div()
                        .w_full()
                        .min_w(px(0.))
                        .h_flex()
                        .items_start()
                        .gap(px(8.))
                        .child(
                            div()
                                .flex_shrink_0()
                                .min_w(px(24.))
                                .text_size(px(17.))
                                .text_color(rgb(tokens.ink_muted))
                                .child(text_label(format!("{id}-marker-{index}"), marker.clone())),
                        )
                        .child(
                            render_inline_text(
                                format!("{id}-item-{index}"),
                                item,
                                tokens,
                                tokens.ink_secondary,
                            )
                            .text_size(px(17.))
                            .flex_1()
                            .min_w(px(0.)),
                        ),
                );
            }
            list.into_any_element()
        }
        ProseBlock::Code { code, .. } => div()
            .id(id.clone())
            .w_full()
            .min_w(px(0.))
            .overflow_x_scroll()
            .rounded(px(8.))
            .border_1()
            .border_color(rgb(tokens.line))
            .bg(rgb(tokens.surface_code))
            .p(px(10.))
            .font_family(FONT_MONO)
            .font_features(font_features())
            .text_size(px(14.))
            .text_color(rgb(tokens.ink))
            .child(text_label(format!("{id}-code"), code.clone()))
            .into_any_element(),
        ProseBlock::CodeGroup { tabs } => {
            let selected = selected_code_tab_index(tabs, selected_language);
            let active_code = tabs
                .get(selected)
                .map(|tab| tab.code.clone())
                .unwrap_or_default();
            let mut tab_row = div()
                .id(format!("{id}-tabs"))
                .role(Role::TabList)
                .aria_label("Code languages")
                .w_full()
                .h_flex()
                .flex_wrap()
                .gap(px(4.))
                .px(px(8.))
                .py(px(6.))
                .border_b_1()
                .border_color(rgb(tokens.line))
                .bg(rgb(tokens.surface_2));
            for (index, tab) in tabs.iter().enumerate() {
                let is_selected = index == selected;
                let tab_language = tab.language;
                let tab_id = format!("{id}-tab-{}", tab.language.source_filename());
                let bg = if is_selected {
                    rgb(tokens.accent)
                } else {
                    rgb(tokens.surface)
                };
                let fg = if is_selected {
                    rgb(0xFFFFFF)
                } else {
                    rgb(tokens.ink_secondary)
                };
                let hover = if is_selected {
                    rgb(tokens.accent)
                } else {
                    rgb(tokens.control_border)
                };
                let border = if is_selected {
                    rgb(tokens.accent)
                } else {
                    rgb(tokens.control_border)
                };
                let weight = if is_selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                };
                tab_row = tab_row.child(
                    div()
                        .id(tab_id.clone())
                        .role(Role::Tab)
                        .aria_label(tab.language.label())
                        .aria_selected(is_selected)
                        .h_flex()
                        .justify_center()
                        .h(px(26.))
                        .px(px(9.))
                        .rounded(px(5.))
                        .border_1()
                        .border_color(border)
                        .bg(bg)
                        .text_size(px(12.))
                        .font_family(FONT_MONO)
                        .font_weight(weight)
                        .text_color(fg)
                        .key_context(CONTEXT_BUTTON)
                        .tab_index(0)
                        .cursor_pointer()
                        .hover(move |style| style.bg(hover))
                        .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                            if let Some(session) = &mut this.lesson_session {
                                session.language = tab_language;
                            }
                            cx.notify();
                        }))
                        .child(text_label(format!("{tab_id}-label"), tab.language.label())),
                );
            }
            div()
                .id(id.clone())
                .w_full()
                .min_w(px(0.))
                .rounded(px(8.))
                .border_1()
                .border_color(rgb(tokens.line))
                .bg(rgb(tokens.surface_code))
                .overflow_hidden()
                .child(tab_row)
                .child(
                    div()
                        .id(format!("{id}-code-scroll"))
                        .w_full()
                        .min_w(px(0.))
                        .overflow_x_scroll()
                        .p(px(10.))
                        .font_family(FONT_MONO)
                        .font_features(font_features())
                        .text_size(px(14.))
                        .text_color(rgb(tokens.ink))
                        .child(text_label(format!("{id}-code"), active_code)),
                )
                .into_any_element()
        }
        ProseBlock::Table { headers, rows } => {
            let columns = headers.len().max(1);
            let mut table = div()
                .id(id.clone())
                .min_w(px(440.))
                .flex()
                .flex_col()
                .rounded(px(6.))
                .border_1()
                .border_color(rgb(tokens.line))
                .overflow_hidden();
            let mut header_row = div()
                .id(format!("{id}-head"))
                .h_flex()
                .w_full()
                .bg(rgb(tokens.surface_2))
                .border_b_1()
                .border_color(rgb(tokens.line));
            for (col, cell) in headers.iter().enumerate() {
                let cell_id = format!("{id}-h-{col}");
                let mut cell_el = div()
                    .id(cell_id.clone())
                    .flex_1()
                    .min_w(px(110.))
                    .px(px(10.))
                    .py(px(7.))
                    .text_size(px(14.))
                    .text_color(rgb(tokens.ink));
                if col + 1 < columns {
                    cell_el = cell_el.border_r_1().border_color(rgb(tokens.line));
                }
                header_row = header_row.child(cell_el.child(render_inline_text(
                    format!("{cell_id}-text"),
                    cell,
                    tokens,
                    tokens.ink,
                )));
            }
            table = table.child(header_row);
            for (row_index, row) in rows.iter().enumerate() {
                let mut row_el = div()
                    .id(format!("{id}-r-{row_index}"))
                    .h_flex()
                    .w_full()
                    .bg(rgb(tokens.surface));
                if row_index + 1 < rows.len() {
                    row_el = row_el.border_b_1().border_color(rgb(tokens.line));
                }
                for col in 0..columns {
                    let cell_text = row.get(col).map(String::as_str).unwrap_or("");
                    let cell_id = format!("{id}-r-{row_index}-c-{col}");
                    let mut cell_el = div()
                        .id(cell_id.clone())
                        .flex_1()
                        .min_w(px(110.))
                        .px(px(10.))
                        .py(px(6.))
                        .text_size(px(14.));
                    if col + 1 < columns {
                        cell_el = cell_el.border_r_1().border_color(rgb(tokens.line));
                    }
                    row_el = row_el.child(cell_el.child(render_inline_text(
                        format!("{cell_id}-text"),
                        cell_text,
                        tokens,
                        tokens.ink_secondary,
                    )));
                }
                table = table.child(row_el);
            }
            div()
                .id(format!("{id}-scroll"))
                .w_full()
                .min_w(px(0.))
                .overflow_x_scroll()
                .child(table)
                .into_any_element()
        }
        ProseBlock::Image { alt, src } => {
            let path = format!("content/{}", src.trim_start_matches('/'));
            div()
                .id(id)
                .role(Role::Image)
                .aria_label(alt.clone())
                .w_full()
                .min_w(px(0.))
                .flex()
                .justify_center()
                .rounded(px(8.))
                .border_1()
                .border_color(rgb(tokens.line))
                .bg(rgb(tokens.surface_code))
                .p(px(8.))
                .child(
                    img(path)
                        .w_full()
                        .h(px(220.))
                        .object_fit(gpui_kit::ObjectFit::Contain),
                )
                .into_any_element()
        }
    }
}

fn render_prose_markdown(
    tokens: &ThemeTokens,
    text: &str,
    prefix: &str,
    container: gpui_kit::Stateful<Div>,
    selected_language: Language,
    cx: &mut Context<RustyLeetApp>,
) -> gpui_kit::Stateful<Div> {
    let mut out = container;
    for (index, block) in build_markdown_blocks(text).into_iter().enumerate() {
        out = out.child(render_prose_block(
            tokens,
            &block,
            format!("{prefix}-{index}"),
            selected_language,
            cx,
        ));
    }
    out
}

fn render_run_output(tokens: &ThemeTokens, id: &str, label: &str, text: &str) -> Div {
    let body = if text.is_empty() {
        "(empty)".to_string()
    } else {
        text.to_string()
    };
    div()
        .w_full()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .font_family(FONT_MONO)
                .text_size(px(12.))
                .text_color(rgb(tokens.ink_muted))
                .child(text_label(format!("{id}-label"), label.to_string())),
        )
        .child(
            div()
                .id(format!("{id}-scroll"))
                .overflow_x_scroll()
                .font_family(FONT_MONO)
                .text_size(px(12.))
                .text_color(rgb(tokens.ink))
                .child(text_label(format!("{id}-text"), body)),
        )
}

fn render_case_card(
    tokens: &ThemeTokens,
    id: &str,
    case: &CaseRunResult,
) -> gpui_kit::Stateful<Div> {
    let (status, color) = if case.passed {
        ("PASS", tokens.success)
    } else {
        ("FAIL", tokens.danger)
    };
    let header = div()
        .h_flex()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .font_family(FONT_MONO)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(12.))
                .text_color(rgb(color))
                .child(text_label(format!("{id}-status"), status)),
        )
        .child(
            div()
                .font_family(FONT_MONO)
                .text_size(px(12.))
                .text_color(rgb(tokens.ink))
                .child(text_label(format!("{id}-name"), case.name.clone())),
        );
    let pair = div()
        .h_flex()
        .items_start()
        .gap(px(8.))
        .child(div().flex_1().min_w(px(0.)).child(render_run_output(
            tokens,
            &format!("{id}-stdin"),
            "stdin",
            &case.stdin,
        )))
        .child(div().flex_1().min_w(px(0.)).child(render_run_output(
            tokens,
            &format!("{id}-stdout"),
            "stdout",
            &case.stdout,
        )));
    let mut card = div()
        .id(id.to_string())
        .w_full()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .p(px(8.))
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(tokens.line))
        .bg(rgb(tokens.surface))
        .child(header)
        .child(pair)
        .child(render_run_output(
            tokens,
            &format!("{id}-expected"),
            "expected",
            &case.expected,
        ));
    if !case.stderr.is_empty() {
        card = card.child(render_run_output(
            tokens,
            &format!("{id}-stderr"),
            "stderr",
            &case.stderr,
        ));
    }
    card
}

fn render_run_drawer(
    tokens: &ThemeTokens,
    run_state: &RunState,
    language: Language,
    cx: &mut Context<RustyLeetApp>,
) -> gpui_kit::Stateful<Div> {
    let close_hover_bg = rgb(tokens.surface);
    let ring_color = rgb(tokens.accent_text);
    let header = div()
        .h_flex()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .h_flex()
                .gap(px(8.))
                .font_family(FONT_MONO)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(12.))
                .text_color(rgb(tokens.ink))
                .child(text_label("lesson-run-heading", "Local run"))
                .child(
                    div()
                        .text_color(rgb(tokens.ink_muted))
                        .font_weight(FontWeight::NORMAL)
                        .child(text_label(
                            "lesson-run-lang",
                            format!("{} · {}", language.label(), language.source_filename()),
                        )),
                ),
        )
        .child(
            div()
                .id("lesson-run-close")
                .role(Role::Button)
                .aria_label("Close local run panel")
                .h_flex()
                .justify_center()
                .h(px(24.))
                .px(px(8.))
                .rounded(px(5.))
                .border_1()
                .border_color(rgb(tokens.control_border))
                .text_size(px(12.))
                .text_color(rgb(tokens.ink_secondary))
                .key_context(CONTEXT_BUTTON)
                .tab_index(0)
                .cursor_pointer()
                .hover(move |style| style.bg(close_hover_bg))
                .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                    this.lesson_run_open = false;
                    cx.notify();
                }))
                .child(text_label("lesson-run-close-label", "Close")),
        );

    let mut drawer = div()
        .id("lesson-run-drawer")
        .role(Role::Status)
        .aria_label("Local run output")
        .flex_shrink_0()
        .max_h(px(320.))
        .overflow_y_scroll()
        .border_t_1()
        .border_color(rgb(tokens.line))
        .bg(rgb(tokens.surface_2))
        .px(px(14.))
        .py(px(10.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(header);

    match run_state {
        RunState::Idle => {
            drawer = drawer.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(tokens.ink_muted))
                    .child(text_label(
                        "lesson-run-idle",
                        "Press Run locally to execute the current snippet against every test case.",
                    )),
            );
        }
        RunState::Running => {
            drawer = drawer.child(
                div()
                    .id("lesson-run-status")
                    .role(Role::Status)
                    .text_size(px(12.))
                    .font_family(FONT_MONO)
                    .text_color(rgb(tokens.ink_secondary))
                    .child(text_label(
                        "lesson-run-status-text",
                        "Running locally (not sandboxed)...",
                    )),
            );
        }
        RunState::Done {
            language: ran_language,
            passed,
            passed_count,
            total_count,
            cases,
            stdout,
            stderr,
            compiler,
            duration_ms,
        } => {
            let (label, color) = match (passed, total_count) {
                (Some(true), total) => (format!("PASS {passed_count}/{total}"), tokens.success),
                (Some(false), total) => (format!("FAIL {passed_count}/{total}"), tokens.danger),
                _ => ("RAN (no expected output)".to_string(), tokens.ink_secondary),
            };
            let summary = format!("{label} · {} · {} ms", ran_language.label(), duration_ms);
            drawer = drawer.child(
                div()
                    .id("lesson-run-status")
                    .role(Role::Status)
                    .aria_label(summary.clone())
                    .h_flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .px(px(8.))
                    .py(px(4.))
                    .rounded(px(6.))
                    .bg(rgb(tokens.surface))
                    .font_family(FONT_MONO)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(12.))
                    .text_color(rgb(color))
                    .child(text_label("lesson-run-status-text", summary))
                    .child(
                        div()
                            .font_weight(FontWeight::NORMAL)
                            .text_color(rgb(tokens.ink_muted))
                            .child(text_label(
                                "lesson-run-compiler",
                                format!("compiler: {compiler}"),
                            )),
                    ),
            );
            if !cases.is_empty() {
                let featured_index = cases
                    .iter()
                    .enumerate()
                    .find_map(|(index, case)| (!case.passed).then_some(index))
                    .or_else(|| {
                        cases
                            .iter()
                            .enumerate()
                            .max_by_key(|(_, case)| {
                                case.stdin.len()
                                    + case.stdout.len()
                                    + case.expected.len()
                                    + case.name.len()
                            })
                            .map(|(index, _)| index)
                    });
                let mut list = div()
                    .id("lesson-run-case-list")
                    .w_full()
                    .min_w(px(0.))
                    .max_h(px(190.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(6.));
                if let Some(index) = featured_index {
                    list = list.child(render_case_card(
                        tokens,
                        "lesson-run-case-featured",
                        &cases[index],
                    ));
                }
                for (index, case) in cases.iter().enumerate() {
                    if Some(index) == featured_index {
                        continue;
                    }
                    list = list.child(render_case_card(
                        tokens,
                        &format!("lesson-run-case-{index}"),
                        case,
                    ));
                }
                drawer = drawer
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .text_size(px(12.))
                            .text_color(rgb(tokens.ink_muted))
                            .child(text_label(
                                "lesson-run-cases-label",
                                format!("Cases · {passed_count}/{total_count} passed"),
                            )),
                    )
                    .child(list);
            } else {
                if !stdout.is_empty() {
                    drawer = drawer.child(render_run_output(
                        tokens,
                        "lesson-run-stdout",
                        "stdout",
                        stdout,
                    ));
                }
                if !stderr.is_empty() {
                    drawer = drawer.child(render_run_output(
                        tokens,
                        "lesson-run-stderr",
                        "stderr",
                        stderr,
                    ));
                }
            }
        }
        RunState::Failed(message) => {
            drawer = drawer.child(
                div()
                    .id("lesson-run-status")
                    .role(Role::Alert)
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(12.))
                            .text_color(rgb(tokens.danger))
                            .child(text_label("lesson-run-failed-title", "Run failed")),
                    )
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .text_size(px(12.))
                            .text_color(rgb(tokens.ink_secondary))
                            .child(text_label("lesson-run-failed-text", message.clone())),
                    ),
            );
        }
    }
    drawer
}

impl RustyLeetApp {
    pub(crate) fn load_active_lesson(&mut self, cx: &mut Context<Self>) {
        let Some(slug) = self.active_chapter.clone() else {
            return;
        };
        self.playback_token = self.playback_token.wrapping_add(1);
        self.run_token = self.run_token.wrapping_add(1);
        self.lesson_run_open = false;
        self.split_dragging = false;
        self.lesson_scroll_scheduled = false;
        self.lesson_error = None;
        match load_lesson_session(&self.paths, &slug) {
            Ok(mut session) => {
                let mut saved_pct = 0.0_f32;
                let mut completed = false;
                let mut toc = resolve_toc_section(&session.loaded.doc, self.track, None);
                match self.storage.progress(&slug) {
                    Ok(Some(row)) => {
                        saved_pct = row.scroll_pct.clamp(0.0, 100.0);
                        session.progress_pct = saved_pct;
                        completed = row.completed_at.is_some();
                        toc = resolve_toc_section(
                            &session.loaded.doc,
                            self.track,
                            row.last_section_id.as_deref(),
                        );
                    }
                    Ok(None) => {}
                    Err(err) => self
                        .errors
                        .push(format!("failed to read progress for {slug}: {err:#}")),
                }
                session.toc_section = toc.clone();
                self.lesson_saved_pct = saved_pct;
                self.lesson_saved_section = toc.clone();
                self.lesson_completed_recorded = completed;
                if let Some(index) = session
                    .loaded
                    .doc
                    .visible_sections(self.track)
                    .iter()
                    .position(|section| Some(section.id.as_str()) == toc.as_deref())
                {
                    self.lesson_scroll.scroll_to_item(index);
                }
                self.lesson_session = Some(session);
                self.lesson_focus_pending = true;
            }
            Err(err) => {
                self.lesson_session = None;
                self.lesson_error = Some(format!("{err:#}"));
            }
        }
        cx.notify();
    }

    fn lesson_workspace_width(&self, window_width: f32) -> f32 {
        let layout = SidebarLayout::for_width(
            window_width,
            self.sidebar_collapsed,
            self.overlay_sidebar_open,
        );
        match layout {
            SidebarLayout::Docked => (window_width - SIDEBAR_DOCKED_WIDTH).max(1.0),
            SidebarLayout::Hidden | SidebarLayout::Overlay => window_width.max(1.0),
        }
    }

    fn finish_split_drag(&mut self) {
        if self.split_dragging {
            self.split_dragging = false;
            let value = format_split_ratio(self.split_ratio);
            self.persist_pref("split_ratio", &value);
        }
    }

    fn apply_split_key_action(&mut self, key: SplitKey, shift: bool, cx: &mut Context<Self>) {
        self.split_ratio = apply_split_key(key, shift, self.split_ratio);
        let value = format_split_ratio(self.split_ratio);
        self.persist_pref("split_ratio", &value);
        cx.notify();
    }

    fn step_lesson(&mut self, delta: i32, cx: &mut Context<Self>) {
        if let Some(session) = &mut self.lesson_session {
            apply_trace_step(session, delta);
            if !session.playing {
                self.playback_token = self.playback_token.wrapping_add(1);
            }
        }
        cx.notify();
    }

    fn toggle_lesson_play(&mut self, cx: &mut Context<Self>) {
        let Some(session) = self.lesson_session.as_mut() else {
            return;
        };
        let count = session.loaded.trace.step_count();
        if count == 0 {
            session.playing = false;
            cx.notify();
            return;
        }
        if session.playing {
            session.playing = false;
            self.playback_token = self.playback_token.wrapping_add(1);
            cx.notify();
            return;
        }
        if session.step >= count - 1 {
            session.step = 0;
        }
        session.playing = true;
        self.playback_token = self.playback_token.wrapping_add(1);
        let token = self.playback_token;
        cx.spawn(async move |this, cx| {
            loop {
                let state = this.update(cx, |app, _cx| {
                    let Some(session) = &app.lesson_session else {
                        return (false, 1.0_f32);
                    };
                    (
                        app.playback_token == token && session.playing,
                        SPEEDS[session.speed_idx % SPEEDS.len()],
                    )
                });
                let Ok((active, speed)) = state else {
                    break;
                };
                if !active {
                    break;
                }
                let delay = Duration::from_millis(playback_interval_ms(speed));
                cx.background_executor().timer(delay).await;
                let continue_playing = this
                    .update(cx, |app, cx| {
                        if app.playback_token != token {
                            return false;
                        }
                        let Some(session) = app.lesson_session.as_mut() else {
                            return false;
                        };
                        if !session.playing {
                            return false;
                        }
                        apply_trace_step(session, 1);
                        cx.notify();
                        session.playing
                    })
                    .unwrap_or(false);
                if !continue_playing {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    fn run_lesson_locally(&mut self, cx: &mut Context<Self>) {
        self.lesson_run_open = true;
        let Some(session) = self.lesson_session.as_mut() else {
            cx.notify();
            return;
        };
        if matches!(session.run_state, RunState::Running) {
            cx.notify();
            return;
        }
        let language = session.language;
        let slug = session.loaded.chapter_slug.clone();
        let cases = session.loaded.cases.clone();
        let inputs: Vec<String> = if cases.is_empty() {
            vec![String::new()]
        } else {
            cases.iter().map(|case| case.stdin.clone()).collect()
        };
        session.run_state = RunState::Running;
        let request = run_request_for(
            &self.paths,
            &slug,
            language,
            inputs.first().map(String::as_str),
        );
        self.run_token = self.run_token.wrapping_add(1);
        let token = self.run_token;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let toolchain = probe_toolchains();
                    let limits = ExecLimits::default();
                    smol::block_on(run_snippet_cases(&request, &inputs, &toolchain, &limits))
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                if app.run_token != token {
                    return;
                }
                if let Some(session) = app.lesson_session.as_mut() {
                    advance_run_state_cases(session, language, &cases, result);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn select_lesson_section(
        &mut self,
        slug: &str,
        section_id: &str,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(session) = self.lesson_session.as_mut() else {
            return;
        };
        session.toc_section = Some(section_id.to_string());
        let pct = session.progress_pct;
        if let Err(err) = self.storage.save_progress(slug, pct, Some(section_id)) {
            self.errors
                .push(format!("failed to save progress for {slug}: {err:#}"));
        }
        self.lesson_saved_pct = pct;
        self.lesson_saved_section = Some(section_id.to_string());
        self.lesson_scroll.scroll_to_item(index);
        cx.on_next_frame(window, |this, _window, cx| {
            this.update_lesson_scroll_progress(cx);
        });
        cx.notify();
    }

    fn update_lesson_scroll_progress(&mut self, cx: &mut Context<Self>) {
        let offset_y = f32::from(self.lesson_scroll.offset().y);
        let max_y = f32::from(self.lesson_scroll.max_offset().y);
        let pct = lesson_progress_pct(offset_y, max_y);
        let (slug, section) = {
            let Some(session) = self.lesson_session.as_mut() else {
                return;
            };
            session.progress_pct = pct;
            (
                session.loaded.chapter_slug.clone(),
                session.toc_section.clone(),
            )
        };
        let save_needed =
            (pct - self.lesson_saved_pct).abs() >= 1.0 || section != self.lesson_saved_section;
        if save_needed {
            self.lesson_saved_pct = pct;
            self.lesson_saved_section = section.clone();
            if let Err(err) = self
                .storage
                .save_progress(slug.as_str(), pct, section.as_deref())
            {
                self.errors.push(format!(
                    "failed to save progress for {}: {err:#}",
                    slug.as_str()
                ));
            }
        }
        if pct >= 95.0 && !self.lesson_completed_recorded {
            let now = unix_now();
            match self.storage.complete_chapter(slug.as_str(), now) {
                Ok(()) => match self.storage.record_activity(CivilDate::today_utc()) {
                    Ok(_) => self.lesson_completed_recorded = true,
                    Err(err) => self
                        .errors
                        .push(format!("failed to record activity: {err:#}")),
                },
                Err(err) => self
                    .errors
                    .push(format!("failed to complete {}: {err:#}", slug.as_str())),
            }
        }
        cx.notify();
    }

    pub(crate) fn render_lesson(
        &mut self,
        tokens: &ThemeTokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let track = self.track;
        if let Some(session) = self.lesson_session.as_mut() {
            let resolved = crate::views::lesson::resolve_toc_section(
                &session.loaded.doc,
                track,
                session.toc_section.as_deref(),
            );
            session.toc_section = resolved;
        }
        let Some(session) = self.lesson_session.as_ref() else {
            return div().size_full().into_any_element();
        };
        let chapter_slug = session.loaded.chapter_slug.clone();
        let doc = &session.loaded.doc;
        let frontmatter = &doc.frontmatter;
        let trace = &session.loaded.trace;
        let step_count = trace.step_count();
        let step = session.step.min(step_count.saturating_sub(1));
        let meta = trace.step_meta(step);
        let language = session.language;
        let visible_sections = doc.visible_sections(track);
        let active_toc = session.toc_section.clone();
        let split_ratio = self.split_ratio.as_f32();
        let ring_color = rgb(tokens.accent_text);
        let progress_pct = session.progress_pct.clamp(0.0, 100.0);
        let show_adv = crate::state::show_advanced_badge(
            track,
            frontmatter.advanced,
            doc.sections.iter().any(|section| section.advanced),
        );

        let title = frontmatter.title.clone();
        let summary = frontmatter.summary.clone();
        let est_label = format!("{} min read", frontmatter.est_minutes);
        let header = div()
            .flex()
            .flex_shrink_0()
            .flex_col()
            .gap(px(6.))
            .px(px(PROSE_MARGIN_X))
            .pt(px(16.))
            .pb(px(10.))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .font_family(FONT_DISPLAY)
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(26.))
                            .text_color(rgb(tokens.ink))
                            .child(text_label("lesson-title", title)),
                    )
                    .when(show_adv, |el| {
                        el.child(
                            div()
                                .font_family(FONT_MONO)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(12.))
                                .px(px(6.))
                                .py(px(2.))
                                .rounded(px(4.))
                                .border_1()
                                .border_color(rgb(tokens.warn))
                                .bg(rgb(tokens.surface))
                                .text_color(rgb(tokens.warn))
                                .child(text_label("lesson-adv-badge", "ADV")),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .text_size(px(12.))
                            .px(px(6.))
                            .py(px(2.))
                            .rounded(px(4.))
                            .border_1()
                            .border_color(rgb(tokens.control_border))
                            .text_color(rgb(tokens.ink_secondary))
                            .child(text_label("lesson-est", est_label)),
                    )
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .text_size(px(12.))
                            .px(px(6.))
                            .py(px(2.))
                            .rounded(px(4.))
                            .border_1()
                            .border_color(rgb(tokens.control_border))
                            .text_color(rgb(tokens.ink_secondary))
                            .child(text_label(
                                "lesson-progress-chip",
                                format!("{:.0}% read", progress_pct.round()),
                            )),
                    ),
            )
            .child(
                div()
                    .text_size(px(15.))
                    .text_color(rgb(tokens.ink_secondary))
                    .child(text_label("lesson-summary", summary)),
            );

        let mut toc_row = div()
            .id("lesson-toc")
            .role(Role::TabList)
            .aria_label("Lesson sections")
            .flex()
            .flex_row()
            .gap(px(6.))
            .px(px(PROSE_MARGIN_X))
            .py(px(8.));
        for (index, section) in visible_sections.iter().enumerate() {
            let active = active_toc.as_deref() == Some(section.id.as_str());
            let id = format!("lesson-toc-{}", section.id);
            let slug = chapter_slug.clone();
            let section_id = section.id.clone();
            let full_title = section.title.clone();
            let label = toc_display_label(&full_title);
            let bg = if active {
                rgb(tokens.accent)
            } else {
                rgb(tokens.surface)
            };
            let fg = if active {
                rgb(0xFFFFFF)
            } else {
                rgb(tokens.ink_secondary)
            };
            let hover = if active {
                rgb(tokens.accent)
            } else {
                rgb(tokens.surface_2)
            };
            let border = if active {
                rgb(tokens.accent)
            } else {
                rgb(tokens.control_border)
            };
            let weight = if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            };
            toc_row = toc_row.child(
                div()
                    .id(id.clone())
                    .role(Role::Tab)
                    .aria_label(format!("Jump to {full_title}"))
                    .aria_selected(active)
                    .h_flex()
                    .justify_center()
                    .h(px(28.))
                    .px(px(10.))
                    .whitespace_nowrap()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .bg(bg)
                    .text_size(px(12.))
                    .font_weight(weight)
                    .text_color(fg)
                    .key_context(CONTEXT_BUTTON)
                    .tab_index(0)
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover))
                    .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.select_lesson_section(&slug, &section_id, index, window, cx);
                    }))
                    .child(text_label(format!("{id}-label"), label)),
            );
        }
        let toc_wrap = div()
            .id("lesson-toc-scroll")
            .w_full()
            .flex_shrink_0()
            .overflow_x_scroll()
            .border_b_1()
            .border_color(rgb(tokens.line))
            .child(toc_row);

        let mut prose_scroll = div()
            .id("lesson-prose-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .track_scroll(&self.lesson_scroll)
            .w_full()
            .px(px(PROSE_MARGIN_X))
            .py(px(18.))
            .gap(px(22.))
            .on_scroll(cx.listener(|this, _event: &ScrollEvent, window, cx| {
                if !this.lesson_scroll_scheduled {
                    this.lesson_scroll_scheduled = true;
                    cx.on_next_frame(window, |this, _window, cx| {
                        this.lesson_scroll_scheduled = false;
                        this.update_lesson_scroll_progress(cx);
                    });
                }
            }));
        if visible_sections.is_empty() {
            prose_scroll = prose_scroll.child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(tokens.ink_muted))
                    .child(text_label(
                        "lesson-prose-empty",
                        "No sections are visible for the active track.",
                    )),
            );
        }
        for section in &visible_sections {
            let mut section_el = div()
                .id(format!("lesson-section-{}", section.id))
                .w_full()
                .flex()
                .flex_col()
                .gap(px(10.));
            if section.title != frontmatter.title {
                section_el = section_el.child(
                    div()
                        .id(format!("lesson-section-head-{}", section.id))
                        .role(Role::Heading)
                        .aria_level(2)
                        .h_flex()
                        .flex_wrap()
                        .gap(px(8.))
                        .child(
                            div()
                                .font_family(FONT_DISPLAY)
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(22.))
                                .text_color(rgb(tokens.ink))
                                .child(text_label(
                                    format!("lesson-section-title-{}", section.id),
                                    section.title.clone(),
                                )),
                        )
                        .when(section.advanced, |el| {
                            el.child(
                                div()
                                    .font_family(FONT_MONO)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_size(px(12.))
                                    .px(px(6.))
                                    .py(px(2.))
                                    .rounded(px(4.))
                                    .border_1()
                                    .border_color(rgb(tokens.warn))
                                    .bg(rgb(tokens.surface))
                                    .text_color(rgb(tokens.warn))
                                    .child(text_label(
                                        format!("lesson-section-adv-{}", section.id),
                                        "ADV",
                                    )),
                            )
                        }),
                );
            }
            let mut block_index = 0usize;
            for block in &section.blocks {
                match block {
                    Block::Markdown(text) => {
                        for prose in build_markdown_blocks(text.as_str()) {
                            section_el = section_el.child(render_prose_block(
                                tokens,
                                &prose,
                                format!("prose-{}-{block_index}", section.id),
                                language,
                                cx,
                            ));
                            block_index += 1;
                        }
                    }
                    Block::Visualizer(vis) => {
                        let viz_title = vis
                            .title
                            .clone()
                            .unwrap_or_else(|| "Visualizer".to_string());
                        let id = format!("viz-card-{}-{block_index}", section.id);
                        section_el = section_el.child(
                            div()
                                .id(id.clone())
                                .role(Role::Note)
                                .w_full()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .rounded(px(8.))
                                .border_1()
                                .border_color(rgb(tokens.accent))
                                .bg(rgb(tokens.surface))
                                .p(px(12.))
                                .child(
                                    div()
                                        .h_flex()
                                        .flex_wrap()
                                        .gap(px(8.))
                                        .child(
                                            svg()
                                                .path("icons/svg/lesson.svg")
                                                .size(px(16.))
                                                .text_color(rgb(tokens.accent_text)),
                                        )
                                        .child(
                                            div()
                                                .font_family(FONT_SANS)
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_size(px(15.))
                                                .text_color(rgb(tokens.ink))
                                                .child(text_label(
                                                    format!("{id}-title"),
                                                    viz_title,
                                                )),
                                        )
                                        .child(
                                            div()
                                                .font_family(FONT_MONO)
                                                .text_size(px(12.))
                                                .px(px(6.))
                                                .py(px(2.))
                                                .rounded(px(4.))
                                                .border_1()
                                                .border_color(rgb(tokens.control_border))
                                                .text_color(rgb(tokens.ink_secondary))
                                                .child(text_label(
                                                    format!("{id}-kind"),
                                                    vis.kind.as_str(),
                                                )),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(14.))
                                        .text_color(rgb(tokens.ink_muted))
                                        .child(text_label(format!("{id}-hint"), "Step in lab")),
                                ),
                        );
                        block_index += 1;
                    }
                    Block::Callout(callout) => {
                        let id = format!("callout-{}-{block_index}", section.id);
                        let mut card = div()
                            .id(id.clone())
                            .role(Role::Note)
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .rounded(px(8.))
                            .border_1()
                            .border_color(rgb(tokens.control_border))
                            .bg(rgb(tokens.surface))
                            .p(px(12.))
                            .child(
                                div()
                                    .h_flex()
                                    .gap(px(8.))
                                    .child(
                                        svg()
                                            .path("icons/svg/warning-pitfall.svg")
                                            .size(px(16.))
                                            .text_color(rgb(tokens.warn)),
                                    )
                                    .child(
                                        div()
                                            .font_family(FONT_SANS)
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_size(px(15.))
                                            .text_color(rgb(tokens.ink))
                                            .child(text_label(
                                                format!("{id}-title"),
                                                callout.title.clone(),
                                            )),
                                    ),
                            );
                        card =
                            render_prose_markdown(tokens, &callout.body, &id, card, language, cx);
                        section_el = section_el.child(card);
                        block_index += 1;
                    }
                    Block::Proof(proof) => {
                        let id = format!("proof-{}-{block_index}", section.id);
                        let mut card = div()
                            .id(id.clone())
                            .role(Role::Note)
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .rounded(px(8.))
                            .border_l_3()
                            .border_color(rgb(tokens.accent))
                            .bg(rgb(tokens.surface))
                            .p(px(12.))
                            .child(
                                div()
                                    .font_family(FONT_SANS)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_size(px(15.))
                                    .text_color(rgb(tokens.ink))
                                    .child(text_label(format!("{id}-title"), proof.title.clone())),
                            );
                        card = render_prose_markdown(tokens, &proof.body, &id, card, language, cx);
                        section_el = section_el.child(card);
                        block_index += 1;
                    }
                }
            }
            prose_scroll = prose_scroll.child(section_el);
        }

        let left_pane = div()
            .id("lesson-prose-pane")
            .w(relative(split_ratio))
            .h_full()
            .min_w(px(0.))
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(rgb(tokens.bg))
            .child(header)
            .child(toc_wrap)
            .child(prose_scroll);

        let sep_hover = rgb(tokens.accent_text);
        let separator = div()
            .id("lesson-split-handle")
            .role(Role::Splitter)
            .aria_label("Resize lesson panes")
            .aria_orientation(Orientation::Vertical)
            .aria_min_numeric_value(36.0)
            .aria_max_numeric_value(62.0)
            .aria_numeric_value(f64::from(split_ratio * 100.0))
            .key_context(CONTEXT_SPLIT_HANDLE)
            .track_focus(&self.split_focus_handle)
            .tab_index(0)
            .w(px(SPLIT_HANDLE_WIDTH))
            .h_full()
            .flex_shrink_0()
            .flex()
            .justify_center()
            .cursor_col_resize()
            .bg(rgb(tokens.line))
            .hover(move |style| style.bg(sep_hover))
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    this.split_dragging = true;
                    this.split_drag_start_x = f32::from(event.position.x);
                    this.split_drag_start_ratio = this.split_ratio;
                    this.split_drag_width =
                        this.lesson_workspace_width(f32::from(window.viewport_size().width));
                    window.focus(&this.split_focus_handle, cx);
                    cx.notify();
                }),
            )
            .on_action(cx.listener(|this, _: &SplitLeft, _window, cx| {
                this.apply_split_key_action(SplitKey::Left, false, cx)
            }))
            .on_action(cx.listener(|this, _: &SplitRight, _window, cx| {
                this.apply_split_key_action(SplitKey::Right, false, cx)
            }))
            .on_action(cx.listener(|this, _: &SplitLeftLarge, _window, cx| {
                this.apply_split_key_action(SplitKey::Left, true, cx)
            }))
            .on_action(cx.listener(|this, _: &SplitRightLarge, _window, cx| {
                this.apply_split_key_action(SplitKey::Right, true, cx)
            }))
            .on_action(cx.listener(|this, _: &SplitHome, _window, cx| {
                this.apply_split_key_action(SplitKey::Home, false, cx)
            }))
            .on_action(cx.listener(|this, _: &SplitEnd, _window, cx| {
                this.apply_split_key_action(SplitKey::End, false, cx)
            }))
            .child(
                div()
                    .w(px(2.))
                    .h(px(36.))
                    .rounded(px(1.))
                    .bg(rgb(tokens.control_border)),
            );

        let mut lang_tabs = div()
            .id("lesson-lang-tabs")
            .role(Role::TabList)
            .aria_label("Source language")
            .h_flex()
            .gap(px(4.));
        for lang in Language::ALL {
            let selected = language == lang;
            let bg = if selected {
                rgb(tokens.accent)
            } else {
                rgb(tokens.surface)
            };
            let fg = if selected {
                rgb(0xFFFFFF)
            } else {
                rgb(tokens.ink_secondary)
            };
            let hover = if selected {
                rgb(tokens.accent)
            } else {
                rgb(tokens.surface_2)
            };
            let border = if selected {
                rgb(tokens.accent)
            } else {
                rgb(tokens.control_border)
            };
            let weight = if selected {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            };
            let id = format!("lesson-lang-{}", lang.source_filename());
            lang_tabs = lang_tabs.child(
                div()
                    .id(id.clone())
                    .role(Role::Tab)
                    .aria_label(lang.label())
                    .aria_selected(selected)
                    .h_flex()
                    .justify_center()
                    .h(px(30.))
                    .px(px(10.))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .bg(bg)
                    .text_size(px(12.))
                    .font_family(FONT_MONO)
                    .font_weight(weight)
                    .text_color(fg)
                    .key_context(CONTEXT_BUTTON)
                    .tab_index(0)
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover))
                    .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                        if let Some(session) = &mut this.lesson_session {
                            session.language = lang;
                        }
                        cx.notify();
                    }))
                    .child(text_label(format!("{id}-label"), lang.label())),
            );
        }
        let step_label = if step_count == 0 {
            "Step 0 / 0".to_string()
        } else {
            format!("Step {} / {}", step + 1, step_count)
        };
        let lab_header = div()
            .flex_shrink_0()
            .h_flex()
            .justify_between()
            .gap(px(8.))
            .px(px(14.))
            .py(px(10.))
            .border_b_1()
            .border_color(rgb(tokens.line))
            .child(lang_tabs)
            .child(
                div()
                    .id("lesson-step-badge")
                    .font_family(FONT_MONO)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(12.))
                    .px(px(8.))
                    .py(px(3.))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(rgb(tokens.control_border))
                    .text_color(rgb(tokens.ink_secondary))
                    .child(text_label("lesson-step-badge-text", step_label)),
            );

        let narration = meta.map(|meta| meta.narration.clone()).unwrap_or_else(|| {
            if step_count == 0 {
                "No trace steps for this chapter.".to_string()
            } else {
                String::new()
            }
        });

        let stage = div()
            .id("lesson-viz-stage")
            .flex_shrink_0()
            .max_h(px(340.))
            .overflow_y_scroll()
            .px(px(14.))
            .pt(px(12.))
            .child(viz::render_trace(trace, step, tokens));

        let mut legend = div()
            .id("lesson-legend")
            .role(Role::Group)
            .aria_label("Visualizer legend: compare, set, ok, active")
            .h_flex()
            .flex_wrap()
            .gap(px(10.))
            .px(px(14.))
            .py(px(6.));
        for (index, (label, color)) in [
            ("i·cmp", tokens.warn),
            ("j·cmp", tokens.warn),
            ("set", tokens.accent_text),
            ("ok", tokens.success),
            ("active", tokens.accent),
        ]
        .into_iter()
        .enumerate()
        {
            legend = legend.child(
                div()
                    .h_flex()
                    .gap(px(4.))
                    .child(
                        div()
                            .size(px(9.))
                            .flex_shrink_0()
                            .rounded(px(2.))
                            .bg(rgb(color))
                            .border_1()
                            .border_color(rgb(tokens.control_border)),
                    )
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .text_size(px(12.))
                            .text_color(rgb(tokens.ink_secondary))
                            .child(text_label(format!("lesson-legend-{index}"), label)),
                    ),
            );
        }

        let narration_row = div()
            .id("lesson-narration")
            .role(Role::Status)
            .aria_label(narration.clone())
            .px(px(14.))
            .pb(px(4.))
            .child(
                div()
                    .font_family(FONT_SANS)
                    .text_size(px(13.))
                    .text_color(rgb(tokens.ink))
                    .child(text_label("lesson-narration-text", narration)),
            );

        let vars_row = div().id("lesson-vars").px(px(14.)).pb(px(8.)).child(
            meta.map(|meta| viz::var_chips(&meta.variables))
                .unwrap_or_else(div),
        );

        let source = session
            .loaded
            .sources
            .get(&language)
            .map(String::as_str)
            .unwrap_or("");
        let lines: Vec<&str> = source.lines().collect();
        let code_width = code_pane_content_width(&lines);
        let active_line = meta
            .map(|meta| line_for_language(&meta.line_map, language))
            .filter(|line| *line >= 1 && *line <= lines.len());
        let mut code_rows = div().flex().flex_col().min_w(px(code_width));
        for (index, line) in lines.iter().enumerate() {
            let line_no = index + 1;
            let active = active_line == Some(line_no);
            let mut row = div()
                .id(format!("lesson-code-line-{line_no}"))
                .w_full()
                .h_flex()
                .items_start()
                .gap(px(10.))
                .px(px(12.))
                .py(px(2.))
                .font_family(FONT_MONO)
                .text_size(px(12.));
            if active {
                row = row
                    .bg(rgb(flatten_alpha(tokens.accent, tokens.surface_code, 0.18)))
                    .border_l_2()
                    .border_color(rgb(tokens.accent));
            }
            row = row
                .child(
                    div()
                        .w(px(30.))
                        .flex_shrink_0()
                        .text_right()
                        .font_weight(if active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if active {
                            rgb(tokens.accent_text)
                        } else {
                            rgb(tokens.ink_muted)
                        })
                        .child(text_label(
                            format!("lesson-lineno-{line_no}"),
                            format!("{line_no}"),
                        )),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .text_color(rgb(tokens.ink))
                        .child(text_label(
                            format!("lesson-code-text-{line_no}"),
                            line.to_string(),
                        )),
                );
            code_rows = code_rows.child(row);
        }
        if lines.is_empty() {
            code_rows = code_rows.child(
                div()
                    .px(px(12.))
                    .py(px(8.))
                    .font_family(FONT_MONO)
                    .text_size(px(12.))
                    .text_color(rgb(tokens.ink_muted))
                    .child(text_label("lesson-code-empty", "Source unavailable")),
            );
        }
        let code_pane = div()
            .id("lesson-code-pane")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .overflow_x_scroll()
            .overflow_y_scroll()
            .bg(rgb(tokens.surface_code))
            .border_t_1()
            .border_color(rgb(tokens.line))
            .font_features(font_features())
            .child(code_rows);

        let control_bg = rgb(tokens.surface);
        let control_hover = rgb(tokens.surface_2);
        let reset_button = div()
            .id("lesson-reset")
            .role(Role::Button)
            .aria_label("Reset trace to first step")
            .h_flex()
            .justify_center()
            .h(px(28.))
            .px(px(10.))
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(tokens.control_border))
            .bg(control_bg)
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(tokens.ink_secondary))
            .key_context(CONTEXT_BUTTON)
            .tab_index(0)
            .cursor_pointer()
            .hover(move |style| style.bg(control_hover))
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                if let Some(session) = &mut this.lesson_session {
                    session.step = 0;
                    session.playing = false;
                }
                this.playback_token = this.playback_token.wrapping_add(1);
                cx.notify();
            }))
            .child(text_label("lesson-reset-label", "Reset"));

        let prev_button = div()
            .id("lesson-prev")
            .role(Role::Button)
            .aria_label("Previous trace step")
            .h_flex()
            .justify_center()
            .h(px(28.))
            .px(px(10.))
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(tokens.control_border))
            .bg(control_bg)
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(tokens.ink_secondary))
            .key_context(CONTEXT_BUTTON)
            .tab_index(0)
            .cursor_pointer()
            .hover(move |style| style.bg(control_hover))
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                this.step_lesson(-1, cx);
            }))
            .child(text_label("lesson-prev-label", "Prev"));

        let play_label = if session.playing { "Pause" } else { "Play" };
        let play_button = div()
            .id("lesson-play")
            .role(Role::Button)
            .aria_label(if session.playing {
                "Pause trace playback"
            } else {
                "Play trace"
            })
            .h_flex()
            .justify_center()
            .h(px(28.))
            .min_w(px(78.))
            .px(px(12.))
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(tokens.accent))
            .bg(rgb(tokens.accent))
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(0xFFFFFF))
            .key_context(CONTEXT_BUTTON)
            .tab_index(0)
            .cursor_pointer()
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                this.toggle_lesson_play(cx);
            }))
            .child(text_label("lesson-play-label", play_label));

        let next_button = div()
            .id("lesson-next")
            .role(Role::Button)
            .aria_label("Next trace step")
            .h_flex()
            .justify_center()
            .h(px(28.))
            .px(px(10.))
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(tokens.control_border))
            .bg(control_bg)
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(tokens.ink_secondary))
            .key_context(CONTEXT_BUTTON)
            .tab_index(0)
            .cursor_pointer()
            .hover(move |style| style.bg(control_hover))
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                this.step_lesson(1, cx);
            }))
            .child(text_label("lesson-next-label", "Next"));

        let last_step = step_count.saturating_sub(1);
        let scrub_fraction = if step_count <= 1 {
            1.0_f32
        } else {
            (step as f32 / last_step as f32).clamp(0.0, 1.0)
        };
        let scrub_bounds = self.scrub_bounds.clone();
        let scrubber = div()
            .id("lesson-scrubber")
            .role(Role::Slider)
            .aria_label("Trace step")
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(last_step as f64)
            .aria_numeric_value(step as f64)
            .aria_value(format!("Step {} of {}", step + 1, step_count))
            .relative()
            .flex_1()
            .min_w(px(36.))
            .h(px(18.))
            .flex()
            .items_center()
            .tab_index(0)
            .cursor_pointer()
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _window, cx| {
                    let Some(bounds) = this.scrub_bounds.get() else {
                        return;
                    };
                    let width = f32::from(bounds.size.width);
                    if width <= 0.0 {
                        return;
                    }
                    let fraction = ((f32::from(event.position.x) - f32::from(bounds.origin.x))
                        / width)
                        .clamp(0.0, 1.0);
                    let Some(session) = &mut this.lesson_session else {
                        return;
                    };
                    let count = session.loaded.trace.step_count();
                    if count == 0 {
                        return;
                    }
                    session.step =
                        ((fraction * (count - 1) as f32).round() as usize).min(count - 1);
                    if session.step == count - 1 {
                        session.playing = false;
                    }
                    cx.notify();
                }),
            )
            .child(
                div()
                    .w_full()
                    .h(px(4.))
                    .rounded(px(2.))
                    .bg(rgb(tokens.surface_2))
                    .child(
                        div()
                            .h_full()
                            .rounded(px(2.))
                            .w(relative(scrub_fraction))
                            .bg(rgb(tokens.accent)),
                    ),
            )
            .child(
                canvas(
                    move |bounds, _window, _cx| {
                        scrub_bounds.set(Some(bounds));
                    },
                    |_bounds, (), _window, _cx| {},
                )
                .absolute()
                .top(px(0.))
                .left(px(0.))
                .w_full()
                .h_full(),
            );

        let speed_idx = session.speed_idx % SPEEDS.len();
        let speed_value = SPEEDS[speed_idx];
        let speed_button = div()
            .id("lesson-speed")
            .role(Role::Button)
            .aria_label(format!("Playback speed {speed_value}x"))
            .h_flex()
            .justify_center()
            .h(px(28.))
            .px(px(8.))
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(tokens.control_border))
            .bg(control_bg)
            .font_family(FONT_MONO)
            .text_size(px(12.))
            .text_color(rgb(tokens.ink_secondary))
            .key_context(CONTEXT_BUTTON)
            .tab_index(0)
            .cursor_pointer()
            .hover(move |style| style.bg(control_hover))
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                if let Some(session) = &mut this.lesson_session {
                    session.speed_idx = cycle_speed_index(session.speed_idx);
                }
                cx.notify();
            }))
            .child(text_label("lesson-speed-label", format_speed(speed_value)));

        let run_label = if matches!(session.run_state, RunState::Running) {
            "Running..."
        } else {
            "Run locally"
        };
        let run_button = div()
            .id("lesson-run")
            .role(Role::Button)
            .aria_label(format!("Run {} snippet locally", language.label()))
            .h_flex()
            .justify_center()
            .h(px(28.))
            .px(px(10.))
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(tokens.accent))
            .bg(rgb(tokens.accent))
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(0xFFFFFF))
            .key_context(CONTEXT_BUTTON)
            .tab_index(0)
            .cursor_pointer()
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                this.run_lesson_locally(cx);
            }))
            .child(text_label("lesson-run-label", run_label));

        let transport = div()
            .flex()
            .flex_shrink_0()
            .px(px(10.))
            .py(px(8.))
            .border_t_1()
            .border_color(rgb(tokens.line))
            .bg(rgb(tokens.surface))
            .child(
                div()
                    .h_flex()
                    .items_center()
                    .gap(px(6.))
                    .child(reset_button)
                    .child(prev_button)
                    .child(play_button)
                    .child(next_button)
                    .child(scrubber)
                    .child(speed_button)
                    .child(run_button),
            );

        let drawer = if self.lesson_run_open {
            Some(render_run_drawer(tokens, &session.run_state, language, cx))
        } else {
            None
        };

        let mut right_pane = div()
            .id("lesson-lab")
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .overflow_hidden()
            .bg(rgb(tokens.surface))
            .child(lab_header)
            .child(stage)
            .child(legend)
            .child(narration_row)
            .child(vars_row)
            .child(code_pane)
            .child(transport);
        if let Some(drawer) = drawer {
            right_pane = right_pane.child(drawer);
        }

        div()
            .id("lesson-view")
            .relative()
            .flex()
            .flex_row()
            .size_full()
            .overflow_hidden()
            .key_context(CONTEXT_LESSON)
            .track_focus(&self.lesson_focus_handle)
            .on_action(cx.listener(|this, _: &StepBackward, _window, cx| this.step_lesson(-1, cx)))
            .on_action(cx.listener(|this, _: &StepForward, _window, cx| this.step_lesson(1, cx)))
            .on_action(cx.listener(|this, _: &TogglePlay, _window, cx| this.toggle_lesson_play(cx)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _event: &MouseDownEvent, window, cx| {
                    if this.split_dragging {
                        return;
                    }
                    window.focus(&this.lesson_focus_handle, cx);
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _window, cx| {
                if !this.split_dragging {
                    return;
                }
                let dx = f32::from(event.position.x) - this.split_drag_start_x;
                let width = this.split_drag_width.max(1.0);
                this.split_ratio =
                    SplitRatio::new(this.split_drag_start_ratio.as_f32() + dx / width);
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _event: &MouseUpEvent, _window, cx| {
                    this.finish_split_drag();
                    cx.notify();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _event: &MouseUpEvent, _window, cx| {
                    this.finish_split_drag();
                    cx.notify();
                }),
            )
            .child(left_pane)
            .child(separator)
            .child(right_pane)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use dsa_content::parse_lesson;
    use dsa_core::trace::{Array1DStep, Array1DTrace, LineMap, StepMeta, Trace};

    use crate::state::{LessonSession, LoadedLesson, RunState, SPEEDS, SplitKey, SplitRatio};

    const LESSON: &str = "---\ntitle: Merge Sort\nvolume: sorting\nslug: sorting/merge-sort\nsummary: Split and merge.\nest_minutes: 30\nadvanced: false\n---\n## Why\n\nSorting matters.\n\n:::visualizer kind=array_1d title=\"Merge steps\"\n:::\n\n## Brute Force\n\nNaive.\n\n:::advanced\n## Deep Dive\n\nBonus.\n:::\n";

    fn meta(step_index: usize) -> StepMeta {
        StepMeta {
            step_index,
            narration: format!("step {step_index}"),
            variables: BTreeMap::new(),
            line_map: LineMap {
                cpp: 10,
                c: 11,
                py: 12,
                java: 13,
            },
        }
    }

    fn sample_trace(steps: usize) -> Trace {
        Trace::Array1D(Array1DTrace {
            steps: (0..steps)
                .map(|i| Array1DStep {
                    meta: meta(i),
                    array: vec![1],
                    active: vec![],
                    compare: None,
                    markers: BTreeMap::new(),
                    aux: None,
                })
                .collect(),
        })
    }

    fn sample_session(steps: usize) -> LessonSession {
        let doc = parse_lesson(LESSON).unwrap();
        LessonSession {
            loaded: LoadedLesson {
                chapter_slug: "sorting/merge-sort".to_string(),
                doc,
                trace: sample_trace(steps),
                sources: BTreeMap::new(),
                cases: Vec::new(),
            },
            language: Language::Cpp20,
            step: 0,
            playing: false,
            speed_idx: 1,
            run_state: RunState::Idle,
            toc_section: Some("why".to_string()),
            progress_pct: 0.0,
        }
    }

    #[test]
    fn line_for_language_maps_all_four() {
        let map = LineMap {
            cpp: 10,
            c: 11,
            py: 12,
            java: 13,
        };
        assert_eq!(line_for_language(&map, Language::Cpp20), 10);
        assert_eq!(line_for_language(&map, Language::C17), 11);
        assert_eq!(line_for_language(&map, Language::Python3), 12);
        assert_eq!(line_for_language(&map, Language::Java), 13);
    }

    #[test]
    fn trace_step_clamps_at_ends() {
        let mut session = sample_session(3);
        apply_trace_step(&mut session, 1);
        assert_eq!(session.step, 1);
        apply_trace_step(&mut session, 10);
        assert_eq!(session.step, 2);
        assert!(!session.playing);
        apply_trace_step(&mut session, -10);
        assert_eq!(session.step, 0);

        let mut empty = sample_session(0);
        apply_trace_step(&mut empty, 1);
        assert_eq!(empty.step, 0);

        let mut playing = sample_session(3);
        playing.playing = true;
        apply_trace_step(&mut playing, 5);
        assert_eq!(playing.step, 2);
        assert!(!playing.playing);
    }

    #[test]
    fn apply_split_key_all_bindings() {
        let base = SplitRatio::new(0.5);
        let cases = [
            (SplitKey::Left, false, 0.48),
            (SplitKey::Left, true, 0.45),
            (SplitKey::Right, false, 0.52),
            (SplitKey::Right, true, 0.55),
            (SplitKey::Home, false, 0.36),
            (SplitKey::End, false, 0.62),
        ];
        for (key, shift, expected) in cases {
            let actual = crate::state::apply_split_key(key, shift, base).as_f32();
            assert!((actual - expected).abs() < 1e-6, "{key:?} -> {actual}");
        }
    }

    #[test]
    fn sprint_hides_advanced_lesson_sections() {
        let doc = parse_lesson(LESSON).unwrap();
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
        assert_eq!(complete, vec!["Why", "Brute Force", "Deep Dive"]);
        assert_eq!(sprint, vec!["Why", "Brute Force"]);
        assert_eq!(
            resolve_toc_section(&doc, Track::Complete, Some("deep-dive")).as_deref(),
            Some("deep-dive")
        );
        assert_eq!(
            resolve_toc_section(&doc, Track::Sprint, Some("deep-dive")).as_deref(),
            Some("why")
        );
        assert_eq!(
            resolve_toc_section(&doc, Track::Sprint, None).as_deref(),
            Some("why")
        );
    }

    #[test]
    fn run_state_pass_fail_compares_expected() {
        let mut session = sample_session(1);
        let result = |stdout: &str, exit_code: i32| RunResult {
            language: Language::Cpp20,
            compiler: "g++ 14.2".to_string(),
            stdout: stdout.to_string(),
            stderr: String::new(),
            exit_code,
            duration_ms: 12,
        };

        advance_run_state(&mut session, Ok(result("1 2 3\n", 0)), Some("1 2 3\n"));
        match &session.run_state {
            RunState::Done {
                language,
                passed,
                stdout,
                compiler,
                duration_ms,
                ..
            } => {
                assert_eq!(*language, Language::Cpp20);
                assert_eq!(*passed, Some(true));
                assert_eq!(stdout, "1 2 3\n");
                assert_eq!(compiler, "g++ 14.2");
                assert_eq!(*duration_ms, 12);
            }
            other => panic!("expected Done, got {other:?}"),
        }

        advance_run_state(&mut session, Ok(result("1 2 4", 0)), Some("1 2 3"));
        assert!(matches!(
            session.run_state,
            RunState::Done {
                passed: Some(false),
                ..
            }
        ));

        advance_run_state(&mut session, Ok(result("1 2 3", 1)), Some("1 2 3"));
        assert!(matches!(
            session.run_state,
            RunState::Done {
                passed: Some(false),
                ..
            }
        ));

        advance_run_state(&mut session, Ok(result("anything", 0)), None);
        assert!(matches!(
            session.run_state,
            RunState::Done { passed: None, .. }
        ));

        let err = RunnerError::MissingTool {
            language: Language::Cpp20,
            tool: "g++",
            hint: "Install g++".to_string(),
        };
        advance_run_state(&mut session, Err(err), Some("1 2 3"));
        match &session.run_state {
            RunState::Failed(message) => assert!(message.contains("g++"), "{message}"),
            other => panic!("expected Failed, got {other:?}"),
        }
    }

    #[test]
    fn markdown_blocks_parse_paragraph_list_code_and_image() {
        let input = "## Subheading\n\nUse `left` and **right** pointers.\n\n- one\n- two\n\n```rust\nlet x = 1;\n## not a heading\n```\n\n![Merge diagram](figures/merge.svg)\n";
        let blocks = build_markdown_blocks(input);
        assert_eq!(
            blocks,
            vec![
                ProseBlock::Heading {
                    level: 2,
                    text: "Subheading".to_string(),
                },
                ProseBlock::Paragraph("Use `left` and **right** pointers.".to_string()),
                ProseBlock::Bullet(vec!["one".to_string(), "two".to_string()]),
                ProseBlock::Code {
                    lang: Some("rust".to_string()),
                    code: "let x = 1;\n## not a heading".to_string(),
                },
                ProseBlock::Image {
                    alt: "Merge diagram".to_string(),
                    src: "figures/merge.svg".to_string(),
                },
            ]
        );
        assert!(build_markdown_blocks("   \n\n").is_empty());
    }

    #[test]
    fn markdown_blocks_merge_wrapped_bullets_and_numbered_items() {
        let input = "- First bullet wraps\n  onto a second line.\n- Second bullet\n\n1. First step\n   continues here\n2. Second step\n   also continues.\n\nPlain paragraph\nnot indented is separate.\n\n- Bullet flushed by\n## Heading\n\n```text\ncode\n```\n";
        let blocks = build_markdown_blocks(input);
        assert_eq!(
            blocks,
            vec![
                ProseBlock::Bullet(vec![
                    "First bullet wraps onto a second line.".to_string(),
                    "Second bullet".to_string(),
                ]),
                ProseBlock::Ordered(vec![
                    ("1.".to_string(), "First step continues here".to_string()),
                    ("2.".to_string(), "Second step also continues.".to_string()),
                ]),
                ProseBlock::Paragraph("Plain paragraph not indented is separate.".to_string()),
                ProseBlock::Bullet(vec!["Bullet flushed by".to_string()]),
                ProseBlock::Heading {
                    level: 2,
                    text: "Heading".to_string(),
                },
                ProseBlock::Code {
                    lang: Some("text".to_string()),
                    code: "code".to_string(),
                },
            ]
        );
    }

    #[test]
    fn markdown_groups_consecutive_language_blocks_with_labels() {
        let input = "Intro:\n\nC++20:\n\n```cpp\nint a = 1;\n```\n\n**C17:**\n\n```c\nint b = 2;\n```\n\n### Python 3.12+\n\n```python\na = 3\n```\n\nJava:\n\n```java\nint d = 4;\n```\n\n```text\npseudocode\n```\n";
        let blocks = build_markdown_blocks(input);
        assert_eq!(blocks[0], ProseBlock::Paragraph("Intro:".to_string()));
        assert_eq!(
            blocks[1],
            ProseBlock::CodeGroup {
                tabs: vec![
                    CodeTab {
                        language: Language::Cpp20,
                        code: "int a = 1;".to_string(),
                    },
                    CodeTab {
                        language: Language::C17,
                        code: "int b = 2;".to_string(),
                    },
                    CodeTab {
                        language: Language::Python3,
                        code: "a = 3".to_string(),
                    },
                    CodeTab {
                        language: Language::Java,
                        code: "int d = 4;".to_string(),
                    },
                ],
            }
        );
        assert_eq!(
            blocks[2],
            ProseBlock::Code {
                lang: Some("text".to_string()),
                code: "pseudocode".to_string(),
            }
        );
        assert_eq!(blocks.len(), 3);

        let single = build_markdown_blocks("```cpp\nint only = 1;\n```\n");
        assert_eq!(
            single,
            vec![ProseBlock::Code {
                lang: Some("cpp".to_string()),
                code: "int only = 1;".to_string(),
            }]
        );

        let merge = include_str!("../../../../content/sorting/merge-sort.md");
        assert!(build_markdown_blocks(merge).iter().any(|block| matches!(
            block,
            ProseBlock::CodeGroup { tabs }
                if tabs.len() == 4
                    && tabs.iter().any(|tab| tab.language == Language::Cpp20)
                    && tabs.iter().any(|tab| tab.language == Language::C17)
                    && tabs.iter().any(|tab| tab.language == Language::Python3)
                    && tabs.iter().any(|tab| tab.language == Language::Java)
        )));
    }

    #[test]
    fn real_chapters_load_all_cases_and_group_code_tabs() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let paths = ContentPaths::new(root);
        for slug in [
            "foundations/big-o-constraints",
            "foundations/memory-cache",
            "sorting/merge-sort",
        ] {
            let session =
                load_lesson_session(&paths, slug).unwrap_or_else(|err| panic!("{slug}: {err:#}"));
            assert!(
                !session.loaded.cases.is_empty(),
                "{slug} should load all test cases"
            );
            let blocks: Vec<ProseBlock> = session
                .loaded
                .doc
                .sections
                .iter()
                .flat_map(|section| section.blocks.iter())
                .filter_map(|block| match block {
                    Block::Markdown(text)
                    | Block::Callout(dsa_content::CalloutBlock { body: text, .. }) => {
                        Some(build_markdown_blocks(text))
                    }
                    _ => None,
                })
                .flatten()
                .collect();
            assert!(
                blocks.iter().any(|block| matches!(
                    block,
                    ProseBlock::CodeGroup { tabs } if tabs.len() == 4
                )),
                "{slug} should contain a four-language code group"
            );
            if slug == "foundations/big-o-constraints" {
                assert!(blocks.iter().any(|block| matches!(
                    block,
                    ProseBlock::Table { headers, .. }
                        if headers.first().map(String::as_str) == Some("Loop shape")
                )));
            }
        }
    }

    #[test]
    fn selected_code_tab_falls_back_to_first_tab() {
        let tabs = vec![
            CodeTab {
                language: Language::Cpp20,
                code: "cpp".to_string(),
            },
            CodeTab {
                language: Language::Java,
                code: "java".to_string(),
            },
        ];
        assert_eq!(selected_code_tab_index(&tabs, Language::Java), 1);
        assert_eq!(selected_code_tab_index(&tabs, Language::Python3), 0);
    }

    #[test]
    fn markdown_parses_gfm_table_from_big_o_lesson() {
        let big_o = include_str!("../../../../content/foundations/big-o-constraints.md");
        let blocks = build_markdown_blocks(big_o);
        let table = blocks
            .iter()
            .find_map(|block| match block {
                ProseBlock::Table { headers, rows } => Some((headers, rows)),
                _ => None,
            })
            .expect("table block in big-o lesson");
        assert_eq!(
            table.0,
            &vec![
                "Loop shape".to_string(),
                "Count".to_string(),
                "At n = 1,000".to_string(),
                "At n = 100,000".to_string(),
            ]
        );
        assert_eq!(table.1.len(), 4);
        assert_eq!(table.1[0][0], "single pass");
        assert_eq!(table.1[0][1], "`n`");
        assert_eq!(table.1[3][0], "nested pair loop");
    }

    #[test]
    fn wrapped_prose_with_list_like_prefixes_stays_in_paragraph() {
        let blocks = build_markdown_blocks(
            "Precedence rules are compact.\n2. When a new operator arrives.\n\nA sentence wraps\n* not a bullet\nand continues.\n",
        );
        assert_eq!(
            blocks,
            vec![
                ProseBlock::Paragraph(
                    "Precedence rules are compact. 2. When a new operator arrives.".to_string(),
                ),
                ProseBlock::Paragraph("A sentence wraps * not a bullet and continues.".to_string(),),
            ]
        );
    }

    #[test]
    fn markdown_blocks_keep_wrapped_prose_from_shipped_lessons() {
        let expression = include_str!("../../../../content/stacks/expression-parsing.md");
        let expression_blocks = build_markdown_blocks(expression);
        assert!(expression_blocks.iter().any(|block| matches!(
            block,
            ProseBlock::Paragraph(text)
                if text.contains("Precedence rules are compact")
                    && text.contains("2. When a new operator arrives")
                    && text.contains("until the top is an opening parenthesis")
        )));
        assert!(!expression_blocks.iter().any(|block| matches!(
            block,
            ProseBlock::Ordered(items)
                if items
                    .iter()
                    .any(|(_, item)| item.starts_with("When a new operator arrives"))
        )));

        let prefix = include_str!("../../../../content/strings/prefix-hashing.md");
        let prefix_blocks = build_markdown_blocks(prefix);
        assert!(prefix_blocks.iter().any(|block| matches!(
            block,
            ProseBlock::Paragraph(text)
                if text.contains("starting at index")
                    && text.contains("6. Query one compares")
        )));
        assert!(!prefix_blocks.iter().any(|block| matches!(
            block,
            ProseBlock::Ordered(items)
                if items
                    .iter()
                    .any(|(_, item)| item.starts_with("Query one compares"))
        )));

        let topo = include_str!("../../../../content/graphs/topological-sort.md");
        let topo_blocks = build_markdown_blocks(topo);
        let ordered = topo_blocks
            .iter()
            .find_map(|block| match block {
                ProseBlock::Ordered(items)
                    if items.iter().any(|(_, item)| item.contains("**Pop 4.**")) =>
                {
                    Some(items)
                }
                _ => None,
            })
            .expect("topological-sort ordered list");
        let pop4 = ordered
            .iter()
            .find(|(_, item)| item.contains("**Pop 4.**"))
            .expect("Pop 4 item");
        assert!(pop4.1.contains("5. Heap `[5]`."));
        assert_eq!(
            ordered.iter().filter(|(marker, _)| marker == "5.").count(),
            1
        );

        let bitmask = include_str!("../../../../content/dp/bitmask-dp.md");
        assert!(build_markdown_blocks(bitmask).iter().any(|block| matches!(
            block,
            ProseBlock::Paragraph(text)
                if text.contains("Submask enumeration") && text.contains("- 1) & mask)")
        )));

        let bits = include_str!("../../../../content/math/bit-manipulation.md");
        assert!(build_markdown_blocks(bits).iter().any(|block| matches!(
            block,
            ProseBlock::Paragraph(text)
                if text.contains("clears the lowest set bit")
                    && text.contains("- 1` until zero.")
        )));
    }

    #[test]
    fn code_pane_width_tracks_longest_line() {
        let short = code_pane_content_width(&["a", "abc"]);
        let long = code_pane_content_width(&["a", "a".repeat(80).as_str()]);
        assert!(long > short);
        assert!(short > 76.0);
        assert!(code_pane_content_width(&[]) > 0.0);
    }

    #[test]
    fn inline_spans_parse_code_and_bold() {
        assert_eq!(
            parse_inline("Use `left` and **right** pointers."),
            vec![
                InlineSpan::Text("Use ".to_string()),
                InlineSpan::Code("left".to_string()),
                InlineSpan::Text(" and ".to_string()),
                InlineSpan::Bold("right".to_string()),
                InlineSpan::Text(" pointers.".to_string()),
            ]
        );
        assert_eq!(
            parse_inline("plain **unclosed"),
            vec![InlineSpan::Text("plain **unclosed".to_string())]
        );
        assert_eq!(
            parse_inline("**Treating `log n` as base-sensitive.**"),
            vec![
                InlineSpan::Bold("Treating ".to_string()),
                InlineSpan::BoldCode("log n".to_string()),
                InlineSpan::Bold(" as base-sensitive.".to_string()),
            ]
        );
        let rendered: String = parse_inline("**Treating `log n` as base-sensitive.**")
            .into_iter()
            .map(|span| match span {
                InlineSpan::Text(value)
                | InlineSpan::Code(value)
                | InlineSpan::Bold(value)
                | InlineSpan::BoldCode(value) => value,
            })
            .collect();
        assert_eq!(rendered, "Treating log n as base-sensitive.");
        assert!(!rendered.contains('`'));
    }

    #[test]
    fn toc_display_label_shortens_colon_headings() {
        assert_eq!(
            toc_display_label("Brute Force: Checking Every Pair"),
            "Brute Force"
        );
        assert_eq!(
            toc_display_label("Why Merge Sort exists"),
            "Why Merge Sort exists"
        );
        assert_eq!(toc_display_label(": leading"), ": leading");
    }

    #[test]
    fn run_state_cases_finishes_all_cases_and_picks_nontrivial_featured() {
        let mut session = sample_session(1);
        let cases = vec![
            dsa_content::TestCase {
                name: "empty".to_string(),
                stdin: "0\n".to_string(),
                expected_stdout: "\n".to_string(),
            },
            dsa_content::TestCase {
                name: "large".to_string(),
                stdin: "5\n5 4 3 2 1\n".to_string(),
                expected_stdout: "1 2 3 4 5\n".to_string(),
            },
        ];
        let result = |name_stdout: &str, exit_code: i32| RunResult {
            language: Language::Cpp20,
            compiler: "g++".to_string(),
            stdout: name_stdout.to_string(),
            stderr: String::new(),
            exit_code,
            duration_ms: 4,
        };
        advance_run_state_cases(
            &mut session,
            Language::Cpp20,
            &cases,
            Ok(vec![result("\n", 0), result("1 2 3 4 5\n", 0)]),
        );
        match &session.run_state {
            RunState::Done {
                passed,
                passed_count,
                total_count,
                cases,
                ..
            } => {
                assert_eq!(*passed, Some(true));
                assert_eq!(*passed_count, 2);
                assert_eq!(*total_count, 2);
                assert_eq!(cases.len(), 2);
                let featured = select_featured_case(cases).unwrap();
                assert_eq!(featured.name, "large");
                assert_eq!(featured.stdin, "5\n5 4 3 2 1\n");
                assert_eq!(featured.stdout, "1 2 3 4 5\n");
                assert_eq!(featured.expected, "1 2 3 4 5\n");
            }
            other => panic!("expected Done, got {other:?}"),
        }

        advance_run_state_cases(
            &mut session,
            Language::Cpp20,
            &cases,
            Ok(vec![result("\n", 0), result("wrong\n", 0)]),
        );
        match &session.run_state {
            RunState::Done {
                passed,
                passed_count,
                total_count,
                ..
            } => {
                assert_eq!(*passed, Some(false));
                assert_eq!(*passed_count, 1);
                assert_eq!(*total_count, 2);
            }
            other => panic!("expected Done, got {other:?}"),
        }
    }

    #[test]
    fn playback_speed_constant() {
        assert_eq!(SPEEDS, [0.5, 1.0, 1.5, 2.0]);
        assert_eq!(SPEEDS[1], 1.0);
        assert_eq!(playback_interval_ms(0.5), 800);
        assert_eq!(playback_interval_ms(1.0), 400);
        assert_eq!(playback_interval_ms(1.5), 266);
        assert_eq!(playback_interval_ms(2.0), 200);
        assert_eq!(cycle_speed_index(0), 1);
        assert_eq!(cycle_speed_index(3), 0);
    }

    #[test]
    fn lesson_progress_pct_formula() {
        assert_eq!(lesson_progress_pct(0.0, 400.0), 0.0);
        assert_eq!(lesson_progress_pct(-200.0, 400.0), 50.0);
        assert_eq!(lesson_progress_pct(-400.0, 400.0), 100.0);
        assert_eq!(lesson_progress_pct(-500.0, 400.0), 100.0);
        assert_eq!(lesson_progress_pct(100.0, 400.0), 0.0);
        assert_eq!(lesson_progress_pct(0.0, 0.0), 100.0);
        assert_eq!(lesson_progress_pct(f32::NAN, 400.0), 0.0);
    }

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    struct TempRoot {
        path: PathBuf,
    }

    impl TempRoot {
        fn new(tag: &str) -> Self {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "rustyleet-lesson-{tag}-{}-{id}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            Self { path }
        }
    }

    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn load_lesson_session_reads_doc_trace_sources_and_first_case() {
        let root = TempRoot::new("fixture");
        let paths = ContentPaths::new(root.path.clone());
        let content = paths.content_dir().join("sorting");
        std::fs::create_dir_all(&content).unwrap();
        std::fs::write(paths.lesson_path("sorting/merge-sort"), LESSON).unwrap();
        let dir = paths.snippet_dir("sorting/merge-sort");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("trace.json"),
            r#"{"kind":"array_1d","steps":[{"step_index":0,"narration":"start","variables":{},"line_map":{"cpp":10,"c":11,"py":12,"java":13},"array":[2,1],"active":[],"compare":null,"markers":{},"aux":null}]}"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("tests.json"),
            r#"{"cases":[{"name":"basic","stdin":"2\n1\n","expected_stdout":"1 2\n"},{"name":"empty","stdin":"0\n","expected_stdout":"\n"}]}"#,
        )
        .unwrap();
        std::fs::write(dir.join("solution.cpp"), "// cpp").unwrap();
        std::fs::write(dir.join("solution.c"), "// c").unwrap();
        std::fs::write(dir.join("solution.py"), "# py").unwrap();
        std::fs::write(dir.join("Solution.java"), "// java").unwrap();

        let session = load_lesson_session(&paths, "sorting/merge-sort").unwrap();
        assert_eq!(session.loaded.chapter_slug, "sorting/merge-sort");
        assert_eq!(session.loaded.doc.frontmatter.title, "Merge Sort");
        assert_eq!(session.loaded.trace.step_count(), 1);
        assert_eq!(session.loaded.sources.len(), 4);
        assert_eq!(
            session
                .loaded
                .sources
                .get(&Language::Cpp20)
                .map(String::as_str),
            Some("// cpp")
        );
        assert_eq!(
            session
                .loaded
                .sources
                .get(&Language::Java)
                .map(String::as_str),
            Some("// java")
        );
        assert_eq!(
            session.loaded.cases,
            vec![
                dsa_content::TestCase {
                    name: "basic".to_string(),
                    stdin: "2\n1\n".to_string(),
                    expected_stdout: "1 2\n".to_string(),
                },
                dsa_content::TestCase {
                    name: "empty".to_string(),
                    stdin: "0\n".to_string(),
                    expected_stdout: "\n".to_string(),
                },
            ]
        );
        assert_eq!(session.language, Language::Cpp20);
        assert_eq!(session.step, 0);
        assert!(!session.playing);
        assert_eq!(session.speed_idx, 1);
        assert!(matches!(session.run_state, RunState::Idle));
        assert_eq!(session.toc_section.as_deref(), Some("why"));
        assert_eq!(session.progress_pct, 0.0);

        std::fs::remove_file(dir.join("solution.py")).unwrap();
        let err = load_lesson_session(&paths, "sorting/merge-sort")
            .unwrap_err()
            .to_string();
        assert!(err.contains("solution.py"), "{err}");
    }

    #[test]
    fn run_request_uses_snippet_dir_and_first_case_stdin() {
        let request = run_request_for(
            &ContentPaths::new(PathBuf::from("/tmp/rustyleet-data")),
            "sorting/merge-sort",
            Language::Cpp20,
            Some("2\n1\n"),
        );
        assert_eq!(
            request.source,
            PathBuf::from("/tmp/rustyleet-data/snippets/sorting/merge-sort/solution.cpp")
        );
        assert_eq!(request.stdin, "2\n1\n");
        assert!(!request.sanitize);
        assert_eq!(request.compiler, CompilerChoice::Auto);
        let no_case = run_request_for(
            &ContentPaths::new(PathBuf::from("/tmp/rustyleet-data")),
            "sorting/merge-sort",
            Language::Java,
            None,
        );
        assert_eq!(no_case.stdin, "");
        assert_eq!(no_case.source.file_name().unwrap(), "Solution.java");
    }
}
