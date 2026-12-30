//! Study Hub: Continue card, Solve Twice queue, Track combo, month-wise heatmap.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

use dsa_core::curriculum::{Chapter, Curriculum, Track, Volume};
use dsa_storage::date::CivilDate;
use dsa_storage::heatmap::{
    HeatmapDay, HeatmapMonthwise, build_heatmap, day_label, intensity_for,
};
use dsa_storage::repo::LessonProgress;
use gpui_kit::base::StyledExt as _;
use gpui_kit::prelude::*;
use gpui_kit::text;
use gpui_kit::{
    AnyElement, ClickEvent, Context, Div, ElementId, FontWeight, KeyDownEvent, Role, SharedString,
    div, px, relative, rgb, svg,
};

use crate::keymap::{CONTEXT_HEATMAP, HeatmapDown, HeatmapLeft, HeatmapRight, HeatmapUp};
use crate::shell::{RustyLeetApp, text_label};
use crate::state::HeatmapKey;
use crate::theme::{FONT_DISPLAY, FONT_MONO, ThemeTokens, focus_ring};

pub const HEATMAP_CELL_PX: f32 = 11.0;
pub const HEATMAP_GAP_PX: f32 = 3.0;
pub const HEATMAP_RADIUS_PX: f32 = 2.5;
pub const HEATMAP_MONTH_GAP_PX: f32 = 10.0;
pub const DSA_SHEET_TOTAL: u32 = 520;

/// Roving keyboard focus over one calendar year of the month-wise heatmap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeatmapFocus {
    pub selected: CivilDate,
    pub year: i32,
}

impl HeatmapFocus {
    /// Defaults to today when it falls in `year`, otherwise Dec 31 of `year`.
    pub fn new(year: i32, today: CivilDate) -> Self {
        let selected = if today.year == year {
            today
        } else {
            CivilDate::new(year, 12, 31).expect("December 31 is always a valid date")
        };
        Self { selected, year }
    }

    pub fn apply_key(&mut self, key: HeatmapKey) -> CivilDate {
        self.selected = crate::state::heatmap_nav(self.selected, key, self.year);
        self.selected
    }

