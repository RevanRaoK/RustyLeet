//! Mistake Log: capture, filter, resolve, and delete local mistake notes.

use std::time::{SystemTime, UNIX_EPOCH};

use dsa_storage::date::CivilDate;
use dsa_storage::repo::{Mistake, MistakeTag};
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, ClickEvent, Context, Entity, FontWeight, Role, Window, div, px, rgb, svg,
};

use crate::shell::{RustyLeetApp, text_label};
use crate::theme::{FONT_DISPLAY, FONT_MONO, ThemeTokens, focus_ring};
use crate::views::hub::card;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MistakeForm {
    pub topic_problem: String,
    pub problem_id: String,
    pub tag: MistakeTag,
    pub note: String,
}

impl Default for MistakeForm {
    fn default() -> Self {
        Self {
            topic_problem: String::new(),
            problem_id: String::new(),
            tag: MistakeTag::OffByOne,
            note: String::new(),
        }
    }
}

/// Trims the form fields, requiring a topic/problem and note in that order.
pub fn validate_mistake_form(
    form: &MistakeForm,
) -> Result<(&str, Option<&str>, &str), &'static str> {
    let topic = form.topic_problem.trim();
    if topic.is_empty() {
        return Err("Add a topic or problem.");
    }
    let note = form.note.trim();
    if note.is_empty() {
        return Err("Add a short note.");
    }
    let problem_id = {
        let trimmed = form.problem_id.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    };
    Ok((topic, problem_id, note))
}

/// Filters by tag while preserving storage order (created_at DESC, id DESC).
pub fn filter_mistakes(mistakes: &[Mistake], tag: Option<MistakeTag>) -> Vec<&Mistake> {
    mistakes
        .iter()
        .filter(|mistake| tag.is_none_or(|tag| mistake.tag == tag))
        .collect()
}

/// Per-tag counts in `MistakeTag::ALL` order.
pub fn mistake_tag_counts(mistakes: &[Mistake]) -> [usize; 5] {
    let mut counts = [0usize; 5];
    for mistake in mistakes {
        if let Some(index) = MistakeTag::ALL.iter().position(|tag| *tag == mistake.tag) {
            counts[index] += 1;
        }
    }
    counts
}

