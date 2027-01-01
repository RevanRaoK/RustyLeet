//! Pure UI state helpers: routes, split ratio, sheet filters, heatmap navigation.

use std::collections::BTreeMap;

use dsa_content::{LessonDoc, TestCase};
use dsa_core::curriculum::{Curriculum, Track};
use dsa_core::sheet::{Difficulty, SheetProblem};
use dsa_core::trace::Trace;
use dsa_runner::Language;
use dsa_storage::date::CivilDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Route {
    #[default]
    Hub,
    Topics,
    Lesson,
    Sheet,
    Mistakes,
}

impl Route {
    pub fn as_str(self) -> &'static str {
        match self {
            Route::Hub => "hub",
            Route::Topics => "topics",
            Route::Lesson => "lesson",
            Route::Sheet => "sheet",
            Route::Mistakes => "mistakes",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "hub" => Some(Route::Hub),
            "topics" => Some(Route::Topics),
            "lesson" => Some(Route::Lesson),
            "sheet" => Some(Route::Sheet),
            "mistakes" => Some(Route::Mistakes),
            _ => None,
        }
    }
}

const SPLIT_MIN: f32 = 0.36;
const SPLIT_MAX: f32 = 0.62;
const SPLIT_DEFAULT: f32 = 0.48;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplitRatio(f32);

impl SplitRatio {
    pub fn new(value: f32) -> Self {
        if value.is_finite() {
            Self(value.clamp(SPLIT_MIN, SPLIT_MAX))
        } else {
            Self(SPLIT_DEFAULT)
        }
    }

    pub fn as_f32(self) -> f32 {
        self.0
    }

    pub fn step(self, delta: f32) -> Self {
        Self::new(self.0 + delta)
    }

    pub fn home(self) -> Self {
        Self(SPLIT_MIN)
    }

    pub fn end(self) -> Self {
        Self(SPLIT_MAX)
    }
}

impl Default for SplitRatio {
    fn default() -> Self {
        Self(SPLIT_DEFAULT)
    }
}

pub fn format_split_ratio(ratio: SplitRatio) -> String {
    format!("{:.4}", ratio.as_f32())
}

/// Reduced motion is opt-in through `RUSTYLEET_REDUCED_MOTION=1|true|yes`.
/// GPUI has no CSS media query, so the app reads this environment variable.
/// Visualizers/playback already update via crisp state swaps with no
/// transform/scale animation, so playback remains available either way.
pub fn parse_reduced_motion(value: Option<&str>) -> bool {
    matches!(
        value.map(str::trim).map(str::to_ascii_lowercase).as_deref(),
        Some("1" | "true" | "yes")
    )
}

#[allow(dead_code)] // Reserved for future animated UI; current updates are already crisp.
pub fn reduced_motion() -> bool {
    parse_reduced_motion(std::env::var("RUSTYLEET_REDUCED_MOTION").ok().as_deref())
}

pub fn default_lesson_chapter(curriculum: &Curriculum, track: Track) -> Option<String> {
    track
        .filtered_volumes(curriculum)
        .first()
        .and_then(|volume| volume.chapters.first())
        .map(|chapter| chapter.slug.clone())
}

/// Keeps `slug` when it is visible under `track` (unknown slugs are preserved
/// so load errors still surface), otherwise falls back to the first visible
/// chapter. Passing `None` selects the first visible chapter.
pub fn resolve_visible_chapter(
    curriculum: &Curriculum,
    track: Track,
    slug: Option<&str>,
) -> Option<String> {
    match slug {
        Some(slug) => match curriculum.find_chapter(slug) {
            Some((_, chapter)) if !track.includes_advanced() && chapter.advanced => {
                default_lesson_chapter(curriculum, track)
            }
            _ => Some(slug.to_string()),
        },
        None => default_lesson_chapter(curriculum, track),
    }
}

/// Reconciles an active/loaded lesson selection with `track`.
/// Mutates `active_chapter` to a track-visible chapter and returns true when a
/// loaded session for a different (or hidden) chapter must be discarded.
/// ADV chrome is only shown in the Complete track; Sprint never advertises
/// advanced chapters or sections.
pub fn show_advanced_badge(
    track: Track,
    chapter_advanced: bool,
    has_advanced_sections: bool,
) -> bool {
    track == Track::Complete && (chapter_advanced || has_advanced_sections)
}