    pub fn label(&self, activity: &BTreeMap<CivilDate, u32>) -> String {
        let count = activity.get(&self.selected).copied().unwrap_or(0);
        day_label(&HeatmapDay {
            date: self.selected,
            count,
            intensity: intensity_for(count),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContinueChoice {
    pub chapter_slug: String,
    pub title: String,
    pub summary: String,
    pub volume_title: String,
    pub progress_pct: u32,
    pub all_complete: bool,
}

fn sanitize_pct(value: f32) -> u32 {
    if value.is_finite() {
        value.clamp(0.0, 100.0).round() as u32
    } else {
        0
    }
}

pub(crate) fn round_percent(completed: usize, total: usize) -> u32 {
    if total == 0 {
        0
    } else {
        ((completed as u64 * 100 + total as u64 / 2) / total as u64) as u32
    }
}

fn continue_choice(volume: &Volume, chapter: &Chapter, pct: u32, all_complete: bool) -> ContinueChoice {
    ContinueChoice {
        chapter_slug: chapter.slug.clone(),
        title: chapter.title.clone(),
        summary: chapter.summary.clone(),
        volume_title: volume.title.clone(),
        progress_pct: pct,
        all_complete,
    }
}

/// Highest-scroll incomplete progress first, then the first unstarted chapter,
/// then the first chapter at 100% with `all_complete`.
/// Track-aware Continue selection so Sprint never suggests an ADV chapter.
pub fn select_continue_chapter_for_track(
    curriculum: &Curriculum,
    track: Track,
    progress: &[LessonProgress],
) -> Option<ContinueChoice> {
    let mut chapters: Vec<(&Volume, &Chapter)> = Vec::new();
    for volume in &curriculum.volumes {
        for chapter in track.filtered_chapters(volume) {
            chapters.push((volume, chapter));
        }
    }
    if chapters.is_empty() {
        return None;
    }
    let rows: HashMap<&str, &LessonProgress> = progress
        .iter()
        .map(|row| (row.chapter_slug.as_str(), row))
        .collect();

    let mut best: Option<(&Volume, &Chapter, u32)> = None;
    for &(volume, chapter) in &chapters {
        let Some(row) = rows.get(chapter.slug.as_str()) else {
            continue;
        };
        if row.completed_at.is_some() {
            continue;
        }
        let pct = sanitize_pct(row.scroll_pct);
        if best.is_none_or(|(_, _, best_pct)| pct > best_pct) {
            best = Some((volume, chapter, pct));
        }
    }
    if let Some((volume, chapter, pct)) = best {
        return Some(continue_choice(volume, chapter, pct, false));
    }

    for &(volume, chapter) in &chapters {
        let completed = rows
            .get(chapter.slug.as_str())
            .is_some_and(|row| row.completed_at.is_some());
        if !completed {
            let pct = rows
                .get(chapter.slug.as_str())
                .map(|row| sanitize_pct(row.scroll_pct))
                .unwrap_or(0);
            return Some(continue_choice(volume, chapter, pct, false));
        }
    }

    let (volume, chapter) = chapters[0];
    Some(continue_choice(volume, chapter, 100, true))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackProgress {
    pub completed: usize,
    pub total: usize,
}

impl TrackProgress {
    pub fn percent(self) -> u32 {
        round_percent(self.completed, self.total)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackCombo {
    pub complete: TrackProgress,
    pub sprint: TrackProgress,
    pub sheet_solved: u32,
    pub sheet_total: u32,
}

impl TrackCombo {
    pub fn sheet_percent(self) -> u32 {
        round_percent(self.sheet_solved as usize, self.sheet_total as usize)
    }
}

pub fn track_combo(
    curriculum: &Curriculum,
    progress: &[LessonProgress],
    sheet_solved: u32,
    sheet_total: u32,
) -> TrackCombo {
    let completed: HashSet<&str> = progress
        .iter()
        .filter(|row| row.completed_at.is_some())
        .map(|row| row.chapter_slug.as_str())
        .collect();
    let count_for = |track: Track| {
        let mut stats = TrackProgress {
            completed: 0,
            total: 0,
        };
        for volume in &curriculum.volumes {
            for chapter in track.filtered_chapters(volume) {
                stats.total += 1;
                if completed.contains(chapter.slug.as_str()) {
                    stats.completed += 1;
                }
            }
        }
        stats
    };
    TrackCombo {
        complete: count_for(Track::Complete),
        sprint: count_for(Track::Sprint),
        sheet_solved,
        sheet_total,
    }
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or(0)
}

pub fn due_label(due_at: i64, now: i64) -> String {
    if due_at <= now {
        "Due".to_string()
    } else {
        let days = (due_at - now + 86_399) / 86_400;
        format!("Due in {days}d")
    }
}

impl RustyLeetApp {
    fn synchronize_heatmap_year(&mut self) {
        let today = CivilDate::today_utc();
        if self.heatmap_focus.year != today.year || self.heatmap_focus.selected.year != today.year {
            self.heatmap_focus = HeatmapFocus::new(today.year, today);
        }
    }

    #[allow(dead_code)]
    pub(crate) fn refresh_hub(&mut self, cx: &mut Context<Self>) {
        self.synchronize_heatmap_year();
        cx.notify();
    }

    fn apply_heatmap_key(&mut self, key: HeatmapKey, cx: &mut Context<Self>) {
        self.heatmap_focus.apply_key(key);
        cx.notify();
    }

    pub(crate) fn render_hub(
        &mut self,
        tokens: &ThemeTokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.synchronize_heatmap_year();
        let today = CivilDate::today_utc();
        let year = today.year;
        let progress_rows = self.storage.all_progress().unwrap_or_default();
        let activity = self.storage.activity_in_year(year).unwrap_or_default();
        let heatmap = build_heatmap(year, &activity, today);
        let solved = self.storage.solved_count().unwrap_or(0);
        let combo = track_combo(&self.curriculum, &progress_rows, solved, DSA_SHEET_TOTAL);

        let track_switch = self.render_track_switch(tokens, cx, "hub");
        let header = div()
            .h_flex()
            .flex_wrap()
            .justify_between()
            .items_center()
            .gap(px(16.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .font_family(FONT_DISPLAY)
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(30.))
                            .text_color(rgb(tokens.ink))
                            .child(text!("Study Hub")),
                    )
                    .child(
                        div()
                            .text_size(px(14.))
                            .text_color(rgb(tokens.ink_secondary))
                            .child(text!(
                                "Resume your active chapter, clear today's blind re-solves, and track steady daily progress."
                            )),
                    ),
            )
            .child(div().w(px(224.)).child(track_switch));

        let continue_card = self.render_continue_card(tokens, &progress_rows, cx);
        let queue_card = self
            .render_solve_twice_card(tokens, cx)
            .flex_1()
            .min_w(px(300.));
        let combo_card = render_track_combo_card(&combo, self.track, tokens)
            .flex_1()
            .min_w(px(300.));
        let heatmap_card = self.render_heatmap_card(tokens, &heatmap, &activity, cx);

        div()
            .id("hub-view")
            .size_full()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .p(px(28.))
                    .child(header)
                    .child(continue_card)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(20.))
                            .child(queue_card)
                            .child(combo_card),
                    )
                    .child(heatmap_card),
            )
            .into_any_element()
    }

    fn render_continue_card(
        &mut self,
        tokens: &ThemeTokens,
        progress: &[LessonProgress],
        cx: &mut Context<Self>,
    ) -> Div {
        let ring_color = rgb(tokens.accent_text);
        let card_style = div()
            .flex()
            .flex_col()
            .rounded(px(12.))
            .border_1()
            .border_color(rgb(tokens.line))
            .bg(rgb(tokens.surface))
            .p(px(20.));
        let Some(choice) = select_continue_chapter_for_track(&self.curriculum, self.track, progress)
        else {
            return card_style
                .text_size(px(14.))
                .text_color(rgb(tokens.ink_secondary))
                .child(text!("No chapters available yet."));
        };

        let slug = choice.chapter_slug.clone();
        let kicker = format!(
            "{} · {}",
            if choice.all_complete { "REVIEW" } else { "RESUME" },
            choice.volume_title.to_uppercase()
        );
        let button_label = if choice.all_complete {
            "Review"
        } else {
            "Continue"
        };
        let button_aria = format!("{button_label} {}", choice.title);
        let status = if choice.all_complete {
            "100% complete".to_string()
        } else {
            format!("{}% read", choice.progress_pct)
        };
        let hover_bg = rgb(tokens.accent);
        let hover_border = rgb(tokens.ink);
        let continue_button = div()
            .id("hub-continue")
            .role(Role::Button)
            .aria_label(button_aria)
            .h_flex()
            .items_center()
            .gap(px(8.))
            .h(px(38.))
            .px(px(16.))
            .rounded(px(8.))
            .bg(rgb(tokens.accent))
            .border_1()
            .border_color(rgb(tokens.accent))
            .text_size(px(13.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(0xFFFFFF))
            .tab_index(0)
            .cursor_pointer()
            .hover(move |style| style.bg(hover_bg).border_color(hover_border))
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                this.open_chapter(&slug, cx)
            }))
            .child(text_label("hub-continue-label", button_label))
            .child(
                svg()
                    .path("icons/svg/arrow-right.svg")
                    .size(px(14.))
                    .text_color(rgb(0xFFFFFF)),
            );

        card_style
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(24.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(260.))
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(12.))
                            .text_color(rgb(tokens.accent_text))
                            .mb(px(5.))
                            .child(text_label("hub-continue-kicker", kicker)),
                    )
                    .child(
                        div()
                            .font_family(FONT_DISPLAY)
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(22.))
                            .text_color(rgb(tokens.ink))
                            .child(text_label("hub-continue-title", choice.title)),
                    )
                    .child(
                        div()
                            .mt(px(5.))
                            .mb(px(14.))
                            .text_size(px(14.))
                            .text_color(rgb(tokens.ink_secondary))
                            .child(text_label("hub-continue-summary", choice.summary)),
                    )
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap(px(12.))
                            .child(
                                div().w(px(320.)).max_w(relative(1.0)).child(progress_bar(
                                    "hub-continue-bar",
                                    "Continue chapter reading progress",
                                    choice.progress_pct,
                                    tokens,
                                )),
                            )
                            .child(
                                div()
                                    .font_family(FONT_MONO)
                                    .text_size(px(12.))
                                    .text_color(rgb(tokens.ink_muted))
                                    .whitespace_nowrap()
                                    .child(text_label("hub-continue-pct", status)),
                            ),
                    ),
            )
            .child(continue_button)
    }

    fn render_solve_twice_card(&mut self, tokens: &ThemeTokens, cx: &mut Context<Self>) -> Div {
        let ring_color = rgb(tokens.accent_text);
        let now = unix_now();
        let items = self.storage.active_solve_twice().unwrap_or_default();
        let titles: HashMap<u32, &str> = self
            .sheet
            .iter()
            .map(|problem| (problem.id, problem.title.as_str()))
            .collect();
        let mut body = div().flex().flex_col();

        if items.is_empty() {
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.))
                    .py(px(24.))
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(tokens.ink))
                            .child(text!("No re-solves scheduled yet")),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(rgb(tokens.ink_muted))
                            .child(text!(
                                "Mark a sheet problem solved to start a 3-day blind re-solve."
                            )),
                    ),
            );
        } else {
            for (index, item) in items.iter().enumerate() {
                let title = titles
                    .get(&item.problem_id)
                    .map(|value| (*value).to_string())
                    .unwrap_or_else(|| format!("Problem #{}", item.problem_id));
                let tag = self
                    .sheet
                    .iter()
                    .find(|problem| problem.id == item.problem_id)
                    .and_then(|problem| problem.tags.first())
                    .cloned();
                let subtitle = match tag {
                    Some(tag) => format!("{}-day blind re-solve · {}", item.interval_days, tag),
                    None => format!("{}-day blind re-solve", item.interval_days),
                };
                let due = due_label(item.due_at, now);
                let is_due = item.due_at <= now;
                let (pill_bg, pill_fg) = if is_due {
                    (rgb(tokens.warn).opacity(0.16), rgb(tokens.warn))
                } else {
                    (rgb(tokens.accent).opacity(0.16), rgb(tokens.accent_text))
                };
                let item_id = item.id;
                let done_aria = format!("Mark {title} done");
                let done_bg = rgb(tokens.surface_2);
                let done_border = rgb(tokens.control_border);
                let done_button = div()
                    .id(format!("solve-twice-done-{}", item.id))
                    .role(Role::Button)
                    .aria_label(done_aria)
                    .h_flex()
                    .items_center()
                    .h(px(30.))
                    .px(px(12.))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(rgb(tokens.control_border))
                    .bg(rgb(tokens.surface))
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(tokens.ink_secondary))
                    .tab_index(0)
                    .cursor_pointer()
                    .hover(move |style| style.bg(done_bg).border_color(done_border))
                    .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                        let now = unix_now();
                        if let Err(err) = this.storage.complete_solve_twice(item_id, now) {
                            this.errors
                                .push(format!("failed to complete re-solve {item_id}: {err:#}"));
                        }
                        cx.notify();
                    }))
                    .child(text_label(
                        format!("solve-twice-done-label-{}", item.id),
                        "Done",
                    ));

                let mut row = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .py(px(12.));
                if index > 0 {
                    row = row
                        .border_t_1()
                        .border_color(rgb(tokens.line))
                        .pt(px(12.));
                }
                body = body.child(
                    row.child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(tokens.ink))
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .child(text_label(
                                        format!("solve-twice-title-{}", item.id),
                                        title,
                                    )),
                            )
                            .child(
                                div()
                                    .mt(px(2.))
                                    .text_size(px(12.))
                                    .text_color(rgb(tokens.ink_muted))
                                    .child(text_label(
                                        format!("solve-twice-sub-{}", item.id),
                                        subtitle,
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap(px(10.))
                            .flex_shrink_0()
                            .child(
                                div()
                                    .font_family(FONT_MONO)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_size(px(12.))
                                    .px(px(9.))
                                    .py(px(3.))
                                    .rounded(px(5.))
                                    .bg(pill_bg)
                                    .text_color(pill_fg)
                                    .whitespace_nowrap()
                                    .child(text_label(
                                        format!("solve-twice-due-{}", item.id),
                                        due,
                                    )),
                            )
                            .child(done_button),
                    ),
                );
            }
        }

        let meta = if items.is_empty() {
            "0 active".to_string()
        } else {
            format!("{} active", items.len())
        };
        card(tokens)
            .child(
                div()
                    .h_flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .flex_wrap()
                    .mb(px(8.))
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap(px(7.))
                            .child(
                                svg()
                                    .path("icons/svg/repeat-twice.svg")
                                    .size(px(16.))
                                    .text_color(rgb(tokens.ink_secondary)),
                            )
                            .child(
                                div()
                                    .font_family(FONT_DISPLAY)
                                    .font_weight(FontWeight::BOLD)
                                    .text_size(px(17.))
                                    .text_color(rgb(tokens.ink))
                                    .child(text!("Solve Twice queue")),
                            ),
                    )
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .text_size(px(12.))
                            .text_color(rgb(tokens.ink_muted))
                            .child(text_label("solve-twice-meta", meta)),
                    ),
            )
            .child(body)
    }

    fn render_heatmap_card(
        &self,
        tokens: &ThemeTokens,
        heatmap: &HeatmapMonthwise,
        activity: &BTreeMap<CivilDate, u32>,
        cx: &mut Context<Self>,
    ) -> Div {
        let focus = self.heatmap_focus;
        let ring_color = rgb(tokens.accent_text);
        let readout = focus.label(activity);
        let stats = format!(
            "{} sessions · {} active days · {} max streak",
            heatmap.total_sessions, heatmap.active_days, heatmap.max_streak
        );
        let stats_a11y = stats.clone();

        let mut months_row = div()
            .id("heatmap-months")
            .role(Role::Group)
            .aria_label(
                "12-month practice activity heatmap grouped by month. Use arrow keys to inspect individual days.",
            )
            .key_context(CONTEXT_HEATMAP)
            .track_focus(&self.heatmap_focus_handle)
            .tab_index(0)
            .rounded(px(8.))
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                let key = match event.keystroke.key.as_str() {
                    "up" => HeatmapKey::Up,
                    "down" => HeatmapKey::Down,
                    "left" => HeatmapKey::Left,
                    "right" => HeatmapKey::Right,
                    _ => return,
                };
                this.apply_heatmap_key(key, cx);
            }))
            .on_action(cx.listener(|this, _: &HeatmapUp, _window, cx| {
                this.apply_heatmap_key(HeatmapKey::Up, cx)
            }))
            .on_action(cx.listener(|this, _: &HeatmapDown, _window, cx| {
                this.apply_heatmap_key(HeatmapKey::Down, cx)
            }))
            .on_action(cx.listener(|this, _: &HeatmapLeft, _window, cx| {
                this.apply_heatmap_key(HeatmapKey::Left, cx)
            }))
            .on_action(cx.listener(|this, _: &HeatmapRight, _window, cx| {
                this.apply_heatmap_key(HeatmapKey::Right, cx)
            }))
            .h_flex()
            .items_start()
            .gap(px(HEATMAP_MONTH_GAP_PX));

        for month in &heatmap.months {
            let mut grid = div().flex().flex_col().gap(px(HEATMAP_GAP_PX));
            for weekday in 0..7 {
                let mut row = div().h_flex().gap(px(HEATMAP_GAP_PX));
                for week in &month.weeks {
                    match week[weekday] {
                        Some(day) => row = row.child(heatmap_day_cell(day, tokens, focus, cx)),
                        None => {
                            row = row.child(
                                div()
                                    .w(px(HEATMAP_CELL_PX))
                                    .h(px(HEATMAP_CELL_PX))
                                    .flex_shrink_0(),
                            );
                        }
                    }
                }
                grid = grid.child(row);
            }
            months_row = months_row.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .flex_shrink_0()
                    .child(grid)
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .text_size(px(12.))
                            .text_color(rgb(tokens.ink_muted))
                            .child(text_label(
                                format!("heatmap-month-{}", month.month),
                                month.label,
                            )),
                    ),
            );
        }

        let mut legend = div()
            .h_flex()
            .items_center()
            .gap(px(4.))
            .text_size(px(12.))
            .text_color(rgb(tokens.ink_muted))
            .child(text!("Less"));
        for color in tokens.heatmap {
            legend = legend.child(
                div()
                    .w(px(HEATMAP_CELL_PX))
                    .h(px(HEATMAP_CELL_PX))
                    .rounded(px(HEATMAP_RADIUS_PX))
                    .bg(rgb(color)),
            );
        }
        legend = legend.child(text!("More"));

        card(tokens)
            .child(
                div()
                    .h_flex()
                    .items_center()
                    .justify_between()
                    .flex_wrap()
                    .gap(px(12.))
                    .mb(px(12.))
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap(px(7.))
                            .child(
                                svg()
                                    .path("icons/svg/flame-streak.svg")
                                    .size(px(16.))
                                    .text_color(rgb(tokens.ink_secondary)),
                            )
                            .child(
                                div()
                                    .font_family(FONT_DISPLAY)
                                    .font_weight(FontWeight::BOLD)
                                    .text_size(px(17.))
                                    .text_color(rgb(tokens.ink))
                                    .child(text!("Practice streak")),
                            ),
                    )
                    .child(
                        div()
                            .id("heatmap-stats")
                            .aria_label(stats_a11y)
                            .text_size(px(13.))
                            .text_color(rgb(tokens.ink_secondary))
                            .child(text_label("heatmap-stats-text", stats)),
                    ),
            )
            .child(
                div()
                    .id("heatmap-scroll")
                    .w_full()
                    .overflow_x_scroll()
                    .pb(px(4.))
                    .child(months_row),
            )
            .child(
                div()
                    .h_flex()
                    .items_center()
                    .justify_between()
                    .flex_wrap()
                    .gap(px(12.))
                    .mt(px(10.))
                    .child(
                        div()
                            .id("heatmap-status")
                            .role(Role::Status)
                            .aria_label(readout.clone())
                            .text_size(px(13.))
                            .text_color(rgb(tokens.ink_secondary))
                            .child(text_label("heatmap-status-text", readout)),
                    )
                    .child(legend),
            )
    }
}