/// UTC calendar date for a Unix timestamp as `YYYY-MM-DD`.
pub fn format_mistake_date(created_at: i64) -> String {
    CivilDate::from_days(created_at.div_euclid(86_400)).to_iso()
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

fn pill_colors(tokens: &ThemeTokens, active: bool) -> (u32, u32, u32) {
    if active {
        (tokens.accent, 0xFFFFFF, tokens.accent)
    } else {
        (tokens.surface, tokens.ink_secondary, tokens.control_border)
    }
}

impl RustyLeetApp {
    pub(crate) fn ensure_mistake_inputs(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (
        Entity<InputState>,
        Entity<InputState>,
        Entity<TextareaState>,
    ) {
        let topic = match &self.mistake_topic_input {
            Some(input) => input.clone(),
            None => {
                let initial = self.mistake_form.topic_problem.clone();
                let input = cx.new(|cx| {
                    InputState::new(window, cx)
                        .placeholder("e.g. sorting/merge-sort or Two Sum")
                        .default_value(initial)
                });
                let subscription = cx.subscribe_in(
                    &input,
                    window,
                    |this, input, event: &InputEvent, _window, cx| {
                        if matches!(event, InputEvent::Change) {
                            this.mistake_form.topic_problem = input.read(cx).value().to_string();
                            cx.notify();
                        }
                    },
                );
                self._subscriptions.push(subscription);
                self.mistake_topic_input = Some(input.clone());
                input
            }
        };
        let problem = match &self.mistake_problem_input {
            Some(input) => input.clone(),
            None => {
                let initial = self.mistake_form.problem_id.clone();
                let input = cx.new(|cx| {
                    InputState::new(window, cx)
                        .placeholder("Optional, e.g. 912")
                        .default_value(initial)
                });
                let subscription = cx.subscribe_in(
                    &input,
                    window,
                    |this, input, event: &InputEvent, _window, cx| {
                        if matches!(event, InputEvent::Change) {
                            this.mistake_form.problem_id = input.read(cx).value().to_string();
                            cx.notify();
                        }
                    },
                );
                self._subscriptions.push(subscription);
                self.mistake_problem_input = Some(input.clone());
                input
            }
        };
        let note = match &self.mistake_note_input {
            Some(input) => input.clone(),
            None => {
                let initial = self.mistake_form.note.clone();
                let input = cx.new(|cx| {
                    TextareaState::new(window, cx)
                        .placeholder("What went wrong, and how will you catch it next time?")
                        .rows(3)
                        .default_value(initial)
                });
                let subscription = cx.subscribe_in(
                    &input,
                    window,
                    |this, input, event: &InputEvent, _window, cx| {
                        if matches!(event, InputEvent::Change) {
                            this.mistake_form.note = input.read(cx).value().to_string();
                            cx.notify();
                        }
                    },
                );
                self._subscriptions.push(subscription);
                self.mistake_note_input = Some(input.clone());
                input
            }
        };
        (topic, problem, note)
    }

    fn save_mistake(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let form = self.mistake_form.clone();
        match validate_mistake_form(&form) {
            Ok((topic, problem_id, note)) => {
                match self
                    .storage
                    .add_mistake(Some(topic), problem_id, form.tag, note, unix_now())
                {
                    Ok(_) => {
                        self.mistake_form = MistakeForm::default();
                        self.mistake_error = None;
                        if let Some(input) = self.mistake_topic_input.clone() {
                            input.update(cx, |state, cx| state.set_value("", window, cx));
                        }
                        if let Some(input) = self.mistake_problem_input.clone() {
                            input.update(cx, |state, cx| state.set_value("", window, cx));
                        }
                        if let Some(input) = self.mistake_note_input.clone() {
                            input.update(cx, |state, cx| state.set_value("", window, cx));
                        }
                        cx.notify();
                    }
                    Err(err) => {
                        self.mistake_error = Some(format!("Could not save mistake: {err:#}"));
                        cx.notify();
                    }
                }
            }
            Err(message) => {
                self.mistake_error = Some(message.to_string());
                cx.notify();
            }
        }
    }

    fn resolve_mistake_entry(&mut self, id: i64, cx: &mut Context<Self>) {
        match self.storage.resolve_mistake(id, unix_now()) {
            Ok(()) => {
                self.mistake_error = None;
                cx.notify();
            }
            Err(err) => {
                self.mistake_error = Some(format!("Could not resolve mistake: {err:#}"));
                cx.notify();
            }
        }
    }

    fn delete_mistake_entry(&mut self, id: i64, cx: &mut Context<Self>) {
        self.mistake_delete_confirm = None;
        match self.storage.delete_mistake(id) {
            Ok(()) => {
                self.mistake_error = None;
                cx.notify();
            }
            Err(err) => {
                self.mistake_error = Some(format!("Could not delete mistake: {err:#}"));
                cx.notify();
            }
        }
    }

    pub(crate) fn render_mistakes(
        &mut self,
        tokens: &ThemeTokens,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (topic_input, problem_input, note_input) = self.ensure_mistake_inputs(window, cx);
        let form = self.mistake_form.clone();
        let active_filter = self.mistake_tag_filter;
        let confirm_delete = self.mistake_delete_confirm;
        let form_error = self.mistake_error.clone();
        let ring_color = rgb(tokens.accent_text);

        let (mistakes, list_error) = match self.storage.list_mistakes() {
            Ok(mistakes) => (mistakes, None),
            Err(err) => (
                Vec::new(),
                Some(format!("Could not read mistake log: {err:#}")),
            ),
        };
        let counts = mistake_tag_counts(&mistakes);
        let visible = filter_mistakes(&mistakes, active_filter);

        let header = div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .font_family(FONT_DISPLAY)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(30.))
                    .text_color(rgb(tokens.ink))
                    .child(text_label("mistakes-title", "Mistake Log")),
            )
            .child(
                div()
                    .max_w(px(720.))
                    .text_size(px(14.))
                    .text_color(rgb(tokens.ink_secondary))
                    .child(text_label(
                        "mistakes-subtitle",
                        "Capture off-by-one slips, missed edge cases, and wrong complexity locally in SQLite.",
                    )),
            );

        let tag_choices = {
            let mut row = div()
                .id("mistake-form-tags")
                .role(Role::TabList)
                .aria_label("Mistake tag")
                .h_flex()
                .items_center()
                .flex_wrap()
                .gap(px(6.));
            for tag in MistakeTag::ALL {
                let active = form.tag == tag;
                let (bg_hex, fg_hex, border_hex) = pill_colors(tokens, active);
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
                row = row.child(
                    div()
                        .id(format!("mistake-form-tag-{}", tag.label().to_lowercase()))
                        .role(Role::Tab)
                        .aria_label(format!("Tag: {}", tag.label()))
                        .aria_selected(active)
                        .h_flex()
                        .items_center()
                        .h(px(30.))
                        .px(px(11.))
                        .rounded(px(8.))
                        .bg(rgb(bg_hex))
                        .border_1()
                        .border_color(rgb(border_hex))
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(fg_hex))
                        .tab_index(0)
                        .cursor_pointer()
                        .hover(move |style| style.bg(hover_bg).border_color(hover_border))
                        .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                            this.mistake_form.tag = tag;
                            cx.notify();
                        }))
                        .child(text_label(
                            format!("mistake-form-tag-label-{}", tag.label().to_lowercase()),
                            tag.label(),
                        )),
                );
            }
            row
        };

        let save_hover_border = rgb(tokens.ink);
        let save_hover_bg = rgb(tokens.accent);
        let save_button = div()
            .id("mistake-save")
            .role(Role::Button)
            .aria_label("Save mistake")
            .h_flex()
            .items_center()
            .justify_center()
            .h(px(36.))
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
            .hover(move |style| style.bg(save_hover_bg).border_color(save_hover_border))
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.save_mistake(window, cx);
            }))
            .child(text_label("mistake-save-label", "Save mistake"));

        let mut form_card = card(tokens)
            .id("mistake-form")
            .role(Role::Form)
            .aria_label("Log a mistake")
            .gap(px(12.))
            .child(
                div()
                    .font_family(FONT_DISPLAY)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(17.))
                    .text_color(rgb(tokens.ink))
                    .child(text_label("mistake-form-title", "Log a mistake")),
            )
            .child(
                div()
                    .h_flex()
                    .flex_wrap()
                    .items_start()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(220.))
                            .gap(px(5.))
                            .child(
                                div()
                                    .font_family(FONT_MONO)
                                    .text_size(px(12.))
                                    .text_color(rgb(tokens.ink_muted))
                                    .child(text_label(
                                        "mistake-topic-label",
                                        "Topic / problem (required)",
                                    )),
                            )
                            .child(
                                Input::new(&topic_input)
                                    .aria_label("Topic or problem")
                                    .w_full()
                                    .h(px(38.))
                                    .rounded(px(8.))
                                    .bg(rgb(tokens.surface))
                                    .text_size(px(13.))
                                    .text_color(rgb(tokens.ink)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .w(px(220.))
                            .gap(px(5.))
                            .child(
                                div()
                                    .font_family(FONT_MONO)
                                    .text_size(px(12.))
                                    .text_color(rgb(tokens.ink_muted))
                                    .child(text_label(
                                        "mistake-problem-id-label",
                                        "Problem ID (optional)",
                                    )),
                            )
                            .child(
                                Input::new(&problem_input)
                                    .aria_label("Problem ID")
                                    .w_full()
                                    .h(px(38.))
                                    .rounded(px(8.))
                                    .bg(rgb(tokens.surface))
                                    .text_size(px(13.))
                                    .text_color(rgb(tokens.ink)),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .text_size(px(12.))
                            .text_color(rgb(tokens.ink_muted))
                            .child(text_label("mistake-tag-label", "Tag")),
                    )
                    .child(tag_choices),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .text_size(px(12.))
                            .text_color(rgb(tokens.ink_muted))
                            .child(text_label("mistake-note-label", "Note (required)")),
                    )
                    .child(
                        Textarea::new(&note_input)
                            .aria_label("Mistake note")
                            .w_full()
                            .h(px(96.))
                            .rounded(px(8.))
                            .bg(rgb(tokens.surface))
                            .text_size(px(13.))
                            .text_color(rgb(tokens.ink)),
                    ),
            );

        if let Some(error) = &form_error {
            form_card = form_card.child(
                div()
                    .id("mistake-form-error")
                    .role(Role::Alert)
                    .aria_label(format!("Form error: {error}"))
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(tokens.danger))
                    .child(text_label("mistake-form-error-text", error.clone())),
            );
        }
        form_card = form_card.child(div().h_flex().justify_end().child(save_button));

        let mut filter_pills = div()
            .id("mistake-filter-pills")
            .role(Role::TabList)
            .aria_label("Filter mistakes by tag")
            .h_flex()
            .items_center()
            .flex_wrap()
            .gap(px(6.));
        let all_active = active_filter.is_none();
        let total_mistakes: usize = counts.iter().sum();
        let (bg_hex, fg_hex, border_hex) = pill_colors(tokens, all_active);
        let all_hover_bg = if all_active {
            rgb(tokens.accent)
        } else {
            rgb(tokens.surface_2)
        };
        let all_hover_border = if all_active {
            rgb(tokens.ink)
        } else {
            rgb(tokens.ink_secondary)
        };
        filter_pills = filter_pills.child(
            div()
                .id("mistake-filter-all")
                .role(Role::Tab)
                .aria_label(format!("Filter all mistakes, {total_mistakes} total"))
                .aria_selected(all_active)
                .h_flex()
                .items_center()
                .h(px(30.))
                .px(px(11.))
                .rounded(px(8.))
                .bg(rgb(bg_hex))
                .border_1()
                .border_color(rgb(border_hex))
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(fg_hex))
                .tab_index(0)
                .cursor_pointer()
                .hover(move |style| style.bg(all_hover_bg).border_color(all_hover_border))
                .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                    this.mistake_tag_filter = None;
                    cx.notify();
                }))
                .child(text_label(
                    "mistake-filter-all-label",
                    format!("All {total_mistakes}"),
                )),
        );
        for (index, tag) in MistakeTag::ALL.into_iter().enumerate() {
            let active = active_filter == Some(tag);
            let (bg_hex, fg_hex, border_hex) = pill_colors(tokens, active);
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
            filter_pills = filter_pills.child(
                div()
                    .id(format!("mistake-filter-{}", tag.label().to_lowercase()))
                    .role(Role::Tab)
                    .aria_label(format!("Filter {} mistakes", tag.label()))
                    .aria_selected(active)
                    .h_flex()
                    .items_center()
                    .h(px(30.))
                    .px(px(11.))
                    .rounded(px(8.))
                    .bg(rgb(bg_hex))
                    .border_1()
                    .border_color(rgb(border_hex))
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(fg_hex))
                    .tab_index(0)
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover_bg).border_color(hover_border))
                    .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                        this.mistake_tag_filter = Some(tag);
                        cx.notify();
                    }))
                    .child(text_label(
                        format!("mistake-filter-label-{}", tag.label().to_lowercase()),
                        format!("{} {}", tag.label(), counts[index]),
                    )),
            );
        }

        let list_section: AnyElement = if let Some(error) = list_error {
            card(tokens)
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(tokens.danger))
                        .child(text_label("mistake-list-error", error)),
                )
                .into_any_element()
        } else if visible.is_empty() {
            let (title, subtitle) = if active_filter.is_some() {
                (
                    "No mistakes with this tag",
                    "Try another tag or clear the filter to see every entry.",
                )
            } else {
                (
                    "No mistakes logged yet",
                    "Capture a slip above so you can review it later.",
                )
            };
            let mut empty = card(tokens)
                .items_center()
                .justify_center()
                .gap(px(10.))
                .py(px(40.))
                .px(px(24.))
                .child(
                    div()
                        .font_family(FONT_DISPLAY)
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(18.))
                        .text_color(rgb(tokens.ink))
                        .child(text_label("mistake-empty-title", title)),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(tokens.ink_muted))
                        .child(text_label("mistake-empty-subtitle", subtitle)),
                );
            if active_filter.is_some() {
                let clear_hover_bg = rgb(tokens.surface_2);
                let clear_hover_border = rgb(tokens.ink_secondary);
                empty = empty.child(
                    div()
                        .id("mistake-clear-filter")
                        .role(Role::Button)
                        .aria_label("Clear filter")
                        .h_flex()
                        .items_center()
                        .justify_center()
                        .h(px(34.))
                        .px(px(14.))
                        .rounded(px(8.))
                        .bg(rgb(tokens.surface))
                        .border_1()
                        .border_color(rgb(tokens.control_border))
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(tokens.ink_secondary))
                        .tab_index(0)
                        .cursor_pointer()
                        .hover(move |style| {
                            style.bg(clear_hover_bg).border_color(clear_hover_border)
                        })
                        .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                        .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                            this.mistake_tag_filter = None;
                            cx.notify();
                        }))
                        .child(text_label("mistake-clear-filter-label", "Clear filter")),
                );
            }
            empty.into_any_element()
        } else {
            let mut list = div().id("mistake-list").flex().flex_col().gap(px(10.));
            for mistake in visible {
                list = list.child(render_mistake_entry(tokens, mistake, confirm_delete, cx));
            }
            list.into_any_element()
        };

        div()
            .id("mistakes-view")
            .size_full()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .p(px(28.))
                    .child(header)
                    .child(form_card)
                    .child(filter_pills)
                    .child(list_section),
            )
            .into_any_element()
    }
}