pub fn apply_track_to_lesson_selection(
    curriculum: &Curriculum,
    track: Track,
    active_chapter: &mut Option<String>,
    loaded_chapter: Option<&str>,
) -> bool {
    let candidate = active_chapter.as_deref().or(loaded_chapter);
    let resolved = resolve_visible_chapter(curriculum, track, candidate);
    let discard = match (resolved.as_deref(), loaded_chapter) {
        (Some(target), Some(loaded)) => target != loaded,
        (None, Some(_)) => true,
        _ => false,
    };
    *active_chapter = resolved;
    discard
}

pub const SPEEDS: [f32; 4] = [0.5, 1.0, 1.5, 2.0];

#[derive(Debug, Clone)]
pub struct LoadedLesson {
    pub chapter_slug: String,
    pub doc: LessonDoc,
    pub trace: Trace,
    pub sources: BTreeMap<Language, String>,
    pub cases: Vec<TestCase>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseRunResult {
    pub name: String,
    pub stdin: String,
    pub expected: String,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub passed: bool,
}

#[derive(Debug, Clone)]
pub struct LessonSession {
    pub loaded: LoadedLesson,
    pub language: Language,
    pub step: usize,
    pub playing: bool,
    pub speed_idx: usize,
    pub run_state: RunState,
    pub toc_section: Option<String>,
    pub progress_pct: f32,
}

#[derive(Debug, Clone)]
pub enum RunState {
    Idle,
    Running,
    Done {
        language: Language,
        passed: Option<bool>,
        passed_count: usize,
        total_count: usize,
        cases: Vec<CaseRunResult>,
        stdout: String,
        stderr: String,
        compiler: String,
        duration_ms: u128,
    },
    Failed(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitKey {
    Left,
    Right,
    Home,
    End,
}

pub fn apply_split_key(key: SplitKey, shift: bool, current: SplitRatio) -> SplitRatio {
    let delta = if shift { 0.05 } else { 0.02 };
    match key {
        SplitKey::Left => current.step(-delta),
        SplitKey::Right => current.step(delta),
        SplitKey::Home => current.home(),
        SplitKey::End => current.end(),
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SheetFilter {
    pub query: String,
    pub difficulty: Option<Difficulty>,
    pub tag: Option<String>,
    pub volume: Option<String>,
}

pub fn filter_sheet<'a>(
    problems: &'a [SheetProblem],
    filter: &SheetFilter,
) -> Vec<&'a SheetProblem> {
    let query = filter.query.trim().to_lowercase();
    let tag = filter
        .tag
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_lowercase);
    let volume_prefix = filter
        .volume
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(|v| format!("{}/", v.trim_end_matches('/').to_lowercase()));
    problems
        .iter()
        .filter(|problem| {
            if let Some(difficulty) = filter.difficulty
                && problem.difficulty != difficulty
            {
                return false;
            }
            if let Some(tag) = &tag
                && !problem
                    .tags
                    .iter()
                    .any(|candidate| candidate.to_lowercase() == *tag)
            {
                return false;
            }
            if let Some(prefix) = &volume_prefix
                && !problem.related_chapter.to_lowercase().starts_with(prefix)
            {
                return false;
            }
            if query.is_empty() {
                return true;
            }
            problem.title.to_lowercase().contains(&query)
                || problem.description.to_lowercase().contains(&query)
                || problem.slug.to_lowercase().contains(&query)
                || problem
                    .tags
                    .iter()
                    .any(|candidate| candidate.to_lowercase().contains(&query))
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeatmapKey {
    Up,
    Down,
    Left,
    Right,
}

pub fn heatmap_nav(date: CivilDate, key: HeatmapKey, year: i32) -> CivilDate {
    let delta = match key {
        HeatmapKey::Up => -1,
        HeatmapKey::Down => 1,
        HeatmapKey::Left => -7,
        HeatmapKey::Right => 7,
    };
    let min = CivilDate {
        year,
        month: 1,
        day: 1,
    }
    .to_days();
    let max = CivilDate {
        year,
        month: 12,
        day: 31,
    }
    .to_days();
    CivilDate::from_days((date.to_days() + delta).clamp(min, max))
}

#[cfg(test)]
mod tests {
    use super::*;
    use dsa_core::sheet::{Platform, PlatformLink};

    fn approx(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 1e-6,
            "expected {expected}, got {actual}"
        );
    }

    fn problem(
        id: u32,
        title: &str,
        description: &str,
        slug: &str,
        difficulty: Difficulty,
        tags: &[&str],
        related_chapter: &str,
    ) -> SheetProblem {
        SheetProblem {
            id,
            slug: slug.to_string(),
            title: title.to_string(),
            description: description.to_string(),
            difficulty,
            tags: tags.iter().map(|t| t.to_string()).collect(),
            related_chapter: related_chapter.to_string(),
            primary_link: PlatformLink {
                platform: Platform::LeetCode,
                url: format!("https://leetcode.com/problems/{slug}/"),
                is_free: true,
            },
            alternate_links: Vec::new(),
            is_premium_redirect: false,
        }
    }

    fn sample_problems() -> Vec<SheetProblem> {
        vec![
            problem(
                1,
                "Merge Sort Stability",
                "Compare equal keys without swapping them.",
                "merge-sort-stability",
                Difficulty::Easy,
                &["Sorting", "Array"],
                "sorting/merge-sort",
            ),
            problem(
                2,
                "Graph BFS Shortest Path",
                "Find unweighted distances with a queue.",
                "graph-bfs-shortest-path",
                Difficulty::Medium,
                &["Graph", "BFS"],
                "graphs/bfs",
            ),
            problem(
                3,
                "Median of Two Sorted Arrays",
                "Binary search the partition between arrays.",
                "median-two-sorted-arrays",
                Difficulty::Hard,
                &["array", "binary-search"],
                "sorting/binary-search",
            ),
        ]
    }

    #[test]
    fn route_defaults_and_roundtrips_lowercase() {
        assert_eq!(Route::default(), Route::Hub);
        for route in [
            Route::Hub,
            Route::Topics,
            Route::Lesson,
            Route::Sheet,
            Route::Mistakes,
        ] {
            let text = route.as_str();
            assert_eq!(text, text.to_ascii_lowercase());
            assert_eq!(Route::parse(text), Some(route));
        }
        assert_eq!(Route::parse("not-a-route"), None);
        assert_eq!(Route::parse(""), None);
        assert_eq!(
            serde_json::to_string(&Route::Mistakes).unwrap(),
            "\"mistakes\""
        );
        let parsed: Route = serde_json::from_str("\"lesson\"").unwrap();
        assert_eq!(parsed, Route::Lesson);
    }

    #[test]
    fn split_ratio_clamps_to_bounds() {
        approx(SplitRatio::new(0.0).as_f32(), 0.36);
        approx(SplitRatio::new(-2.0).as_f32(), 0.36);
        approx(SplitRatio::new(0.36).as_f32(), 0.36);
        approx(SplitRatio::new(0.5).as_f32(), 0.5);
        approx(SplitRatio::new(0.62).as_f32(), 0.62);
        approx(SplitRatio::new(1.0).as_f32(), 0.62);
        approx(
            SplitRatio::new(f32::NAN).as_f32(),
            SplitRatio::default().as_f32(),
        );
        approx(SplitRatio::default().as_f32(), 0.48);
    }

    #[test]
    fn split_ratio_step_home_end() {
        let base = SplitRatio::new(0.5);
        approx(base.step(0.02).as_f32(), 0.52);
        approx(base.step(-0.05).as_f32(), 0.45);
        approx(SplitRatio::new(0.61).step(0.05).as_f32(), 0.62);
        approx(SplitRatio::new(0.37).step(-0.05).as_f32(), 0.36);
        approx(base.home().as_f32(), 0.36);
        approx(base.end().as_f32(), 0.62);
    }

    #[test]
    fn apply_split_key_handles_all_keys_and_shift() {
        let base = SplitRatio::new(0.5);
        let cases = [
            (SplitKey::Left, false, 0.48),
            (SplitKey::Left, true, 0.45),
            (SplitKey::Right, false, 0.52),
            (SplitKey::Right, true, 0.55),
            (SplitKey::Home, false, 0.36),
            (SplitKey::Home, true, 0.36),
            (SplitKey::End, false, 0.62),
            (SplitKey::End, true, 0.62),
        ];
        for (key, shift, expected) in cases {
            approx(apply_split_key(key, shift, base).as_f32(), expected);
        }
        approx(
            apply_split_key(SplitKey::Left, false, SplitRatio::new(0.36)).as_f32(),
            0.36,
        );
        approx(
            apply_split_key(SplitKey::Right, false, SplitRatio::new(0.62)).as_f32(),
            0.62,
        );
        approx(
            apply_split_key(SplitKey::Left, true, SplitRatio::new(0.4)).as_f32(),
            0.36,
        );
        approx(
            apply_split_key(SplitKey::Right, true, SplitRatio::new(0.6)).as_f32(),
            0.62,
        );
    }

    #[test]
    fn heatmap_nav_moves_by_day_and_week() {
        let date = CivilDate::new(2026, 6, 15).unwrap();
        let day = |y, m, d| CivilDate::new(y, m, d).unwrap();
        assert_eq!(heatmap_nav(date, HeatmapKey::Up, 2026), day(2026, 6, 14));
        assert_eq!(heatmap_nav(date, HeatmapKey::Down, 2026), day(2026, 6, 16));
        assert_eq!(heatmap_nav(date, HeatmapKey::Left, 2026), day(2026, 6, 8));
        assert_eq!(heatmap_nav(date, HeatmapKey::Right, 2026), day(2026, 6, 22));
    }

    #[test]
    fn heatmap_nav_clamps_to_year_bounds() {
        let day = |y, m, d| CivilDate::new(y, m, d).unwrap();
        assert_eq!(
            heatmap_nav(day(2026, 1, 1), HeatmapKey::Up, 2026),
            day(2026, 1, 1)
        );
        assert_eq!(
            heatmap_nav(day(2026, 1, 1), HeatmapKey::Left, 2026),
            day(2026, 1, 1)
        );
        assert_eq!(
            heatmap_nav(day(2026, 1, 3), HeatmapKey::Left, 2026),
            day(2026, 1, 1)
        );
        assert_eq!(
            heatmap_nav(day(2026, 1, 1), HeatmapKey::Right, 2026),
            day(2026, 1, 8)
        );
        assert_eq!(
            heatmap_nav(day(2026, 12, 31), HeatmapKey::Down, 2026),
            day(2026, 12, 31)
        );
        assert_eq!(
            heatmap_nav(day(2026, 12, 31), HeatmapKey::Right, 2026),
            day(2026, 12, 31)
        );
        assert_eq!(
            heatmap_nav(day(2026, 12, 28), HeatmapKey::Right, 2026),
            day(2026, 12, 31)
        );
    }

    #[test]
    fn heatmap_nav_handles_leap_year_february() {
        let day = |y, m, d| CivilDate::new(y, m, d).unwrap();
        assert_eq!(
            heatmap_nav(day(2024, 2, 28), HeatmapKey::Down, 2024),
            day(2024, 2, 29)
        );
        assert_eq!(
            heatmap_nav(day(2024, 3, 4), HeatmapKey::Left, 2024),
            day(2024, 2, 26)
        );
        assert_eq!(
            heatmap_nav(day(2023, 2, 28), HeatmapKey::Down, 2023),
            day(2023, 3, 1)
        );
    }

    fn ids(problems: &[&SheetProblem]) -> Vec<u32> {
        problems.iter().map(|p| p.id).collect()
    }

    #[test]
    fn filter_sheet_query_is_case_insensitive_across_fields() {
        let problems = sample_problems();
        let with_query = |query: &str| SheetFilter {
            query: query.to_string(),
            ..Default::default()
        };
        assert_eq!(
            ids(&filter_sheet(
                &problems,
                &SheetFilter {
                    query: "  ".to_string(),
                    ..Default::default()
                }
            )),
            vec![1, 2, 3]
        );
        assert_eq!(
            ids(&filter_sheet(&problems, &with_query("  merge  "))),
            vec![1]
        );
        assert_eq!(ids(&filter_sheet(&problems, &with_query("QUEUE"))), vec![2]);
        assert_eq!(
            ids(&filter_sheet(&problems, &with_query("TWO-SORTED"))),
            vec![3]
        );
        assert_eq!(
            ids(&filter_sheet(&problems, &with_query("binary-search"))),
            vec![3]
        );
        assert!(filter_sheet(&problems, &with_query("nothing")).is_empty());
    }

    #[test]
    fn filter_sheet_difficulty_tag_volume_and_combined() {
        let problems = sample_problems();
        let with_difficulty = |difficulty| SheetFilter {
            difficulty: Some(difficulty),
            ..Default::default()
        };
        assert_eq!(
            ids(&filter_sheet(&problems, &with_difficulty(Difficulty::Hard))),
            vec![3]
        );
        assert_eq!(
            ids(&filter_sheet(&problems, &with_difficulty(Difficulty::Easy))),
            vec![1]
        );

        let with_tag = |tag: &str| SheetFilter {
            tag: Some(tag.to_string()),
            ..Default::default()
        };
        assert_eq!(
            ids(&filter_sheet(&problems, &with_tag("ARRAY"))),
            vec![1, 3]
        );
        assert!(filter_sheet(&problems, &with_tag("arr")).is_empty());

        let with_volume = |volume: &str| SheetFilter {
            volume: Some(volume.to_string()),
            ..Default::default()
        };
        assert_eq!(
            ids(&filter_sheet(&problems, &with_volume("sorting"))),
            vec![1, 3]
        );
        assert!(filter_sheet(&problems, &with_volume("graph")).is_empty());
        assert_eq!(
            ids(&filter_sheet(&problems, &with_volume("graphs"))),
            vec![2]
        );

        let filter = SheetFilter {
            query: "sort".to_string(),
            difficulty: Some(Difficulty::Hard),
            tag: Some("array".to_string()),
            volume: Some("sorting".to_string()),
        };
        assert_eq!(ids(&filter_sheet(&problems, &filter)), vec![3]);
    }

    #[test]
    fn resolve_visible_chapter_redirects_hidden_advanced() {
        use dsa_core::curriculum::{Chapter, Curriculum, Volume};
        let chapter = |slug: &str, advanced: bool| Chapter {
            slug: slug.to_string(),
            title: slug.to_string(),
            summary: String::new(),
            est_minutes: 10,
            advanced,
            snippet_dir: slug.to_string(),
        };
        let curriculum = Curriculum {
            volumes: vec![Volume {
                number: 1,
                slug: "sorting".to_string(),
                title: "Sorting".to_string(),
                summary: String::new(),
                chapters: vec![
                    chapter("sorting/advanced", true),
                    chapter("sorting/merge-sort", false),
                ],
            }],
            topics: Vec::new(),
        };
        // Complete keeps the advanced chapter; Sprint redirects to the first visible.
        assert_eq!(
            resolve_visible_chapter(&curriculum, Track::Complete, Some("sorting/advanced"))
                .as_deref(),
            Some("sorting/advanced")
        );
        assert_eq!(
            resolve_visible_chapter(&curriculum, Track::Sprint, Some("sorting/advanced"))
                .as_deref(),
            Some("sorting/merge-sort")
        );
        assert_eq!(
            resolve_visible_chapter(&curriculum, Track::Sprint, None).as_deref(),
            Some("sorting/merge-sort")
        );
        assert!(!show_advanced_badge(Track::Sprint, true, true));
        assert!(!show_advanced_badge(Track::Sprint, false, true));
        assert!(show_advanced_badge(Track::Complete, true, false));
        assert!(show_advanced_badge(Track::Complete, false, true));
        assert!(!show_advanced_badge(Track::Complete, false, false));
    }

    #[test]
    fn reduced_motion_env_parser() {
        for raw in ["1", "true", "TRUE", " yes ", "Yes"] {
            assert!(parse_reduced_motion(Some(raw)), "{raw:?} should enable");
        }
        for raw in ["0", "false", "no", "", "  ", "off"] {
            assert!(!parse_reduced_motion(Some(raw)), "{raw:?} should disable");
        }
        assert!(!parse_reduced_motion(None));
    }
}
