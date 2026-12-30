//! DSA Sheet: searchable 520-problem table with filters and solved tracking.

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Context as _;
use dsa_core::sheet::{Difficulty, Platform, SheetProblem};
use dsa_storage::date::CivilDate;
use dsa_storage::repo::Storage;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, Entity, FontWeight, Role, Toggled, WeakEntity,
    Window, div, px, relative, rgb, svg, uniform_list,
};

use crate::shell::{RustyLeetApp, text_label};
use crate::state::{SheetFilter, filter_sheet};
use crate::theme::{FONT_DISPLAY, FONT_MONO, ThemeTokens, focus_ring};
use crate::views::hub::{DSA_SHEET_TOTAL, card};

const CHECK_COL_W: f32 = 44.0;
const DIFFICULTY_COL_W: f32 = 88.0;
const PLATFORM_COL_W: f32 = 200.0;
const LINK_COL_W: f32 = 112.0;
const ROW_H: f32 = 68.0;
const TAG_CHIP_LIMIT: usize = 12;

pub fn platform_label(platform: Platform) -> &'static str {
    match platform {
        Platform::LeetCode => "LeetCode",
        Platform::GeeksforGeeks => "GeeksforGeeks",
        Platform::Code360 => "Code360",
        Platform::NeetCode => "NeetCode",
    }
}

pub fn display_url(problem: &SheetProblem) -> &str {
    &problem.primary_link.url
}

pub fn free_badge(problem: &SheetProblem) -> Option<&'static str> {
    problem.is_premium_redirect.then_some("Premium → free")
}

/// Toggles the solved flag for one sheet problem and keeps Solve Twice in sync.
pub fn toggle_solved(
    storage: &Storage,
    problem: &SheetProblem,
    now: i64,
    today: CivilDate,
) -> anyhow::Result<()> {
    let statuses = storage
        .sheet_statuses()
        .context("reading sheet statuses")?;
    let currently_solved = statuses
        .get(&problem.id)
        .map(|status| status.solved)
        .unwrap_or(false);
    if currently_solved {
        storage.set_sheet_solved(problem.id, false, now)?;
    } else {
        storage.set_sheet_solved(problem.id, true, now)?;
        storage.schedule_solve_twice(problem.id, now)?;
        storage.record_activity(today)?;
    }
    Ok(())
}

/// Tag chips for the current query/difficulty/volume, most frequent first.
pub fn available_tags(problems: &[SheetProblem], filter: &SheetFilter) -> Vec<String> {
    let base = SheetFilter {
        tag: None,
        ..filter.clone()
    };
    let matching = filter_sheet(problems, &base);
    let mut counts: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for problem in matching {
        for tag in &problem.tags {
            let trimmed = tag.trim();
            if trimmed.is_empty() {
                continue;
            }
            let key = trimmed.to_lowercase();
            counts
                .entry(key)
                .and_modify(|(count, _)| *count += 1)
                .or_insert((1, trimmed.to_string()));
        }
    }
    let mut tags: Vec<(usize, String)> = counts.into_values().collect();
    tags.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
    });
    tags.into_iter()
        .take(TAG_CHIP_LIMIT)
        .map(|(_, display)| display)
        .collect()
}

fn difficulty_label(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Easy => "Easy",
        Difficulty::Medium => "Medium",
        Difficulty::Hard => "Hard",
    }
}