pub(crate) fn card(tokens: &ThemeTokens) -> Div {
    div()
        .flex()
        .flex_col()
        .rounded(px(12.))
        .border_1()
        .border_color(rgb(tokens.line))
        .bg(rgb(tokens.surface))
        .p(px(20.))
}

pub(crate) fn progress_bar(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    pct: u32,
    tokens: &ThemeTokens,
) -> impl IntoElement {
    let pct = pct.min(100);
    div()
        .id(id)
        .role(Role::ProgressIndicator)
        .aria_label(label)
        .aria_numeric_value(f64::from(pct))
        .aria_min_numeric_value(0.0)
        .aria_max_numeric_value(100.0)
        .w_full()
        .h(px(8.))
        .rounded(px(4.))
        .bg(rgb(tokens.surface_2))
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(pct as f32 / 100.0))
                .rounded(px(4.))
                .bg(rgb(tokens.accent)),
        )
}

fn combo_item(
    label: &'static str,
    id_suffix: &'static str,
    stats: TrackProgress,
    pct: u32,
    tokens: &ThemeTokens,
) -> Div {
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .h_flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .mb(px(6.))
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(tokens.ink))
                        .child(text_label(format!("{id_suffix}-label"), label)),
                )
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(12.))
                        .text_color(rgb(tokens.ink_muted))
                        .whitespace_nowrap()
                        .child(text_label(
                            format!("{id_suffix}-count"),
                            format!("{} / {} · {pct}%", stats.completed, stats.total),
                        )),
                ),
        )
        .child(progress_bar(
            match id_suffix {
                "combo-complete" => "combo-complete-bar",
                "combo-sprint" => "combo-sprint-bar",
                _ => "combo-sheet-bar",
            },
            format!("{label} progress"),
            pct,
            tokens,
        ))
}

