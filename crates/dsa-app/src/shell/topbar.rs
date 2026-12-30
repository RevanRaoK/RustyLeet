//! Unified 54px top bar: sidebar toggle, breadcrumb, workspace nav, Quick-Ref, theme.

use gpui_kit::base::StyledExt as _;
use gpui_kit::prelude::*;
use gpui_kit::text;
use gpui_kit::{
    AnyElement, ClickEvent, Context, FontWeight, Role, div, px, rgb, svg,
};

use crate::shell::{OVERLAY_BREAKPOINT, RustyLeetApp, text_label};
use crate::state::Route;
use crate::theme::{FONT_MONO, ThemeMode, ThemeTokens, focus_ring};

impl RustyLeetApp {
    fn breadcrumb_parts(&self) -> (String, String) {
        let breadcrumb = match self.route {
            Route::Hub => "RustyLeet / Study Hub".to_string(),
            Route::Topics => "RustyLeet / Topics".to_string(),
            Route::Sheet => "RustyLeet / DSA Sheet".to_string(),
            Route::Mistakes => "RustyLeet / Mistake Log".to_string(),
            Route::Lesson => self
                .active_chapter
                .as_deref()
                .and_then(|slug| self.curriculum.find_chapter(slug))
                .map(|(volume, chapter)| format!("{} / {}", volume.title, chapter.title))
                .unwrap_or_else(|| "RustyLeet / Select a lesson".to_string()),
        };
        match breadcrumb.rsplit_once(" / ") {
            Some((lead, leaf)) => (format!("{lead} / "), leaf.to_string()),
            None => (String::new(), breadcrumb),
        }
    }

