//! Topics grid: track-aware catalog cards with search filter and volume progress.

use dsa_core::curriculum::{Chapter, Curriculum, TopicCard, Track, Volume};
use dsa_storage::repo::LessonProgress;
use gpui_kit::base::StyledExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, ClickEvent, Context, Div, FontWeight, KeyDownEvent, Role, div, img, px, relative,
    rgb, svg,
};

use crate::shell::{RustyLeetApp, text_label};
use crate::state::{Route, SheetFilter};
use crate::theme::{FONT_DISPLAY, FONT_MONO, ThemeTokens};
use crate::views::hub::{card, progress_bar, round_percent};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TopicFilterState {
    pub query: String,
}

pub fn visible_topics<'a>(
    curriculum: &'a Curriculum,
    track: Track,
    query: &str,
) -> Vec<&'a TopicCard> {
    let query = query.trim().to_lowercase();
    track
        .filtered_topics(curriculum)
        .into_iter()
        .filter(|topic| {
            query.is_empty()
                || topic.title.to_lowercase().contains(&query)
                || topic.blurb.to_lowercase().contains(&query)
        })
        .collect()
}

pub fn topic_art_path(topic: &TopicCard) -> String {
    format!("content/{}", topic.art.trim_start_matches('/'))
}

pub fn topic_volume_progress(
    volume: &Volume,
    progress: &[LessonProgress],
    track: Track,
) -> (usize, usize, u32) {
    let visible = track.filtered_chapters(volume);
    let completed = visible
        .iter()
        .filter(|chapter| is_completed(progress, &chapter.slug))
        .count();
    let total = visible.len();
    (completed, total, round_percent(completed, total))
}

pub fn topic_action_chapter<'a>(
    volume: &'a Volume,
    progress: &[LessonProgress],
    track: Track,
) -> Option<&'a Chapter> {
    let visible = track.filtered_chapters(volume);
    visible
        .iter()
        .copied()
        .find(|chapter| !is_completed(progress, &chapter.slug))
        .or_else(|| visible.first().copied())
}

fn is_completed(progress: &[LessonProgress], slug: &str) -> bool {
    progress
        .iter()
        .any(|row| row.chapter_slug == slug && row.completed_at.is_some())
}

fn linked_volume<'a>(curriculum: &'a Curriculum, topic: &TopicCard) -> Option<&'a Volume> {
    curriculum
        .volumes
        .iter()
        .find(|volume| volume.slug == topic.volume_slug)
}