fn render_track_combo_card(combo: &TrackCombo, track: Track, tokens: &ThemeTokens) -> Div {
    let track_label = match track {
        Track::Complete => "Complete",
        Track::Sprint => "Placement Sprint",
    };
    let sheet_stats = TrackProgress {
        completed: combo.sheet_solved as usize,
        total: combo.sheet_total as usize,
    };
    card(tokens)
        .child(
            div()
                .h_flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .mb(px(14.))
                .child(
                    div()
                        .font_family(FONT_DISPLAY)
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(17.))
                        .text_color(rgb(tokens.ink))
                        .child(text!("Track combo")),
                )
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(12.))
                        .text_color(rgb(tokens.ink_muted))
                        .child(text_label(
                            "combo-track-badge",
                            match track {
                                Track::Complete => "Complete",
                                Track::Sprint => "Placement Sprint",
                            },
                        )),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(combo_item(
                    "Complete Course",
                    "combo-complete",
                    combo.complete,
                    combo.complete.percent(),
                    tokens,
                ))
                .child(combo_item(
                    "Placement Sprint",
                    "combo-sprint",
                    combo.sprint,
                    combo.sprint.percent(),
                    tokens,
                ))
                .child(combo_item(
                    "DSA Sheet",
                    "combo-sheet",
                    sheet_stats,
                    combo.sheet_percent(),
                    tokens,
                )),
        )
        .when(track == Track::Sprint, |el| {
            el.child(
                div()
                    .mt(px(10.))
                    .text_size(px(12.))
                    .text_color(rgb(tokens.ink_muted))
                    .child(text_label("combo-track-note", format!("Active track: {track_label}"))),
            )
        })
}

