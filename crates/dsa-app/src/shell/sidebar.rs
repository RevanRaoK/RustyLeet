//! Course rail (sidebar): brand, track switch, course tree, local-runner footer.

use std::collections::HashSet;

use dsa_core::curriculum::Track;
use gpui_kit::base::StyledExt as _;
use gpui_kit::prelude::*;
use gpui_kit::text;
use gpui_kit::{
    AnyElement, ClickEvent, Context, Div, FontWeight, Radians, Role, Transformation,
    div, img, px, rgb, svg,
};

use crate::shell::{RustyLeetApp, SidebarLayout, text_label};
use crate::theme::{FONT_DISPLAY, FONT_MONO, ThemeTokens, focus_ring};

impl RustyLeetApp {
    fn completed_chapters(&self) -> HashSet<String> {
        self.storage
            .all_progress()
            .map(|rows| {
                rows.into_iter()
                    .filter(|progress| progress.completed_at.is_some())
                    .map(|progress| progress.chapter_slug)
                    .collect()
            })
            .unwrap_or_default()
    }

    pub(crate) fn render_track_switch(
        &self,
        tokens: &ThemeTokens,
        cx: &mut Context<Self>,
        id_prefix: &str,
    ) -> Div {
        let ring_color = rgb(tokens.accent_text);
        let active_bg = rgb(tokens.accent);
        let active_fg = rgb(0xFFFFFF);
        let idle_fg = rgb(tokens.ink_secondary);
        let idle_bg = rgb(tokens.surface);
        let hover_bg = rgb(tokens.surface_2);
        let mut switch = div()
            .flex()
            .flex_row()
            .gap(px(2.))
            .p(px(3.))
            .rounded(px(9.))
            .bg(rgb(tokens.surface))
            .border_1()
            .border_color(rgb(tokens.line));
        for (track, label, suffix) in [
            (Track::Complete, "Complete", "complete"),
            (Track::Sprint, "Sprint", "sprint"),
        ] {
            let id = format!("{id_prefix}-track-{suffix}");
            let active = self.track == track;
            let bg = if active { active_bg } else { idle_bg };
            let fg = if active { active_fg } else { idle_fg };
            let hover = if active { active_bg } else { hover_bg };
            let button = div()
                .id(id.clone())
                .role(Role::Button)
                .aria_label(label)
                .aria_selected(active)
                .flex_1()
                .min_h(px(32.))
                .h_flex()
                .justify_center()
                .px(px(8.))
                .rounded(px(6.))
                .bg(bg)
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(fg)
                .tab_index(0)
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                    this.set_track(track, cx)
                }))
                .child(text_label(format!("{id}-label"), label));
            switch = switch.child(button);
        }
        switch
    }

    pub(super) fn render_sidebar(
        &mut self,
        tokens: &ThemeTokens,
        layout: SidebarLayout,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ring_color = rgb(tokens.accent_text);
        let volumes = self.track.filtered_volumes(&self.curriculum);
        let completed_set = self.completed_chapters();
        let visible_total: usize = volumes.iter().map(|volume| volume.chapters.len()).sum();
        let completed_count = volumes
            .iter()
            .flat_map(|volume| volume.chapters.iter())
            .filter(|chapter| completed_set.contains(&chapter.slug))
            .count();
        let active_chapter = self.active_chapter.clone();
        let expanded = self.expanded_volumes.clone();
        let track_switch = self.render_track_switch(tokens, cx, "sidebar");

        // GPUI `svg()` is a single-color mask; use full-color image decoding for the brand badge.
        let logo = img("assets/brand/rustyleet-logo.svg")
            .w(px(30.))
            .h(px(30.))
            .flex_shrink_0();
        let collapse_label = if layout == SidebarLayout::Overlay {
            "Close sidebar"
        } else {
            "Collapse sidebar"
        };
        let collapse_hover_bg = rgb(tokens.surface_2);
        let header = div()
            .h_flex()
            .flex_shrink_0()
            .h(px(54.))
            .pl(px(13.))
            .pr(px(10.))
            .justify_between()
            .border_b_1()
            .border_color(rgb(tokens.line))
            .child(
                div()
                    .h_flex()
                    .gap(px(9.))
                    .child(logo)
                    .child(
                        div()
                            .font_family(FONT_DISPLAY)
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(17.))
                            .text_color(rgb(tokens.ink))
                            .child(text!("RustyLeet")),
                    ),
            )
            .child(
                div()
                    .id("sidebar-collapse")
                    .role(Role::Button)
                    .aria_label(collapse_label)
                    .size(px(34.))
                    .h_flex()
                    .justify_center()
                    .rounded(px(6.))
                    .tab_index(0)
                    .cursor_pointer()
                    .hover(move |style| style.bg(collapse_hover_bg))
                    .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                    .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                        this.collapse_sidebar(cx)
                    }))
                    .child(
                        svg()
                            .path("icons/svg/sidebar-toggle.svg")
                            .size(px(16.))
                            .text_color(rgb(tokens.ink_secondary)),
                    ),
            );

        let mut course_tree = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .px(px(10.))
            .py(px(14.))
            .flex_1()
            .min_h(px(0.))
            .id("sidebar-course-scroll")
            .overflow_y_scroll()
            .child(div().px(px(2.)).child(track_switch))
            .child(
                div()
                    .h_flex()
                    .justify_between()
                    .px(px(10.))
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .font_weight(FontWeight::MEDIUM)
                            .text_size(px(12.))
                            .text_color(rgb(tokens.ink_muted))
                            .child(text!("COURSE")),
                    )
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .text_size(px(12.))
                            .text_color(rgb(tokens.ink_muted))
                            .child(text_label(
                                "sidebar-course-progress",
                                format!("{completed_count} / {visible_total}"),
                            )),
                    ),
            );

        for volume in volumes {
            let is_open = expanded.contains(&volume.slug);
            let volume_slug = volume.slug.clone();
            let chevron_color = rgb(tokens.ink_muted);
            let hover_bg = rgb(tokens.surface_2);
            let chevron = if is_open {
                svg()
                    .path("icons/svg/chevron-right.svg")
                    .size(px(13.))
                    .text_color(chevron_color)
                    .with_transformation(Transformation::rotate(Radians(
                        std::f32::consts::FRAC_PI_2,
                    )))
            } else {
                svg()
                    .path("icons/svg/chevron-right.svg")
                    .size(px(13.))
                    .text_color(chevron_color)
            };
            let volume_title = volume.title.clone();
            let volume_header = div()
                .id(format!("volume-{}", volume.slug))
                .role(Role::Button)
                .aria_label(format!("Toggle volume {}", volume.title))
                .aria_expanded(is_open)
                .w_full()
                .min_h(px(34.))
                .h_flex()
                .justify_between()
                .px(px(8.))
                .py(px(5.))
                .rounded(px(6.))
                .tab_index(0)
                .cursor_pointer()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(tokens.ink))
                .hover(move |style| style.bg(hover_bg))
                .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                    this.toggle_volume(&volume_slug, cx)
                }))
                .child(
                    div().h_flex().gap(px(7.)).min_w(px(0.)).child(chevron).child(
                        text_label(format!("volume-label-{}", volume.slug), volume_title),
                    ),
                );

            let mut volume_column = div().flex().flex_col().gap(px(3.)).child(volume_header);

            if is_open {
                let mut list = div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .pl(px(12.))
                    .ml(px(11.))
                    .pt(px(2.))
                    .pb(px(6.))
                    .border_l_1()
                    .border_color(rgb(tokens.line));
                for chapter in &volume.chapters {
                    let is_done = completed_set.contains(&chapter.slug);
                    let is_active = active_chapter.as_deref() == Some(chapter.slug.as_str());
                    let chapter_slug = chapter.slug.clone();
                    let row_bg = if is_active {
                        rgb(tokens.accent).opacity(0.20)
                    } else {
                        rgb(tokens.bg_rail)
                    };
                    let row_hover_bg = if is_active {
                        rgb(tokens.accent).opacity(0.26)
                    } else {
                        rgb(tokens.surface_2)
                    };
                    let row_fg = if is_active {
                        rgb(tokens.accent_text)
                    } else {
                        rgb(tokens.ink_secondary)
                    };
                    let mark = if is_done {
                        svg()
                            .path("icons/svg/check.svg")
                            .size(px(13.))
                            .text_color(rgb(tokens.success))
                    } else {
                        svg()
                            .path("icons/svg/circle-todo.svg")
                            .size(px(13.))
                            .text_color(rgb(tokens.ink_muted))
                    };
                    let mut row = div()
                        .id(format!("chapter-{}", chapter.slug))
                        .role(Role::Button)
                        .aria_label(format!("Open lesson {}", chapter.title))
                        .aria_selected(is_active)
                        .w_full()
                        .min_h(px(32.))
                        .h_flex()
                        .justify_between()
                        .gap(px(6.))
                        .px(px(9.))
                        .py(px(4.))
                        .rounded(px(6.))
                        .bg(row_bg)
                        .text_size(px(13.))
                        .text_color(row_fg)
                        .tab_index(0)
                        .cursor_pointer()
                        .hover(move |style| style.bg(row_hover_bg))
                        .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                            this.open_chapter(&chapter_slug, cx)
                        }))
                        .child(
                            div()
                                .h_flex()
                                .flex_1()
                                .min_w(px(0.))
                                .gap(px(7.))
                                .child(mark)
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .when(is_active, |el| {
                                            el.font_weight(FontWeight::SEMIBOLD)
                                        })
                                        .child(text_label(
                                            format!("chapter-label-{}", chapter.slug),
                                            chapter.title.clone(),
                                        )),
                                ),
                        );
                    if chapter.advanced {
                        row = row.child(
                            div()
                                .flex_shrink_0()
                                .font_family(FONT_MONO)
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(12.))
                                .px(px(6.))
                                .rounded(px(4.))
                                .border_1()
                                .border_color(rgb(tokens.warn).opacity(0.38))
                                .bg(rgb(tokens.warn).opacity(0.14))
                                .text_color(rgb(tokens.warn))
                                .child(text_label(format!("adv-{}", chapter.slug), "ADV")),
                        );
                    }
                    list = list.child(row);
                }
                volume_column = volume_column.child(list);
            }
            course_tree = course_tree.child(volume_column);
        }

        let footer = div()
            .h_flex()
            .flex_shrink_0()
            .gap(px(7.))
            .px(px(14.))
            .py(px(10.))
            .border_t_1()
            .border_color(rgb(tokens.line))
            .text_size(px(12.))
            .text_color(rgb(tokens.ink_muted))
            .child(
                svg()
                    .path("icons/svg/shield-local.svg")
                    .size(px(14.))
                    .text_color(rgb(tokens.ink_muted)),
            )
            .child(text!("Local runner (not sandboxed)"));

        let mut sidebar = div()
            .flex()
            .flex_col()
            .h_full()
            .w(px(244.))
            .flex_shrink_0()
            .overflow_hidden()
            .bg(rgb(tokens.bg_rail))
            .border_r_1()
            .border_color(rgb(tokens.line))
            .child(header)
            .child(course_tree)
            .child(footer);

        if layout == SidebarLayout::Overlay {
            sidebar = sidebar
                .absolute()
                .top(px(0.))
                .left(px(0.))
                .bottom(px(0.));
        }
        sidebar.into_any_element()
    }
}