impl RustyLeetApp {
    fn apply_topics_search_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        if keystroke.modifiers.control || keystroke.modifiers.platform || keystroke.modifiers.alt {
            return;
        }
        // shortcut: key-by-key filter field (no paste/IME/caret); swap to a themed gpui-component Input if rich editing is needed.
        let changed = if keystroke.key == "backspace" {
            self.topics_filter.query.pop().is_some()
        } else if keystroke.key == "space" {
            self.topics_filter.query.push(' ');
            true
        } else if let Some(text) = keystroke.key_char.as_deref() {
            let printable = !text.is_empty() && !text.chars().any(char::is_control);
            if printable {
                self.topics_filter.query.push_str(text);
            }
            printable
        } else {
            false
        };
        if changed {
            cx.notify();
        }
    }

    pub(crate) fn render_topics(
        &mut self,
        tokens: &ThemeTokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let progress_rows = self.storage.all_progress().unwrap_or_default();
        let track = self.track;
        let query = self.topics_filter.query.clone();
        let visible = visible_topics(&self.curriculum, track, &query);

        let field_text = if query.is_empty() {
            "Filter topics...".to_string()
        } else {
            query.clone()
        };
        let field_color = if query.is_empty() {
            rgb(tokens.ink_muted)
        } else {
            rgb(tokens.ink)
        };
        let search = div()
            .id("topics-search")
            .role(Role::TextInput)
            .aria_label("Filter topics")
            .aria_value(query.clone())
            .track_focus(&self.topics_search_handle)
            .tab_index(0)
            .h_flex()
            .items_center()
            .gap(px(8.))
            .w(px(300.))
            .max_w(relative(1.0))
            .h(px(38.))
            .px(px(12.))
            .rounded(px(8.))
            .bg(rgb(tokens.surface))
            .border_1()
            .border_color(rgb(tokens.control_border))
            .text_size(px(13.))
            .text_color(field_color)
            .cursor_pointer()
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                window.focus(&this.topics_search_handle, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                this.apply_topics_search_key(event, cx);
            }))
            .child(
                svg()
                    .path("icons/svg/search.svg")
                    .size(px(15.))
                    .text_color(rgb(tokens.ink_muted)),
            )
            .child(text_label("topics-search-text", field_text));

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
                            .child(text_label("topics-title", "Topics")),
                    )
                    .child(
                        div()
                            .text_size(px(14.))
                            .text_color(rgb(tokens.ink_secondary))
                            .child(text_label(
                                "topics-subtitle",
                                "Visual intuition cards across the Complete Course—pick any module to read, visualize, or practice.",
                            )),
                    ),
            )
            .child(search);

        let content = if visible.is_empty() {
            render_empty_state(tokens, query.trim(), cx)
        } else {
            let mut grid = div().flex().flex_row().flex_wrap().gap(px(16.));
            for (index, topic) in visible.iter().enumerate() {
                let volume = linked_volume(&self.curriculum, topic);
                let (_, total, pct) = volume
                    .map(|volume| topic_volume_progress(volume, &progress_rows, track))
                    .unwrap_or((0, 0, 0));
                let action_slug = volume
                    .and_then(|volume| topic_action_chapter(volume, &progress_rows, track))
                    .map(|chapter| chapter.slug.clone());
                grid = grid.child(render_topic_card(
                    tokens,
                    cx,
                    index,
                    topic,
                    total,
                    pct,
                    action_slug,
                ));
            }
            grid
        };

        div()
            .id("topics-view")
            .size_full()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(18.))
                    .p(px(28.))
                    .child(header)
                    .child(content),
            )
            .into_any_element()
    }
}

fn render_empty_state(
    tokens: &ThemeTokens,
    query: &str,
    cx: &mut Context<RustyLeetApp>,
) -> Div {
    let clear_hover_bg = rgb(tokens.surface_2);
    let clear_hover_border = rgb(tokens.ink_secondary);
    card(tokens)
        .flex()
        .flex_col()
        .items_center()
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
                    "topics-empty-title",
                    format!("No topics match \"{query}\""),
                )),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(tokens.ink_muted))
                .child(text_label(
                    "topics-empty-subtitle",
                    "Try a broader keyword like \"Sort\", \"Tree\", or \"DP\", or clear your filter.",
                )),
        )
        .child(
            div()
                .id("topics-clear-filter")
                .role(Role::Button)
                .aria_label("Clear filter")
                .h_flex()
                .justify_center()
                .items_center()
                .h(px(36.))
                .px(px(14.))
                .rounded(px(8.))
                .bg(rgb(tokens.surface))
                .border_1()
                .border_color(rgb(tokens.control_border))
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(tokens.ink_secondary))
                .cursor_pointer()
                .hover(move |style| style.bg(clear_hover_bg).border_color(clear_hover_border))
                .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                    this.topics_filter.query.clear();
                    cx.notify();
                }))
                .child(text_label("topics-clear-label", "Clear filter")),
        )
}