fn difficulty_color(difficulty: Difficulty, tokens: &ThemeTokens) -> u32 {
    match difficulty {
        Difficulty::Easy => tokens.success,
        Difficulty::Medium => tokens.warn,
        Difficulty::Hard => tokens.danger,
    }
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

impl RustyLeetApp {
    pub(crate) fn ensure_sheet_input(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if let Some(input) = &self.sheet_search {
            return input.clone();
        }
        let initial = self.sheet_filter.query.clone();
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Search problems, tags, chapters...")
                .default_value(initial)
        });
        let subscription =
            cx.subscribe_in(&input, window, |this, input, event: &InputEvent, _window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sheet_filter.query = input.read(cx).value().to_string();
                    cx.notify();
                }
            });
        self._subscriptions.push(subscription);
        self.sheet_search = Some(input.clone());
        input
    }

    fn toggle_sheet_problem(&mut self, problem: &SheetProblem, cx: &mut Context<Self>) {
        let now = unix_now();
        let today = CivilDate::today_utc();
        match toggle_solved(&self.storage, problem, now, today) {
            Ok(()) => cx.notify(),
            Err(err) => {
                self.errors
                    .push(format!("failed to update problem {}: {err:#}", problem.id));
                cx.notify();
            }
        }
    }

    fn open_sheet_url(&mut self, url: &str, cx: &mut Context<Self>) {
        if let Err(err) = open::that(url) {
            self.errors.push(format!("failed to open {url}: {err}"));
            cx.notify();
        }
    }

    pub(crate) fn render_sheet(
        &mut self,
        tokens: &ThemeTokens,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let input_state = self.ensure_sheet_input(window, cx);
        let ring_color = rgb(tokens.accent_text);
        let filter = self.sheet_filter.clone();
        let visible = filter_sheet(&self.sheet, &filter);
        let tags = available_tags(&self.sheet, &filter);
        let solved_by_id: HashMap<u32, bool> = self
            .storage
            .sheet_statuses()
            .unwrap_or_default()
            .into_iter()
            .map(|(id, status)| (id, status.solved))
            .collect();
        let total = DSA_SHEET_TOTAL;
        let has_active_filters = !filter.query.trim().is_empty()
            || filter.difficulty.is_some()
            || filter.tag.is_some()
            || filter.volume.is_some();

        let search = Input::new(&input_state)
            .aria_label("Search DSA Sheet problems")
            .prefix(
                svg()
                    .path("icons/svg/search.svg")
                    .size(px(15.))
                    .text_color(rgb(tokens.ink_muted)),
            )
            .w(px(340.))
            .max_w(relative(1.0))
            .h(px(38.))
            .rounded(px(8.))
            .bg(rgb(tokens.surface))
            .text_size(px(13.))
            .text_color(rgb(tokens.ink));

        let header = div()
            .h_flex()
            .items_end()
            .justify_between()
            .flex_wrap()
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
                            .child(text_label(
                                "sheet-title",
                                format!("DSA Sheet — {total} Problems"),
                            )),
                    )
                    .child(
                        div()
                            .max_w(px(720.))
                            .text_size(px(14.))
                            .text_color(rgb(tokens.ink_secondary))
                            .child(text_label(
                                "sheet-subtitle",
                                format!(
                                    "Search, filter, and track progress across {total} problems. v1 links only to free platforms — LeetCode Premium problems automatically route to a free Code360, NeetCode, or GeeksforGeeks equivalent."
                                ),
                            )),
                    ),
            )
            .child(search);

        let mut pills = div()
            .id("sheet-difficulty-pills")
            .h_flex()
            .items_center()
            .gap(px(6.))
            .role(Role::TabList)
            .aria_label("Filter by difficulty");
        for (value, label) in [
            (None, "All"),
            (Some(Difficulty::Easy), "Easy"),
            (Some(Difficulty::Medium), "Medium"),
            (Some(Difficulty::Hard), "Hard"),
        ] {
            let active = filter.difficulty == value;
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
            let border = if active {
                rgb(tokens.accent)
            } else {
                rgb(tokens.control_border)
            };
            let hover_bg = if active {
                rgb(tokens.accent)
            } else {
                rgb(tokens.surface_2)
            };
            let hover_border = if active {
                rgb(tokens.ink)
            } else {
                rgb(tokens.ink_secondary)
            };
            pills = pills.child(
                div()
                    .id(format!("sheet-difficulty-{}", label.to_lowercase()))
                    .role(Role::Tab)
                    .aria_label(format!("Filter difficulty: {label}"))
                    .aria_selected(active)
                    .h_flex()
                    .items_center()
                    .h(px(30.))
                    .px(px(12.))
                    .rounded(px(8.))
                    .bg(bg)
                    .border_1()
                    .border_color(border)
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .tab_index(0)
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover_bg).border_color(hover_border))
                    .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                        this.sheet_filter.difficulty = value;
                        cx.notify();
                    }))
                    .child(text_label(
                        format!("sheet-difficulty-label-{}", label.to_lowercase()),
                        label,
                    )),
            );
        }

        let count_label = div()
            .font_family(FONT_MONO)
            .text_size(px(12.))
            .text_color(rgb(tokens.ink_muted))
            .child(text_label(
                "sheet-count",
                format!("Showing {} of {total}", visible.len()),
            ));

        let filter_top = div()
            .h_flex()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap(px(10.))
            .child(pills)
            .child(count_label);

        let mut filters = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(filter_top);

        if !tags.is_empty() {
            let mut tag_row = div()
                .h_flex()
                .items_center()
                .flex_wrap()
                .gap(px(6.))
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(12.))
                        .text_color(rgb(tokens.ink_muted))
                        .child(text_label("sheet-tags-label", "Tags")),
                );
            for (index, tag) in tags.iter().enumerate() {
                let active = filter
                    .tag
                    .as_deref()
                    .is_some_and(|current| current.eq_ignore_ascii_case(tag));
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
                let border = if active {
                    rgb(tokens.accent)
                } else {
                    rgb(tokens.control_border)
                };
                let hover_bg = if active {
                    rgb(tokens.accent)
                } else {
                    rgb(tokens.surface_2)
                };
                let hover_border = if active {
                    rgb(tokens.ink)
                } else {
                    rgb(tokens.ink_secondary)
                };
                let value = tag.clone();
                tag_row = tag_row.child(
                    div()
                        .id(format!("sheet-tag-chip-{index}"))
                        .role(Role::Button)
                        .aria_label(format!("Filter tag {tag}"))
                        .aria_selected(active)
                        .h_flex()
                        .items_center()
                        .h(px(26.))
                        .px(px(9.))
                        .rounded(px(6.))
                        .bg(bg)
                        .border_1()
                        .border_color(border)
                        .text_size(px(12.))
                        .text_color(fg)
                        .tab_index(0)
                        .cursor_pointer()
                        .hover(move |style| style.bg(hover_bg).border_color(hover_border))
                        .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                            if active {
                                this.sheet_filter.tag = None;
                            } else {
                                this.sheet_filter.tag = Some(value.clone());
                            }
                            cx.notify();
                        }))
                        .child(text_label(format!("sheet-tag-chip-label-{index}"), tag.clone())),
                );
            }
            filters = filters.child(tag_row);
        }

        if has_active_filters {
            let mut active_row = div().h_flex().items_center().flex_wrap().gap(px(6.));
            if let Some(volume) = filter.volume.clone() {
                let hover_bg = rgb(tokens.surface_2);
                let hover_border = rgb(tokens.ink_secondary);
                active_row = active_row.child(
                    div()
                        .id("sheet-active-volume")
                        .role(Role::Button)
                        .aria_label("Clear volume filter")
                        .h_flex()
                        .items_center()
                        .gap(px(6.))
                        .h(px(28.))
                        .px(px(10.))
                        .rounded(px(6.))
                        .bg(rgb(tokens.surface_2))
                        .border_1()
                        .border_color(rgb(tokens.control_border))
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(tokens.ink_secondary))
                        .tab_index(0)
                        .cursor_pointer()
                        .hover(move |style| style.bg(hover_bg).border_color(hover_border))
                        .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                        .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                            this.sheet_filter.volume = None;
                            cx.notify();
                        }))
                        .child(text_label(
                            "sheet-active-volume-label",
                            format!("Volume: {volume}"),
                        ))
                        .child(text_label("sheet-active-volume-clear", "×")),
                );
            }
            if let Some(tag) = filter.tag.clone() {
                let hover_bg = rgb(tokens.surface_2);
                let hover_border = rgb(tokens.ink_secondary);
                active_row = active_row.child(
                    div()
                        .id("sheet-active-tag")
                        .role(Role::Button)
                        .aria_label("Clear tag filter")
                        .h_flex()
                        .items_center()
                        .gap(px(6.))
                        .h(px(28.))
                        .px(px(10.))
                        .rounded(px(6.))
                        .bg(rgb(tokens.surface_2))
                        .border_1()
                        .border_color(rgb(tokens.control_border))
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(tokens.ink_secondary))
                        .tab_index(0)
                        .cursor_pointer()
                        .hover(move |style| style.bg(hover_bg).border_color(hover_border))
                        .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                        .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                            this.sheet_filter.tag = None;
                            cx.notify();
                        }))
                        .child(text_label("sheet-active-tag-label", format!("Tag: {tag}")))
                        .child(text_label("sheet-active-tag-clear", "×")),
                );
            }
            active_row = active_row.child(clear_filters_button(
                tokens,
                input_state.clone(),
                "bar",
                cx,
            ));
            filters = filters.child(active_row);
        }

        let content = if visible.is_empty() {
            render_empty_state(tokens, input_state.clone(), cx)
        } else {
            let table_header = div()
                .h_flex()
                .items_center()
                .gap(px(8.))
                .h(px(38.))
                .px(px(12.))
                .border_b_1()
                .border_color(rgb(tokens.line))
                .bg(rgb(tokens.surface_2))
                .child(column_header(tokens, "Done", CHECK_COL_W, false))
                .child(column_header(tokens, "Problem", 0.0, true))
                .child(column_header(tokens, "Difficulty", DIFFICULTY_COL_W, false))
                .child(column_header(tokens, "Platform", PLATFORM_COL_W, false))
                .child(column_header(tokens, "Link", LINK_COL_W, false));

            let row_problems: Rc<Vec<SheetProblem>> =
                Rc::new(visible.into_iter().cloned().collect());
            let row_solved: Rc<HashMap<u32, bool>> = Rc::new(solved_by_id);
            let row_tokens = tokens.clone();
            let weak = cx.entity().downgrade();
            let rows = uniform_list(
                "sheet-table-rows",
                row_problems.len(),
                move |range, _window, _cx| {
                    range
                        .map(|index| {
                            let problem = &row_problems[index];
                            let solved = row_solved.get(&problem.id).copied().unwrap_or(false);
                            render_sheet_row(&row_tokens, problem, solved, &weak)
                        })
                        .collect::<Vec<Div>>()
                },
            )
            .flex_1()
            .min_h(px(0.))
            .w_full();

            div()
                .flex_1()
                .min_h(px(0.))
                .flex()
                .flex_col()
                .rounded(px(12.))
                .border_1()
                .border_color(rgb(tokens.line))
                .bg(rgb(tokens.surface))
                .overflow_hidden()
                .child(table_header)
                .child(rows)
        };

        div()
            .id("sheet-view")
            .size_full()
            .flex()
            .flex_col()
            .gap(px(14.))
            .p(px(28.))
            .child(header)
            .child(filters)
            .child(content)
            .into_any_element()
    }
}