fn heatmap_day_cell(
    day: HeatmapDay,
    tokens: &ThemeTokens,
    focus: HeatmapFocus,
    cx: &mut Context<RustyLeetApp>,
) -> impl IntoElement {
    let selected = day.date == focus.selected;
    let bg = rgb(tokens.heatmap[usize::from(day.intensity.min(4))]);
    let hover_border = rgb(tokens.control_border);
    let selected_hover = rgb(tokens.accent_text);
    let ring_color = rgb(tokens.accent_text);
    let mut cell = div()
        .id(format!(
            "heatmap-day-{}-{}-{}",
            day.date.year, day.date.month, day.date.day
        ))
        .role(Role::Button)
        .aria_label(day_label(&day))
        .aria_selected(selected)
        .tab_index(if selected { 0 } else { -1 })
        .w(px(HEATMAP_CELL_PX))
        .h(px(HEATMAP_CELL_PX))
        .flex_shrink_0()
        .rounded(px(HEATMAP_RADIUS_PX))
        .bg(bg)
        .border_1()
        .border_color(bg)
        .cursor_pointer()
        .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.heatmap_focus.selected = day.date;
            window.focus(&this.heatmap_focus_handle, cx);
            cx.notify();
        }));
    if selected {
        cell = cell
            .border_2()
            .border_color(rgb(tokens.ink))
            .hover(move |style| style.border_color(selected_hover));
    } else {
        cell = cell.hover(move |style| style.border_color(hover_border));
    }
    cell
}