fn render_topic_card(
    tokens: &ThemeTokens,
    cx: &mut Context<RustyLeetApp>,
    index: usize,
    topic: &TopicCard,
    chapter_count: usize,
    pct: u32,
    action_slug: Option<String>,
) -> Div {
    let card_hover_border = rgb(tokens.accent_text);
    let chapter_label = if chapter_count == 1 {
        "1 chapter".to_string()
    } else {
        format!("{chapter_count} chapters")
    };
    let adv_badge = div()
        .font_family(FONT_MONO)
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(12.))
        .px(px(6.))
        .py(px(2.))
        .rounded(px(4.))
        .bg(rgb(tokens.warn).opacity(0.16))
        .text_color(rgb(tokens.warn))
        .child(text_label(format!("topic-adv-{}", topic.id), "ADV"));

    let top = div()
        .h_flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .px(px(16.))
        .pt(px(14.))
        .pb(px(10.))
        .child(
            div()
                .h_flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .font_weight(FontWeight(500.0))
                        .text_size(px(12.))
                        .text_color(rgb(tokens.ink_muted))
                        .child(text_label(
                            format!("topic-num-{}", topic.id),
                            format!("{:02}", index + 1),
                        )),
                )
                .when(topic.advanced, |el| el.child(adv_badge)),
        )
        .child(
            div()
                .font_family(FONT_MONO)
                .text_size(px(12.))
                .text_color(rgb(tokens.ink_muted))
                .whitespace_nowrap()
                .child(text_label(
                    format!("topic-count-{}", topic.id),
                    chapter_label,
                )),
        );

    let art = div()
        .id(format!("topic-art-{}", topic.id))
        .role(Role::Image)
        .aria_label(format!("{} illustration", topic.title))
        .h_flex()
        .items_center()
        .justify_center()
        .mx(px(14.))
        .h(px(96.))
        .rounded(px(8.))
        .bg(rgb(tokens.surface_2))
        .border_1()
        .border_color(rgb(tokens.line))
        .overflow_hidden()
        .child(
            img(topic_art_path(topic))
                .w(px(220.))
                .h(px(96.))
                .flex_shrink_0(),
        );

    let primary_label = if pct > 0 { "Continue" } else { "Start" };
    let primary_id = format!("topic-primary-{}", topic.id);
    let primary_hover_bg = rgb(tokens.accent);
    let primary_hover_border = rgb(tokens.ink);
    let mut primary = div()
        .id(primary_id.clone())
        .role(Role::Button)
        .aria_label(format!("{primary_label} {}", topic.title))
        .flex_1()
        .h_flex()
        .justify_center()
        .items_center()
        .h(px(34.))
        .rounded(px(8.))
        .border_1()
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD);
    if let Some(slug) = action_slug {
        primary = primary
            .bg(rgb(tokens.accent))
            .border_color(rgb(tokens.accent))
            .text_color(rgb(0xFFFFFF))
            .cursor_pointer()
            .hover(move |style| style.bg(primary_hover_bg).border_color(primary_hover_border))
            .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                this.open_chapter(&slug, cx);
            }));
    } else {
        primary = primary
            .bg(rgb(tokens.surface_2))
            .border_color(rgb(tokens.control_border))
            .text_color(rgb(tokens.ink_muted))
            .opacity(0.7);
    }
    let primary = primary.child(text_label(
        format!("{primary_id}-label"),
        primary_label,
    ));

    let volume_slug = topic.volume_slug.clone();
    let sheet_hover_bg = rgb(tokens.surface_2);
    let sheet_hover_border = rgb(tokens.ink_secondary);
    let sheet_button = div()
        .id(format!("topic-sheet-{}", topic.id))
        .role(Role::Button)
        .aria_label(format!("Open DSA Sheet for {}", topic.title))
        .h_flex()
        .justify_center()
        .items_center()
        .h(px(34.))
        .px(px(14.))
        .rounded(px(8.))
        .bg(rgb(tokens.surface))
        .border_1()
        .border_color(rgb(tokens.control_border))
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(tokens.ink_secondary))
        .cursor_pointer()
        .hover(move |style| style.bg(sheet_hover_bg).border_color(sheet_hover_border))
        .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
            this.sheet_filter = SheetFilter {
                volume: Some(volume_slug.clone()),
                ..Default::default()
            };
            this.navigate(Route::Sheet, cx);
        }))
        .child(text_label(
            format!("topic-sheet-label-{}", topic.id),
            "Sheet",
        ));

    let body = div()
        .flex()
        .flex_col()
        .flex_1()
        .gap(px(8.))
        .px(px(16.))
        .pt(px(14.))
        .pb(px(16.))
        .child(
            div()
                .font_family(FONT_DISPLAY)
                .font_weight(FontWeight::BOLD)
                .text_size(px(18.))
                .text_color(rgb(tokens.ink))
                .child(text_label(
                    format!("topic-title-{}", topic.id),
                    topic.title.clone(),
                )),
        )
        .child(
            div()
                .flex_1()
                .text_size(px(13.))
                .text_color(rgb(tokens.ink_secondary))
                .child(text_label(
                    format!("topic-blurb-{}", topic.id),
                    topic.blurb.clone(),
                )),
        )
        .child(
            div()
                .h_flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div().flex_1().child(progress_bar(
                        format!("topic-progress-{}", topic.id),
                        format!("{} progress", topic.title),
                        pct,
                        tokens,
                    )),
                )
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(12.))
                        .text_color(rgb(tokens.ink_muted))
                        .min_w(px(34.))
                        .child(text_label(
                            format!("topic-pct-{}", topic.id),
                            format!("{pct}%"),
                        )),
                ),
        )
        .child(
            div()
                .h_flex()
                .gap(px(8.))
                .pt(px(6.))
                .child(primary)
                .child(sheet_button),
        );

    card(tokens)
        .flex_1()
        .min_w(px(290.))
        .p(px(0.))
        .overflow_hidden()
        .hover(move |style| style.border_color(card_hover_border))
        .child(top)
        .child(art)
        .child(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dsa_core::curriculum::{Chapter, Curriculum, TopicCard, Track, Volume};
    use dsa_storage::repo::LessonProgress;

    fn chapter(slug: &str, advanced: bool) -> Chapter {
        Chapter {
            slug: slug.to_string(),
            title: format!("Title {slug}"),
            summary: format!("Summary for {slug}"),
            est_minutes: 15,
            advanced,
            snippet_dir: slug.to_string(),
        }
    }

    fn volume(slug: &str, chapters: Vec<Chapter>) -> Volume {
        Volume {
            number: 0,
            slug: slug.to_string(),
            title: format!("Volume {slug}"),
            summary: format!("Volume summary {slug}"),
            chapters,
        }
    }

    fn topic(
        id: &str,
        title: &str,
        blurb: &str,
        volume_slug: &str,
        art: &str,
        advanced: bool,
    ) -> TopicCard {
        TopicCard {
            id: id.to_string(),
            title: title.to_string(),
            blurb: blurb.to_string(),
            volume_slug: volume_slug.to_string(),
            art: art.to_string(),
            advanced,
        }
    }

    fn sample_curriculum() -> Curriculum {
        Curriculum {
            volumes: vec![
                volume(
                    "foundations",
                    vec![
                        chapter("foundations/a", false),
                        chapter("foundations/b", false),
                    ],
                ),
                volume(
                    "sorting",
                    vec![
                        chapter("sorting/merge", false),
                        chapter("sorting/inversions", true),
                    ],
                ),
            ],
            topics: vec![
                topic(
                    "t01",
                    "Big-O & Complexity",
                    "Read constraints and compare growth curves.",
                    "foundations",
                    "figures/topic-01.svg",
                    false,
                ),
                topic(
                    "t02",
                    "Sorting & Merge Sort",
                    "Divide and conquer with stable merging.",
                    "sorting",
                    "figures/topic-02.svg",
                    false,
                ),
                topic(
                    "t03",
                    "Strings & Tries",
                    "Prefix trees and rolling hashes.",
                    "sorting",
                    "figures/topic-03.svg",
                    true,
                ),
            ],
        }
    }

    fn progress(slug: &str, completed: bool) -> LessonProgress {
        LessonProgress {
            chapter_slug: slug.to_string(),
            scroll_pct: if completed { 100.0 } else { 40.0 },
            completed_at: completed.then_some(1_700_000_000),
            last_section_id: None,
        }
    }

    fn ids<'a>(topics: &'a [&'a TopicCard]) -> Vec<&'a str> {
        topics.iter().map(|topic| topic.id.as_str()).collect()
    }

    #[test]
    fn sprint_hides_advanced_topic_cards() {
        let curriculum = sample_curriculum();
        assert_eq!(
            ids(&visible_topics(&curriculum, Track::Complete, "")),
            vec!["t01", "t02", "t03"]
        );
        assert_eq!(
            ids(&visible_topics(&curriculum, Track::Sprint, "")),
            vec!["t01", "t02"]
        );
        assert!(
            visible_topics(&curriculum, Track::Sprint, "")
                .iter()
                .all(|topic| !topic.advanced)
        );
        assert_eq!(
            ids(&visible_topics(&curriculum, Track::Sprint, "tries")),
            Vec::<&str>::new()
        );
        assert_eq!(
            ids(&visible_topics(&curriculum, Track::Complete, "tries")),
            vec!["t03"]
        );
    }

    #[test]
    fn filter_matches_title_or_blurb_case_insensitive() {
        let curriculum = sample_curriculum();
        assert_eq!(
            ids(&visible_topics(&curriculum, Track::Complete, "  BIG-o  ")),
            vec!["t01"]
        );
        assert_eq!(
            ids(&visible_topics(&curriculum, Track::Complete, "MERGING")),
            vec!["t02"]
        );
        assert_eq!(
            ids(&visible_topics(&curriculum, Track::Complete, "PREFIX")),
            vec!["t03"]
        );
        assert!(visible_topics(&curriculum, Track::Complete, "nothing here").is_empty());
        assert_eq!(
            ids(&visible_topics(&curriculum, Track::Complete, "   ")),
            vec!["t01", "t02", "t03"]
        );
    }

    #[test]
    fn topic_progress_uses_visible_denominator_in_sprint() {
        let sorting = volume(
            "sorting",
            vec![
                chapter("sorting/a", false),
                chapter("sorting/b", true),
                chapter("sorting/c", false),
            ],
        );
        let rows = vec![progress("sorting/a", true), progress("sorting/b", true)];
        assert_eq!(
            topic_volume_progress(&sorting, &rows, Track::Complete),
            (2, 3, 67)
        );
        assert_eq!(
            topic_volume_progress(&sorting, &rows, Track::Sprint),
            (1, 2, 50)
        );
        assert_eq!(
            topic_volume_progress(&sorting, &[], Track::Complete),
            (0, 3, 0)
        );
        let all = vec![
            progress("sorting/a", true),
            progress("sorting/b", true),
            progress("sorting/c", true),
        ];
        assert_eq!(
            topic_volume_progress(&sorting, &all, Track::Sprint),
            (2, 2, 100)
        );

        let only_advanced = volume("special", vec![chapter("special/adv", true)]);
        assert_eq!(
            topic_volume_progress(&only_advanced, &all, Track::Sprint),
            (0, 0, 0)
        );
    }

    #[test]
    fn topic_action_chapter_uses_first_incomplete_visible_then_first_visible() {
        let sorting = volume(
            "sorting",
            vec![
                chapter("sorting/a", false),
                chapter("sorting/b", true),
                chapter("sorting/c", false),
            ],
        );
        let rows = vec![progress("sorting/a", true)];
        assert_eq!(
            topic_action_chapter(&sorting, &rows, Track::Complete).map(|ch| ch.slug.as_str()),
            Some("sorting/b")
        );
        assert_eq!(
            topic_action_chapter(&sorting, &rows, Track::Sprint).map(|ch| ch.slug.as_str()),
            Some("sorting/c")
        );
        // Incomplete scroll progress without completed_at still counts as incomplete.
        let started = vec![progress("sorting/a", false)];
        assert_eq!(
            topic_action_chapter(&sorting, &started, Track::Sprint).map(|ch| ch.slug.as_str()),
            Some("sorting/a")
        );
        let all_visible = vec![progress("sorting/a", true), progress("sorting/c", true)];
        assert_eq!(
            topic_action_chapter(&sorting, &all_visible, Track::Sprint).map(|ch| ch.slug.as_str()),
            Some("sorting/a")
        );

        let only_advanced = volume("special", vec![chapter("special/adv", true)]);
        assert_eq!(
            topic_action_chapter(&only_advanced, &[], Track::Sprint).map(|ch| ch.slug.as_str()),
            None
        );
        assert_eq!(
            topic_action_chapter(&only_advanced, &[], Track::Complete).map(|ch| ch.slug.as_str()),
            Some("special/adv")
        );
    }

    #[test]
    fn topic_art_path_resolves_under_content_root() {
        let card = topic(
            "t01",
            "Big-O & Complexity",
            "Blurb",
            "foundations",
            "figures/topic-01.svg",
            false,
        );
        assert_eq!(topic_art_path(&card), "content/figures/topic-01.svg");
        let leading_slash = topic(
            "t02",
            "Sorting",
            "Blurb",
            "sorting",
            "/figures/topic-02.svg",
            false,
        );
        assert_eq!(topic_art_path(&leading_slash), "content/figures/topic-02.svg");
    }
}