    pub(super) fn render_topbar(
        &mut self,
        tokens: &ThemeTokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (crumb_lead, crumb_leaf) = self.breadcrumb_parts();
        let sidebar_visible = if self.window_width <= OVERLAY_BREAKPOINT {
            self.overlay_sidebar_open
        } else {
            !self.sidebar_collapsed
        };
        let sidebar_label = if sidebar_visible {
            "Close sidebar"
        } else {
            "Open sidebar"
        };
        let icon_hover_bg = rgb(tokens.surface_2);
        let ring_color = rgb(tokens.accent_text);

        let sidebar_toggle = div()
            .id("topbar-sidebar-toggle")
            .role(Role::Button)
            .aria_label(sidebar_label)
            .aria_expanded(sidebar_visible)
            .size(px(34.))
            .h_flex()
            .justify_center()
            .rounded(px(6.))
            .tab_index(0)
            .cursor_pointer()
            .hover(move |style| style.bg(icon_hover_bg))
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                this.toggle_sidebar(cx)
            }))
            .child(
                svg()
                    .path("icons/svg/sidebar-toggle.svg")
                    .size(px(16.))
                    .text_color(rgb(tokens.ink_secondary)),
            );

        let left = div()
            .h_flex()
            .gap(px(10.))
            .min_w(px(0.))
            .child(sidebar_toggle)
            .child(
                div()
                    .h_flex()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(rgb(tokens.ink_muted))
                            .whitespace_nowrap()
                            .child(text_label("breadcrumb-lead", crumb_lead)),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(tokens.ink))
                            .whitespace_nowrap()
                            .child(text_label("breadcrumb-leaf", crumb_leaf)),
                    ),
            );

        let topics_count = self.track.filtered_topics(&self.curriculum).len();
        let sheet_count = self.sheet.len();
        let unresolved_mistakes = self
            .storage
            .list_mistakes()
            .map(|mistakes| {
                mistakes
                    .iter()
                    .filter(|mistake| mistake.resolved_at.is_none())
                    .count()
            })
            .unwrap_or(0);

        let nav_items: [(Route, &str, &str, Option<String>); 5] = [
            (Route::Hub, "Hub", "icons/svg/hub.svg", None),
            (
                Route::Topics,
                "Topics",
                "icons/svg/topics.svg",
                Some(topics_count.to_string()),
            ),
            (Route::Lesson, "Lesson", "icons/svg/lesson.svg", None),
            (
                Route::Sheet,
                "Sheet",
                "icons/svg/sheet.svg",
                Some(sheet_count.to_string()),
            ),
            (
                Route::Mistakes,
                "Mistakes",
                "icons/svg/warning-pitfall.svg",
                Some(unresolved_mistakes.to_string()),
            ),
        ];
        let active_bg = rgb(tokens.accent);
        let active_fg = rgb(0xFFFFFF);
        let idle_bg = rgb(tokens.surface);
        let idle_fg = rgb(tokens.ink_secondary);
        let hover_bg = rgb(tokens.surface_2);
        let mut nav = div()
            .id("topbar-nav")
            .role(Role::TabList)
            .aria_label("Workspace views")
            .h_flex()
            .gap(px(2.))
            .p(px(3.))
            .rounded_full()
            .bg(rgb(tokens.surface))
            .border_1()
            .border_color(rgb(tokens.line));
        for (route, title, icon, counter) in nav_items {
            let active = self.route == route;
            let bg = if active { active_bg } else { idle_bg };
            let fg = if active { active_fg } else { idle_fg };
            let hover = if active { active_bg } else { hover_bg };
            let weight = if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight(500.0)
            };
            let mut button = div()
                .id(format!("nav-{}", route.as_str()))
                .role(Role::Tab)
                .aria_label(title)
                .aria_selected(active)
                .min_h(px(30.))
                .h_flex()
                .gap(px(5.))
                .px(px(11.))
                .rounded_full()
                .bg(bg)
                .text_size(px(13.))
                .font_weight(weight)
                .text_color(fg)
                .whitespace_nowrap()
                .tab_index(0)
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                    this.navigate(route, cx)
                }))
                .child(svg().path(icon).size(px(13.)).text_color(fg))
                .child(text_label(format!("nav-label-{}", route.as_str()), title));
            if let Some(count) = counter {
                button = button.child(
                    div()
                        .font_family(FONT_MONO)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(12.))
                        .text_color(fg)
                        .opacity(0.8)
                        .child(text_label(format!("nav-count-{}", route.as_str()), count)),
                );
            }
            nav = nav.child(button);
        }

        let kbd_hint = if cfg!(target_os = "macos") {
            "Cmd+/"
        } else {
            "Ctrl+/"
        };
        let quick_active = self.quick_ref_open;
        let quick_bg = if quick_active {
            rgb(tokens.surface_2)
        } else {
            rgb(tokens.surface)
        };
        let quick_hover_bg = rgb(tokens.surface_2);
        let quick_border = if quick_active {
            rgb(tokens.accent_text)
        } else {
            rgb(tokens.control_border)
        };
        let quick_hover_border = rgb(tokens.accent_text);
        let quick_button = div()
            .id("quick-ref-toggle")
            .role(Role::Button)
            .aria_label("Toggle Quick-Reference drawer")
            .aria_expanded(quick_active)
            .aria_keyshortcuts(kbd_hint)
            .h(px(36.))
            .h_flex()
            .gap(px(6.))
            .px(px(11.))
            .rounded_full()
            .bg(quick_bg)
            .border_1()
            .border_color(quick_border)
            .text_size(px(13.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(tokens.ink_secondary))
            .whitespace_nowrap()
            .tab_index(0)
            .cursor_pointer()
            .hover(move |style| {
                style.bg(quick_hover_bg).border_color(quick_hover_border)
            })
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                this.toggle_quick_ref(cx)
            }))
            .child(
                svg()
                    .path("icons/svg/search.svg")
                    .size(px(14.))
                    .text_color(rgb(tokens.ink_secondary)),
            )
            .child(text!("Quick-Ref"))
            .child(
                div()
                    .font_family(FONT_MONO)
                    .text_size(px(12.))
                    .text_color(rgb(tokens.ink_muted))
                    .px(px(5.))
                    .rounded(px(4.))
                    .bg(rgb(tokens.surface_2))
                    .child(text_label("quick-ref-kbd", kbd_hint)),
            );

        let (theme_icon, theme_label) = match self.theme {
            ThemeMode::Dark => ("icons/svg/sun.svg", "Switch to light mode"),
            ThemeMode::Light => ("icons/svg/moon.svg", "Switch to dark mode"),
        };
        let theme_hover_bg = rgb(tokens.surface_2);
        let theme_hover_border = rgb(tokens.ink_secondary);
        let theme_button = div()
            .id("theme-toggle")
            .role(Role::Button)
            .aria_label(theme_label)
            .size(px(36.))
            .h_flex()
            .justify_center()
            .rounded_full()
            .bg(rgb(tokens.surface))
            .border_1()
            .border_color(rgb(tokens.control_border))
            .tab_index(0)
            .cursor_pointer()
            .hover(move |style| {
                style.bg(theme_hover_bg).border_color(theme_hover_border)
            })
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| this.toggle_theme(cx)))
            .child(
                svg()
                    .path(theme_icon)
                    .size(px(16.))
                    .text_color(rgb(tokens.ink_secondary)),
            );

        let right = div()
            .h_flex()
            .gap(px(8.))
            .flex_shrink_0()
            .child(nav)
            .child(quick_button)
            .child(theme_button);

        div()
            .h(px(54.))
            .flex_shrink_0()
            .h_flex()
            .justify_between()
            .gap(px(12.))
            .px(px(16.))
            .bg(rgb(tokens.bg))
            .border_b_1()
            .border_color(rgb(tokens.line))
            .child(left)
            .child(right)
            .into_any_element()
    }
}