#[cfg(test)]
mod tests {
    use super::*;
    use dsa_core::curriculum::{Chapter, Curriculum, Track, Volume};
    use dsa_storage::date::CivilDate;
    use dsa_storage::heatmap::{HeatmapDay, build_heatmap, day_label, intensity_for};
    use dsa_storage::repo::LessonProgress;
    use std::collections::BTreeMap;

    fn day(year: i32, month: u8, day: u8) -> CivilDate {
        CivilDate::new(year, month, day).unwrap()
    }

    fn chapter(slug: &str, title: &str, advanced: bool) -> Chapter {
        Chapter {
            slug: slug.to_string(),
            title: title.to_string(),
            summary: format!("Summary for {title}"),
            est_minutes: 20,
            advanced,
            snippet_dir: format!("snippets/{slug}"),
        }
    }

    fn curriculum() -> Curriculum {
        Curriculum {
            volumes: vec![
                Volume {
                    number: 0,
                    slug: "basics".to_string(),
                    title: "Basics".to_string(),
                    summary: "Basics volume".to_string(),
                    chapters: vec![
                        chapter("basics/a", "Chapter A", false),
                        chapter("basics/b", "Chapter B", true),
                    ],
                },
                Volume {
                    number: 1,
                    slug: "sorting".to_string(),
                    title: "Sorting".to_string(),
                    summary: "Sorting volume".to_string(),
                    chapters: vec![chapter("sorting/merge", "Merge Sort", false)],
                },
            ],
            topics: Vec::new(),
        }
    }