fn column_header(
    tokens: &ThemeTokens,
    label: &'static str,
    width: f32,
    flex: bool,
) -> Div {
    let mut cell = div()
        .font_family(FONT_MONO)
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(tokens.ink_muted))
        .child(text_label(
            format!("sheet-col-{}", label.to_lowercase()),
            label,
        ));
    if flex {
        cell = cell.flex_1().min_w(px(0.));
    } else {
        cell = cell.w(px(width));
    }
    cell
}

fn clear_filters_button(
    tokens: &ThemeTokens,
    input: Entity<InputState>,
    suffix: &'static str,
    cx: &mut Context<RustyLeetApp>,
) -> AnyElement {
    let hover_bg = rgb(tokens.surface);
    let hover_border = rgb(tokens.ink_secondary);
    let ring_color = rgb(tokens.accent_text);
    div()
        .id(format!("sheet-clear-filters-{suffix}"))
        .role(Role::Button)
        .aria_label("Clear filters")
        .h_flex()
        .justify_center()
        .items_center()
        .h(px(30.))
        .px(px(12.))
        .rounded(px(8.))
        .bg(rgb(tokens.surface_2))
        .border_1()
        .border_color(rgb(tokens.control_border))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(tokens.ink_secondary))
        .tab_index(0)
        .cursor_pointer()
        .hover(move |style| style.bg(hover_bg).border_color(hover_border))
        .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.sheet_filter = SheetFilter::default();
            input.update(cx, |state, cx| state.set_value("", window, cx));
            cx.notify();
        }))
        .child(text_label(
            format!("sheet-clear-filters-label-{suffix}"),
            "Clear filters",
        ))
        .into_any_element()
}