fn render_mistake_entry(
    tokens: &ThemeTokens,
    mistake: &Mistake,
    confirm_delete: Option<i64>,
    cx: &mut Context<RustyLeetApp>,
) -> AnyElement {
    let ring_color = rgb(tokens.accent_text);
    let topic = mistake
        .chapter_slug
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("Untitled topic");
    let problems = mistake
        .problem_id
        .as_deref()
        .filter(|value| !value.trim().is_empty());

    let mut meta = div().h_flex().items_center().flex_wrap().gap(px(8.)).child(
        div()
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(14.))
            .text_color(rgb(tokens.ink))
            .child(text_label(
                format!("mistake-topic-{}", mistake.id),
                topic.to_string(),
            )),
    );
    if let Some(problem_id) = problems {
        meta = meta.child(
            div()
                .font_family(FONT_MONO)
                .text_size(px(12.))
                .text_color(rgb(tokens.ink_muted))
                .child(text_label(
                    format!("mistake-problem-{}", mistake.id),
                    format!("Problem {problem_id}"),
                )),
        );
    }
    meta = meta.child(
        div()
            .px(px(7.))
            .py(px(2.))
            .rounded(px(5.))
            .border_1()
            .border_color(rgb(tokens.line))
            .bg(rgb(tokens.surface_2))
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(tokens.ink_secondary))
            .child(text_label(
                format!("mistake-tag-{}", mistake.id),
                mistake.tag.label(),
            )),
    );

    let top = div()
        .h_flex()
        .items_center()
        .justify_between()
        .flex_wrap()
        .gap(px(10.))
        .child(meta)
        .child(
            div()
                .font_family(FONT_MONO)
                .text_size(px(12.))
                .text_color(rgb(tokens.ink_muted))
                .child(text_label(
                    format!("mistake-date-{}", mistake.id),
                    format_mistake_date(mistake.created_at),
                )),
        );

    let mut actions = div().h_flex().items_center().flex_wrap().gap(px(8.));
    if let Some(resolved_at) = mistake.resolved_at {
        actions = actions.child(
            div()
                .id(format!("mistake-resolved-{}", mistake.id))
                .role(Role::Status)
                .aria_label(format!("Resolved on {}", format_mistake_date(resolved_at)))
                .h_flex()
                .items_center()
                .gap(px(5.))
                .px(px(9.))
                .py(px(4.))
                .rounded(px(6.))
                .border_1()
                .border_color(rgb(tokens.success))
                .bg(rgb(tokens.surface))
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(tokens.success))
                .child(
                    svg()
                        .path("icons/svg/check.svg")
                        .size(px(12.))
                        .text_color(rgb(tokens.success)),
                )
                .child(text_label(
                    format!("mistake-resolved-label-{}", mistake.id),
                    "Resolved",
                )),
        );
    } else {
        let id = mistake.id;
        let resolve_hover_bg = rgb(tokens.surface_2);
        let resolve_hover_border = rgb(tokens.ink_secondary);
        actions = actions.child(
            div()
                .id(format!("mistake-resolve-{}", id))
                .role(Role::Button)
                .aria_label(format!("Mark mistake {id} resolved"))
                .h_flex()
                .items_center()
                .justify_center()
                .h(px(32.))
                .px(px(12.))
                .rounded(px(7.))
                .bg(rgb(tokens.surface))
                .border_1()
                .border_color(rgb(tokens.control_border))
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(tokens.ink_secondary))
                .tab_index(0)
                .cursor_pointer()
                .hover(move |style| {
                    style
                        .bg(resolve_hover_bg)
                        .border_color(resolve_hover_border)
                })
                .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                    this.resolve_mistake_entry(id, cx);
                }))
                .child(text_label(format!("mistake-resolve-label-{id}"), "Resolve")),
        );
    }

    let delete_id = mistake.id;
    let delete_armed = confirm_delete == Some(delete_id);
    let delete_hover_bg = rgb(tokens.surface_2);
    let delete_hover_border = rgb(tokens.danger);
    let delete_label = if delete_armed {
        "Confirm delete?"
    } else {
        "Delete"
    };
    actions = actions.child(
        div()
            .id(format!("mistake-delete-{}", delete_id))
            .role(Role::Button)
            .aria_label(if delete_armed {
                format!("Confirm delete mistake {delete_id}")
            } else {
                format!("Delete mistake {delete_id}")
            })
            .h_flex()
            .items_center()
            .justify_center()
            .h(px(32.))
            .px(px(12.))
            .rounded(px(7.))
            .bg(rgb(tokens.surface))
            .border_1()
            .border_color(if delete_armed {
                rgb(tokens.danger)
            } else {
                rgb(tokens.control_border)
            })
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(tokens.danger))
            .tab_index(0)
            .cursor_pointer()
            .hover(move |style| style.bg(delete_hover_bg).border_color(delete_hover_border))
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                if this.mistake_delete_confirm == Some(delete_id) {
                    this.delete_mistake_entry(delete_id, cx);
                } else {
                    this.mistake_delete_confirm = Some(delete_id);
                    cx.notify();
                }
            }))
            .child(text_label(
                format!("mistake-delete-label-{delete_id}"),
                delete_label,
            )),
    );

    card(tokens)
        .id(format!("mistake-entry-{}", mistake.id))
        .role(Role::Group)
        .aria_label(format!("Mistake on {topic}"))
        .gap(px(8.))
        .p(px(16.))
        .child(top)
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(tokens.ink_secondary))
                .child(text_label(
                    format!("mistake-note-{}", mistake.id),
                    mistake.note.clone(),
                )),
        )
        .child(actions)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dsa_storage::repo::Storage;

    fn mistake(id: i64, tag: MistakeTag, created_at: i64, resolved_at: Option<i64>) -> Mistake {
        Mistake {
            id,
            chapter_slug: Some("sorting/merge-sort".to_string()),
            problem_id: Some("p-1".to_string()),
            tag,
            note: format!("note {id}"),
            created_at,
            resolved_at,
        }
    }

    #[test]
    fn form_validation_requires_topic_and_note() {
        let empty = MistakeForm::default();
        assert_eq!(
            validate_mistake_form(&empty),
            Err("Add a topic or problem.")
        );

        let blank_topic = MistakeForm {
            topic_problem: "   ".to_string(),
            note: "missed the base case".to_string(),
            ..Default::default()
        };
        assert_eq!(
            validate_mistake_form(&blank_topic),
            Err("Add a topic or problem.")
        );

        let blank_note = MistakeForm {
            topic_problem: "  sorting/merge-sort ".to_string(),
            note: "   ".to_string(),
            ..Default::default()
        };
        assert_eq!(validate_mistake_form(&blank_note), Err("Add a short note."));

        let valid = MistakeForm {
            topic_problem: "  sorting/merge-sort ".to_string(),
            problem_id: "  912 ".to_string(),
            tag: MistakeTag::BaseCase,
            note: "  missed empty-input base case ".to_string(),
        };
        assert_eq!(
            validate_mistake_form(&valid),
            Ok((
                "sorting/merge-sort",
                Some("912"),
                "missed empty-input base case"
            ))
        );

        let no_problem = MistakeForm {
            problem_id: "   ".to_string(),
            ..valid.clone()
        };
        assert_eq!(
            validate_mistake_form(&no_problem),
            Ok(("sorting/merge-sort", None, "missed empty-input base case"))
        );
    }

    #[test]
    fn filter_mistakes_by_tag_and_preserves_order() {
        let mistakes = vec![
            mistake(3, MistakeTag::OffByOne, 300, None),
            mistake(2, MistakeTag::BaseCase, 200, None),
            mistake(1, MistakeTag::OffByOne, 100, Some(150)),
        ];

        let all: Vec<i64> = filter_mistakes(&mistakes, None)
            .into_iter()
            .map(|m| m.id)
            .collect();
        assert_eq!(all, vec![3, 2, 1]);

        let off_by_one: Vec<i64> = filter_mistakes(&mistakes, Some(MistakeTag::OffByOne))
            .into_iter()
            .map(|m| m.id)
            .collect();
        assert_eq!(off_by_one, vec![3, 1]);

        assert!(filter_mistakes(&mistakes, Some(MistakeTag::Overflow)).is_empty());
        assert_eq!(mistake_tag_counts(&mistakes), [2, 0, 1, 0, 0]);
    }

    #[test]
    fn resolve_and_delete_roundtrip() {
        let storage = Storage::open_in_memory().unwrap();
        let id = storage
            .add_mistake(
                Some("graphs/bfs"),
                Some("BFS-42"),
                MistakeTag::Overflow,
                "used i32 for distance sum",
                1_700_000_000,
            )
            .unwrap();
        let list = storage.list_mistakes().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, id);
        assert_eq!(list[0].chapter_slug.as_deref(), Some("graphs/bfs"));
        assert_eq!(list[0].problem_id.as_deref(), Some("BFS-42"));
        assert_eq!(list[0].tag, MistakeTag::Overflow);
        assert_eq!(list[0].note, "used i32 for distance sum");
        assert_eq!(list[0].created_at, 1_700_000_000);
        assert!(list[0].resolved_at.is_none());

        storage.resolve_mistake(id, 1_700_000_500).unwrap();
        let resolved = storage.list_mistakes().unwrap();
        assert_eq!(resolved[0].resolved_at, Some(1_700_000_500));

        storage.delete_mistake(id).unwrap();
        assert!(storage.list_mistakes().unwrap().is_empty());
    }

    #[test]
    fn mistake_dates_format_as_utc_iso() {
        assert_eq!(format_mistake_date(0), "1970-01-01");
        assert_eq!(format_mistake_date(1_700_000_000), "2023-11-14");
        assert_eq!(format_mistake_date(1_735_689_599), "2024-12-31");
        assert_eq!(format_mistake_date(-1), "1969-12-31");
    }

    #[test]
    fn tag_labels_cover_all_five_tags() {
        let labels: Vec<&str> = MistakeTag::ALL.into_iter().map(MistakeTag::label).collect();
        assert_eq!(
            labels,
            vec![
                "Off-by-one",
                "Overflow",
                "Base case",
                "Stability",
                "Complexity"
            ]
        );
        assert_eq!(MistakeForm::default().tag, MistakeTag::OffByOne);
    }
}