    fn progress(slug: &str, pct: f32, completed: bool) -> LessonProgress {
        LessonProgress {
            chapter_slug: slug.to_string(),
            scroll_pct: pct,
            completed_at: completed.then_some(1_700_000_000),
            last_section_id: None,
        }
    }

    #[test]
    fn heatmap_focus_arrows_stay_in_year() {
        let mut focus = HeatmapFocus::new(2026, day(2026, 12, 31));
        assert_eq!(focus.apply_key(HeatmapKey::Right), day(2026, 12, 31));
        assert_eq!(focus.selected, day(2026, 12, 31));

        let mut focus = HeatmapFocus::new(2026, day(2026, 1, 1));
        assert_eq!(focus.apply_key(HeatmapKey::Left), day(2026, 1, 1));
        assert_eq!(focus.apply_key(HeatmapKey::Up), day(2026, 1, 1));

        let mut focus = HeatmapFocus::new(2023, day(2023, 2, 28));
        assert_eq!(focus.apply_key(HeatmapKey::Down), day(2023, 3, 1));

        let mut focus = HeatmapFocus::new(2024, day(2024, 2, 28));
        assert_eq!(focus.apply_key(HeatmapKey::Down), day(2024, 2, 29));
    }

    #[test]
    fn focus_defaults_to_today_or_dec31() {
        let today = day(2026, 7, 4);
        let focus = HeatmapFocus::new(2026, today);
        assert_eq!(focus.selected, today);
        assert_eq!(focus.year, 2026);

        let other_year = HeatmapFocus::new(2025, today);
        assert_eq!(other_year.selected, day(2025, 12, 31));
        assert_eq!(other_year.year, 2025);
    }

    #[test]
    fn day_label_readout_matches() {
        let focus = HeatmapFocus::new(2026, day(2026, 3, 9));
        let mut activity = BTreeMap::new();
        activity.insert(day(2026, 3, 9), 4u32);
        let expected = day_label(&HeatmapDay {
            date: day(2026, 3, 9),
            count: 4,
            intensity: intensity_for(4),
        });
        assert_eq!(focus.label(&activity), expected);
        assert_eq!(focus.label(&activity), "Mar 9, 2026: 4 sessions");

        let empty = BTreeMap::new();
        assert_eq!(focus.label(&empty), "Mar 9, 2026: no sessions");
    }

    #[test]
    fn heatmap_layout_constants_match_spec() {
        assert_eq!(HEATMAP_CELL_PX, 11.0);
        assert_eq!(HEATMAP_GAP_PX, 3.0);
        assert_eq!(HEATMAP_RADIUS_PX, 2.5);
        assert_eq!(HEATMAP_MONTH_GAP_PX, 10.0);
    }