fn render_empty_state(
    tokens: &ThemeTokens,
    input: Entity<InputState>,
    cx: &mut Context<RustyLeetApp>,
) -> Div {
    card(tokens)
        .flex_1()
        .min_h(px(0.))
        .items_center()
        .justify_center()
        .gap(px(10.))
        .py(px(48.))
        .px(px(24.))
        .child(
            div()
                .font_family(FONT_DISPLAY)
                .font_weight(FontWeight::BOLD)
                .text_size(px(18.))
                .text_color(rgb(tokens.ink))
                .child(text_label(
                    "sheet-empty-title",
                    "No problems match your filters",
                )),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(tokens.ink_muted))
                .child(text_label(
                    "sheet-empty-subtitle",
                    "Try a broader search or clear one of the active filters.",
                )),
        )
        .child(clear_filters_button(tokens, input, "empty", cx))
}

fn render_sheet_row(
    tokens: &ThemeTokens,
    problem: &SheetProblem,
    solved: bool,
    weak: &WeakEntity<RustyLeetApp>,
) -> Div {
    let checkbox_hover_bg = rgb(tokens.surface_2);
    let ring_color = rgb(tokens.accent_text);
    let toggle_weak = weak.clone();
    let toggle_problem = problem.clone();
    let checkbox = div()
        .id(format!("sheet-check-{}", problem.id))
        .role(Role::CheckBox)
        .aria_label(format!("Mark {} solved", problem.title))
        .aria_toggled(if solved {
            Toggled::True
        } else {
            Toggled::False
        })
        .w(px(32.))
        .h(px(32.))
        .h_flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .tab_index(0)
        .cursor_pointer()
        .hover(move |style| style.bg(checkbox_hover_bg))
        .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
        .on_click(move |_: &ClickEvent, _window: &mut Window, cx: &mut App| {
            let _ = toggle_weak.update(cx, |this, cx| {
                this.toggle_sheet_problem(&toggle_problem, cx);
            });
        })
        .child(
            div()
                .w(px(16.))
                .h(px(16.))
                .rounded(px(3.))
                .border_1()
                .border_color(rgb(if solved {
                    tokens.accent
                } else {
                    tokens.control_border
                }))
                .bg(rgb(if solved {
                    tokens.accent
                } else {
                    tokens.surface
                }))
                .h_flex()
                .items_center()
                .justify_center()
                .when(solved, |el| {
                    el.child(
                        svg()
                            .path("icons/svg/check.svg")
                            .size(px(12.))
                            .text_color(rgb(0xFFFFFF)),
                    )
                }),
        );

    let mut tag_row = div().h_flex().items_center().gap(px(4.)).flex_shrink_0();
    for (index, tag) in problem.tags.iter().take(2).enumerate() {
        tag_row = tag_row.child(
            div()
                .px(px(5.))
                .py(px(1.))
                .rounded(px(4.))
                .border_1()
                .border_color(rgb(tokens.line))
                .bg(rgb(tokens.surface_2))
                .text_size(px(12.))
                .text_color(rgb(tokens.ink_muted))
                .child(text_label(
                    format!("sheet-tag-{}-{index}", problem.id),
                    tag.clone(),
                )),
        );
    }

    let problem_cell = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .h_flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(13.))
                        .text_color(rgb(tokens.ink))
                        .child(text_label(
                            format!("sheet-problem-title-{}", problem.id),
                            problem.title.clone(),
                        )),
                )
                .child(tag_row),
        )
        .child(
            div()
                .truncate()
                .text_size(px(12.))
                .text_color(rgb(tokens.ink_muted))
                .child(text_label(
                    format!("sheet-problem-desc-{}", problem.id),
                    problem.description.clone(),
                )),
        );

    let diff_color = difficulty_color(problem.difficulty, tokens);
    let difficulty_cell = div().w(px(DIFFICULTY_COL_W)).h_flex().items_center().child(
        div()
            .h_flex()
            .items_center()
            .px(px(8.))
            .py(px(3.))
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(diff_color))
            .bg(rgb(diff_color).opacity(0.12))
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(diff_color))
            .child(text_label(
                format!("sheet-difficulty-pill-{}", problem.id),
                difficulty_label(problem.difficulty),
            )),
    );

    let mut platform_top = div()
        .h_flex()
        .items_center()
        .gap(px(4.))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(12.))
                .text_color(rgb(tokens.ink_secondary))
                .child(text_label(
                    format!("sheet-platform-{}", problem.id),
                    platform_label(problem.primary_link.platform),
                )),
        );
    if let Some(badge) = free_badge(problem) {
        platform_top = platform_top.child(
            div()
                .px(px(5.))
                .py(px(1.))
                .rounded(px(4.))
                .border_1()
                .border_color(rgb(tokens.warn))
                .bg(rgb(tokens.warn).opacity(0.14))
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(tokens.warn))
                .child(text_label(format!("sheet-premium-{}", problem.id), badge)),
        );
    }

    let mut platform_cell = div()
        .w(px(PLATFORM_COL_W))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(platform_top);
    if !problem.alternate_links.is_empty() {
        let alt_hover_bg = rgb(tokens.surface_2);
        let mut alt_row = div()
            .h_flex()
            .items_center()
            .gap(px(4.))
            .overflow_hidden();
        for (index, link) in problem.alternate_links.iter().take(2).enumerate() {
            let label = if link.is_free {
                platform_label(link.platform).to_string()
            } else {
                format!("{} · Premium", platform_label(link.platform))
            };
            let url = link.url.clone();
            let alt_weak = weak.clone();
            alt_row = alt_row.child(
                div()
                    .id(format!("sheet-alt-{}-{index}", problem.id))
                    .role(Role::Button)
                    .aria_label(format!(
                        "Open {} for {}",
                        platform_label(link.platform),
                        problem.title
                    ))
                    .h_flex()
                    .items_center()
                    .px(px(5.))
                    .py(px(1.))
                    .rounded(px(4.))
                    .border_1()
                    .border_color(rgb(tokens.control_border))
                    .bg(rgb(tokens.surface))
                    .text_size(px(12.))
                    .text_color(rgb(tokens.ink_secondary))
                    .tab_index(0)
                    .cursor_pointer()
                    .hover(move |style| style.bg(alt_hover_bg))
                    .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                    .on_click(move |_: &ClickEvent, _window: &mut Window, cx: &mut App| {
                        let _ = alt_weak.update(cx, |this, cx| this.open_sheet_url(&url, cx));
                    })
                    .child(text_label(
                        format!("sheet-alt-label-{}-{index}", problem.id),
                        label,
                    )),
            );
        }
        platform_cell = platform_cell.child(alt_row);
    }

    let link_hover_bg = rgb(tokens.surface_2);
    let link_hover_border = rgb(tokens.ink_secondary);
    let open_label = if problem.is_premium_redirect {
        "Open free"
    } else {
        "Open"
    };
    let open_url = problem.primary_link.url.clone();
    let open_weak = weak.clone();
    let link_cell = div().w(px(LINK_COL_W)).h_flex().items_center().child(
        div()
            .id(format!("sheet-open-{}", problem.id))
            .role(Role::Button)
            .aria_label(format!(
                "Open {} for {}: {}",
                platform_label(problem.primary_link.platform),
                problem.title,
                display_url(problem)
            ))
            .h_flex()
            .items_center()
            .gap(px(5.))
            .h(px(30.))
            .px(px(9.))
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(tokens.control_border))
            .bg(rgb(tokens.surface))
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(tokens.ink_secondary))
            .tab_index(0)
            .cursor_pointer()
            .hover(move |style| style.bg(link_hover_bg).border_color(link_hover_border))
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_click(move |_: &ClickEvent, _window: &mut Window, cx: &mut App| {
                let _ = open_weak.update(cx, |this, cx| this.open_sheet_url(&open_url, cx));
            })
            .child(
                svg()
                    .path("icons/svg/external-link.svg")
                    .size(px(13.))
                    .text_color(rgb(tokens.ink_secondary)),
            )
            .child(text_label(
                format!("sheet-open-label-{}", problem.id),
                open_label,
            )),
    );

    div()
        .h(px(ROW_H))
        .w_full()
        .h_flex()
        .items_center()
        .gap(px(8.))
        .px(px(12.))
        .overflow_hidden()
        .border_b_1()
        .border_color(rgb(tokens.line))
        .bg(rgb(if solved {
            tokens.surface_2
        } else {
            tokens.surface
        }))
        .child(
            div()
                .w(px(CHECK_COL_W))
                .h_flex()
                .items_center()
                .justify_center()
                .child(checkbox),
        )
        .child(problem_cell)
        .child(difficulty_cell)
        .child(platform_cell)
        .child(link_cell)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dsa_core::sheet::{Difficulty, Platform, PlatformLink, SheetProblem};
    use dsa_storage::date::CivilDate;
    use dsa_storage::repo::Storage;
    use crate::state::{SheetFilter, filter_sheet};

    fn problem(
        id: u32,
        title: &str,
        difficulty: Difficulty,
        tags: &[&str],
        related_chapter: &str,
    ) -> SheetProblem {
        SheetProblem {
            id,
            slug: title.to_lowercase().replace(' ', "-"),
            title: title.to_string(),
            description: format!("Original description for {title}."),
            difficulty,
            tags: tags.iter().map(|tag| tag.to_string()).collect(),
            related_chapter: related_chapter.to_string(),
            primary_link: PlatformLink {
                platform: Platform::LeetCode,
                url: format!("https://leetcode.com/problems/{id}/"),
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
                Difficulty::Easy,
                &["Array", "Sorting"],
                "sorting/merge-sort",
            ),
            problem(
                2,
                "Graph BFS Shortest Path",
                Difficulty::Medium,
                &["Graph", "BFS"],
                "graphs/bfs",
            ),
            problem(
                3,
                "Median Two Arrays",
                Difficulty::Hard,
                &["Array", "Binary Search"],
                "sorting/binary-search",
            ),
            problem(
                4,
                "Quick Sort Partition",
                Difficulty::Medium,
                &["Array", "Sorting"],
                "sorting/quick-sort",
            ),
        ]
    }

    #[test]
    fn platform_labels() {
        assert_eq!(platform_label(Platform::LeetCode), "LeetCode");
        assert_eq!(
            platform_label(Platform::GeeksforGeeks),
            "GeeksforGeeks"
        );
        assert_eq!(platform_label(Platform::Code360), "Code360");
        assert_eq!(platform_label(Platform::NeetCode), "NeetCode");
    }

    #[test]
    fn premium_redirect_shows_free_primary() {
        let mut premium = problem(
            7,
            "Premium Problem",
            Difficulty::Medium,
            &["Array"],
            "sorting/merge-sort",
        );
        premium.is_premium_redirect = true;
        premium.primary_link = PlatformLink {
            platform: Platform::Code360,
            url: "https://www.naukri.com/code360/problems/premium-problem_7".to_string(),
            is_free: true,
        };
        premium.alternate_links.push(PlatformLink {
            platform: Platform::LeetCode,
            url: "https://leetcode.com/problems/premium-problem/".to_string(),
            is_free: false,
        });

        assert_eq!(
            display_url(&premium),
            "https://www.naukri.com/code360/problems/premium-problem_7"
        );
        assert_eq!(free_badge(&premium), Some("Premium → free"));
        assert_eq!(platform_label(premium.primary_link.platform), "Code360");
        assert!(premium.primary_link.is_free);
        assert_ne!(premium.primary_link.platform, Platform::LeetCode);

        let free = problem(
            8,
            "Free Problem",
            Difficulty::Easy,
            &["Array"],
            "sorting/merge-sort",
        );
        assert_eq!(free_badge(&free), None);
        assert_eq!(display_url(&free), "https://leetcode.com/problems/8/");
    }

    #[test]
    fn toggle_solved_schedules_solve_twice_once() {
        let storage = Storage::open_in_memory().unwrap();
        let today = CivilDate::new(2026, 12, 30).unwrap();
        let item = problem(
            1,
            "Merge Sort Stability",
            Difficulty::Easy,
            &["Array"],
            "sorting/merge-sort",
        );

        assert!(!storage.sheet_statuses().unwrap().contains_key(&1));

        toggle_solved(&storage, &item, 1_000, today).unwrap();
        let statuses = storage.sheet_statuses().unwrap();
        assert!(statuses[&1].solved);
        assert_eq!(statuses[&1].attempts, 1);
        let active = storage.active_solve_twice().unwrap();
        assert_eq!(active.len(), 1);
        let active_id = active[0].id;
        assert_eq!(active[0].problem_id, 1);
        assert_eq!(storage.activity_in_year(2026).unwrap().get(&today), Some(&1));

        // Unsolve then solve again: active solve-twice row is reused, not duplicated.
        toggle_solved(&storage, &item, 2_000, today).unwrap();
        assert!(!storage.sheet_statuses().unwrap()[&1].solved);
        assert_eq!(storage.active_solve_twice().unwrap().len(), 1);

        toggle_solved(&storage, &item, 3_000, today).unwrap();
        let statuses = storage.sheet_statuses().unwrap();
        assert!(statuses[&1].solved);
        assert_eq!(statuses[&1].attempts, 2);
        let active = storage.active_solve_twice().unwrap();
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].id, active_id);
        assert_eq!(storage.activity_in_year(2026).unwrap().get(&today), Some(&2));
    }

    #[test]
    fn filter_sheet_integration_volume_and_tag() {
        let problems = sample_problems();
        let filter = SheetFilter {
            volume: Some("sorting".to_string()),
            ..Default::default()
        };
        let ids: Vec<u32> = filter_sheet(&problems, &filter)
            .iter()
            .map(|problem| problem.id)
            .collect();
        assert_eq!(ids, vec![1, 3, 4]);

        let tags = available_tags(&problems, &filter);
        assert_eq!(tags.len(), 3);
        assert!(tags.contains(&"Array".to_string()));
        assert!(tags.contains(&"Sorting".to_string()));
        assert!(tags.contains(&"Binary Search".to_string()));
        assert!(!tags.contains(&"Graph".to_string()));
        assert!(!tags.contains(&"BFS".to_string()));
        assert_eq!(tags[0], "Array");

        let combined = SheetFilter {
            volume: Some("sorting".to_string()),
            tag: Some("array".to_string()),
            difficulty: Some(Difficulty::Hard),
            query: "median".to_string(),
        };
        let ids: Vec<u32> = filter_sheet(&problems, &combined)
            .iter()
            .map(|problem| problem.id)
            .collect();
        assert_eq!(ids, vec![3]);

        // Tag chips ignore the active tag but follow query/difficulty/volume.
        let tag_filtered_tags = available_tags(&problems, &combined);
        assert_eq!(
            tag_filtered_tags,
            vec!["Array".to_string(), "Binary Search".to_string()]
        );
        let volume_and_tag = SheetFilter {
            volume: Some("sorting".to_string()),
            tag: Some("array".to_string()),
            ..Default::default()
        };
        let switching_tags = available_tags(&problems, &volume_and_tag);
        assert!(switching_tags.contains(&"Array".to_string()));
        assert!(switching_tags.contains(&"Sorting".to_string()));
        assert!(switching_tags.contains(&"Binary Search".to_string()));
    }
}