    #[test]
    fn heatmap_empty_activity_builds_zero_stats() {
        let today = day(2026, 12, 30);
        let hm = build_heatmap(2026, &BTreeMap::new(), today);
        let focus = HeatmapFocus::new(2026, today);
        assert_eq!(hm.months.len(), 12);
        assert_eq!(hm.total_sessions, 0);
        assert_eq!(hm.active_days, 0);
        assert_eq!(hm.max_streak, 0);
        assert_eq!(focus.label(&BTreeMap::new()), "Dec 30, 2026: no sessions");
    }

    #[test]
    fn continue_prefers_highest_incomplete_progress() {
        let c = curriculum();
        let rows = vec![
            progress("basics/a", 10.0, false),
            progress("basics/b", 65.0, false),
            progress("sorting/merge", 30.0, false),
        ];
        let choice = select_continue_chapter_for_track(&c, Track::Complete, &rows).unwrap();
        assert_eq!(choice.chapter_slug, "basics/b");
        assert_eq!(choice.title, "Chapter B");
        assert_eq!(choice.progress_pct, 65);
        assert!(!choice.all_complete);
    }

    #[test]
    fn continue_falls_back_to_first_unstarted_then_review() {
        let c = curriculum();
        let rows = vec![progress("basics/a", 100.0, true)];
        let choice = select_continue_chapter_for_track(&c, Track::Complete, &rows).unwrap();
        assert_eq!(choice.chapter_slug, "basics/b");
        assert_eq!(choice.progress_pct, 0);
        assert!(!choice.all_complete);

        let all = vec![
            progress("basics/a", 100.0, true),
            progress("basics/b", 100.0, true),
            progress("sorting/merge", 100.0, true),
        ];
        let choice = select_continue_chapter_for_track(&c, Track::Complete, &all).unwrap();
        assert_eq!(choice.chapter_slug, "basics/a");
        assert_eq!(choice.progress_pct, 100);
        assert!(choice.all_complete);
    }

    #[test]
    fn continue_for_track_skips_advanced_chapters_in_sprint() {
        let c = curriculum();
        let rows = vec![
            progress("basics/a", 10.0, false),
            progress("basics/b", 65.0, false),
        ];
        assert_eq!(
            select_continue_chapter_for_track(&c, Track::Complete, &rows)
                .unwrap()
                .chapter_slug,
            "basics/b"
        );
        assert_eq!(
            select_continue_chapter_for_track(&c, Track::Sprint, &rows)
                .unwrap()
                .chapter_slug,
            "basics/a"
        );
        let done = vec![
            progress("basics/a", 100.0, true),
            progress("basics/b", 65.0, false),
        ];
        assert_eq!(
            select_continue_chapter_for_track(&c, Track::Complete, &done)
                .unwrap()
                .chapter_slug,
            "basics/b"
        );
        assert_eq!(
            select_continue_chapter_for_track(&c, Track::Sprint, &done)
                .unwrap()
                .chapter_slug,
            "sorting/merge"
        );
    }

    #[test]
    fn track_combo_counts_complete_sprint_and_sheet() {
        let c = curriculum();
        let rows = vec![progress("basics/a", 100.0, true)];
        let combo = track_combo(&c, &rows, 2, DSA_SHEET_TOTAL);
        assert_eq!(combo.complete.completed, 1);
        assert_eq!(combo.complete.total, 3);
        assert_eq!(combo.complete.percent(), 33);
        assert_eq!(combo.sprint.completed, 1);
        assert_eq!(combo.sprint.total, 2);
        assert_eq!(combo.sprint.percent(), 50);
        assert_eq!(combo.sheet_solved, 2);
        assert_eq!(combo.sheet_total, 520);
        assert_eq!(combo.sheet_percent(), 0);

        let done = vec![
            progress("basics/a", 100.0, true),
            progress("basics/b", 100.0, true),
            progress("sorting/merge", 100.0, true),
        ];
        let combo = track_combo(&c, &done, 0, DSA_SHEET_TOTAL);
        assert_eq!(combo.complete.percent(), 100);
        assert_eq!(combo.sprint.percent(), 100);

        let empty = track_combo(&c, &[], 0, DSA_SHEET_TOTAL);
        assert_eq!(empty.complete.percent(), 0);
        assert_eq!(empty.sprint.percent(), 0);

        let sprint = Track::Sprint;
        assert_eq!(sprint.chapter_count(&c), 2);
    }

    #[test]
    fn due_label_reports_due_and_remaining_days() {
        let now = 1_000_000;
        assert_eq!(due_label(now, now), "Due");
        assert_eq!(due_label(now - 5, now), "Due");
        assert_eq!(due_label(now + 1, now), "Due in 1d");
        assert_eq!(due_label(now + 86_400, now), "Due in 1d");
        assert_eq!(due_label(now + 86_401, now), "Due in 2d");
    }
}
