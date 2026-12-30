//! Application shell: bootstrap assets, root view, sidebar, top bar.

use std::borrow::Cow;
use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;

use dsa_content::ContentPaths;
use dsa_core::curriculum::{Curriculum, Track};
use dsa_core::sheet::SheetProblem;
use dsa_runner::Language;
use dsa_storage::date::CivilDate;
use dsa_storage::repo::{MistakeTag, Storage};
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::theme::{Theme as ComponentTheme, ThemeMode as ComponentThemeMode};
use gpui_kit::base::StyledExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, AssetSource, Bounds, ClickEvent, Context, ElementId, Entity, FocusHandle,
    FontWeight, Result, Rgba, ScrollHandle, SharedString, Subscription, Text, Window, div, px, rgb,
};

use crate::keymap::{
    CloseOverlay, GoHub, GoLesson, GoMistakes, GoSheet, GoTopics, ToggleQuickRef, ToggleSidebar,
};
use crate::state::{LessonSession, Route, SheetFilter, SplitRatio};
use crate::theme::{FONT_DISPLAY, FONT_SANS, ThemeMode, ThemeTokens};
use crate::views::hub::HeatmapFocus;
use crate::views::lesson::resolve_toc_section;
use crate::views::mistakes::MistakeForm;
use crate::views::topics::TopicFilterState;

pub mod quick_ref;
pub mod sidebar;
pub mod topbar;

/// Disk-backed asset source rooted at the resolved content data root.
pub struct DiskAssets {
    pub paths: ContentPaths,
}

impl AssetSource for DiskAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let relative = path.trim_start_matches('/');
        let full = self.paths.data_root().join(relative);
        match std::fs::read(full) {
            Ok(bytes) => Ok(Some(Cow::Owned(bytes))),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err.into()),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let relative = path.trim_start_matches('/');
        let dir = self.paths.data_root().join(relative);
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(_) => return Ok(vec![]),
        };
        let mut names: Vec<String> = entries
            .filter_map(|entry| entry.ok())
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect();
        names.sort();
        Ok(names.into_iter().map(SharedString::from).collect())
    }
}

pub const OVERLAY_BREAKPOINT: f32 = 820.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarLayout {
    Hidden,
    Docked,
    Overlay,
}

impl SidebarLayout {
    pub fn for_width(width: f32, collapsed: bool, overlay_open: bool) -> Self {
        if width <= OVERLAY_BREAKPOINT {
            if overlay_open {
                SidebarLayout::Overlay
            } else {
                SidebarLayout::Hidden
            }
        } else if collapsed {
            SidebarLayout::Hidden
        } else {
            SidebarLayout::Docked
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RestoredPrefs {
    pub theme: ThemeMode,
    pub track: Track,
    pub sidebar_collapsed: bool,
    pub split_ratio: SplitRatio,
    pub last_route: Route,
}

impl Default for RestoredPrefs {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            track: Track::Complete,
            sidebar_collapsed: false,
            split_ratio: SplitRatio::default(),
            last_route: Route::Hub,
        }
    }
}

fn parse_theme(value: Option<&str>) -> ThemeMode {
    match value.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("light") => ThemeMode::Light,
        _ => ThemeMode::Dark,
    }
}

fn parse_track(value: Option<&str>) -> Track {
    match value.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("sprint") => Track::Sprint,
        _ => Track::Complete,
    }
}

fn parse_bool(value: Option<&str>) -> bool {
    matches!(
        value.map(str::trim).map(str::to_ascii_lowercase).as_deref(),
        Some("true" | "1")
    )
}

fn parse_split_ratio(value: Option<&str>) -> SplitRatio {
    value
        .and_then(|raw| raw.trim().parse::<f32>().ok())
        .map(SplitRatio::new)
        .unwrap_or_default()
}

fn parse_route(value: Option<&str>) -> Route {
    value.and_then(Route::parse).unwrap_or_default()
}

pub fn restore_prefs(storage: &Storage) -> RestoredPrefs {
    let read = |key: &str| storage.get_pref(key).ok().flatten();
    RestoredPrefs {
        theme: parse_theme(read("theme").as_deref()),
        track: parse_track(read("track").as_deref()),
        sidebar_collapsed: parse_bool(read("sidebar_collapsed").as_deref()),
        split_ratio: parse_split_ratio(read("split_ratio").as_deref()),
        last_route: parse_route(read("last_route").as_deref()),
    }
}

pub struct BootData {
    pub paths: ContentPaths,
    pub curriculum: Curriculum,
    pub sheet: Vec<SheetProblem>,
    pub storage: Storage,
    pub prefs: RestoredPrefs,
}

#[allow(dead_code)]
pub struct RustyLeetApp {
    pub(crate) paths: ContentPaths,
    pub(crate) curriculum: Curriculum,
    pub(crate) sheet: Vec<SheetProblem>,
    pub(crate) storage: Storage,
    pub(crate) theme: ThemeMode,
    pub(crate) track: Track,
    pub(crate) route: Route,
    pub(crate) active_chapter: Option<String>,
    pub(crate) sidebar_collapsed: bool,
    pub(crate) overlay_sidebar_open: bool,
    pub(crate) quick_ref_open: bool,
    pub(crate) quick_ref_lang: Language,
    pub(crate) split_ratio: SplitRatio,
    pub(crate) lesson_session: Option<LessonSession>,
    pub(crate) lesson_error: Option<String>,
    pub(crate) lesson_focus_pending: bool,
    pub(crate) lesson_focus_handle: FocusHandle,
    pub(crate) split_focus_handle: FocusHandle,
    pub(crate) lesson_scroll: ScrollHandle,
    pub(crate) lesson_scroll_scheduled: bool,
    pub(crate) lesson_saved_pct: f32,
    pub(crate) lesson_saved_section: Option<String>,
    pub(crate) lesson_completed_recorded: bool,
    pub(crate) playback_token: u64,
    pub(crate) run_token: u64,
    pub(crate) lesson_run_open: bool,
    pub(crate) split_dragging: bool,
    pub(crate) split_drag_start_x: f32,
    pub(crate) split_drag_start_ratio: SplitRatio,
    pub(crate) split_drag_width: f32,
    pub(crate) scrub_bounds: Rc<Cell<Option<Bounds<gpui_kit::Pixels>>>>,
    pub(crate) sheet_filter: SheetFilter,
    pub(crate) sheet_search: Option<Entity<InputState>>,
    pub(crate) topics_filter: TopicFilterState,
    pub(crate) topics_search: Option<Entity<InputState>>,
    pub(crate) mistakes_query: String,
    pub(crate) mistake_form: MistakeForm,
    pub(crate) mistake_topic_input: Option<Entity<InputState>>,
    pub(crate) mistake_problem_input: Option<Entity<InputState>>,
    pub(crate) mistake_note_input: Option<Entity<TextareaState>>,
    pub(crate) mistake_tag_filter: Option<MistakeTag>,
    pub(crate) mistake_error: Option<String>,
    pub(crate) toasts: Vec<String>,
    pub(crate) errors: Vec<String>,
    pub(crate) expanded_volumes: HashSet<String>,
    pub(crate) window_width: f32,
    pub(crate) heatmap_focus: HeatmapFocus,
    pub(crate) heatmap_focus_handle: FocusHandle,
    pub(crate) _subscriptions: Vec<Subscription>,
}

/// Dota 2 tokens mapped onto the gpui-component widget theme (search field).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ComponentPalette {
    pub background: Rgba,
    pub foreground: Rgba,
    pub muted_foreground: Rgba,
    pub border: Rgba,
    pub input: Rgba,
    pub ring: Rgba,
    pub caret: Rgba,
    pub selection: Rgba,
}

pub(crate) fn component_palette(tokens: &ThemeTokens) -> ComponentPalette {
    ComponentPalette {
        background: rgb(tokens.surface),
        foreground: rgb(tokens.ink),
        muted_foreground: rgb(tokens.ink_muted),
        border: rgb(tokens.line),
        input: rgb(tokens.control_border),
        ring: rgb(tokens.accent_text),
        caret: rgb(tokens.accent_text),
        selection: rgb(tokens.accent).opacity(0.35),
    }
}

fn sync_component_theme(mode: ThemeMode, cx: &mut App) {
    let palette = component_palette(&mode.tokens());
    let component_mode = match mode {
        ThemeMode::Dark => ComponentThemeMode::Dark,
        ThemeMode::Light => ComponentThemeMode::Light,
    };
    ComponentTheme::change(component_mode, None, cx);
    ComponentTheme::update(cx, |theme| {
        theme.background = palette.background.into();
        theme.foreground = palette.foreground.into();
        theme.muted_foreground = palette.muted_foreground.into();
        theme.border = palette.border.into();
        theme.input = palette.input.into();
        theme.ring = palette.ring.into();
        theme.caret = palette.caret.into();
        theme.selection = palette.selection.into();
        theme.radius = px(8.);
        theme.font_family = FONT_SANS.into();
        std::sync::Arc::make_mut(&mut theme.highlight_theme)
            .style
            .editor_background = Some(palette.background.into());
    });
}

impl RustyLeetApp {
    pub fn new(data: BootData, cx: &mut Context<Self>) -> Self {
        let mut expanded_volumes = HashSet::new();
        if let Some(first) = data.prefs.track.filtered_volumes(&data.curriculum).first() {
            expanded_volumes.insert(first.slug.clone());
        }
        let today = CivilDate::today_utc();
        sync_component_theme(data.prefs.theme, cx);
        Self {
            paths: data.paths,
            curriculum: data.curriculum,
            sheet: data.sheet,
            storage: data.storage,
            theme: data.prefs.theme,
            track: data.prefs.track,
            route: data.prefs.last_route,
            active_chapter: None,
            sidebar_collapsed: data.prefs.sidebar_collapsed,
            overlay_sidebar_open: false,
            quick_ref_open: false,
            quick_ref_lang: Language::Cpp20,
            split_ratio: data.prefs.split_ratio,
            lesson_session: None,
            lesson_error: None,
            lesson_focus_pending: false,
            lesson_focus_handle: cx.focus_handle(),
            split_focus_handle: cx.focus_handle(),
            lesson_scroll: ScrollHandle::new(),
            lesson_scroll_scheduled: false,
            lesson_saved_pct: 0.0,
            lesson_saved_section: None,
            lesson_completed_recorded: false,
            playback_token: 0,
            run_token: 0,
            lesson_run_open: false,
            split_dragging: false,
            split_drag_start_x: 0.0,
            split_drag_start_ratio: data.prefs.split_ratio,
            split_drag_width: 1.0,
            scrub_bounds: Rc::new(Cell::new(None)),
            sheet_filter: SheetFilter::default(),
            sheet_search: None,
            topics_filter: TopicFilterState::default(),
            topics_search: None,
            mistakes_query: String::new(),
            mistake_form: MistakeForm::default(),
            mistake_topic_input: None,
            mistake_problem_input: None,
            mistake_note_input: None,
            mistake_tag_filter: None,
            mistake_error: None,
            toasts: Vec::new(),
            errors: Vec::new(),
            expanded_volumes,
            window_width: 1280.0,
            heatmap_focus: HeatmapFocus::new(today.year, today),
            heatmap_focus_handle: cx.focus_handle(),
            _subscriptions: Vec::new(),
        }
    }

    pub fn observe_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.window_width = f32::from(window.viewport_size().width);
        let subscription = cx.observe_window_bounds(window, |this, window, cx| {
            this.window_width = f32::from(window.viewport_size().width);
            cx.notify();
        });
        self._subscriptions.push(subscription);
        self.ensure_topics_input(window, cx);
        let _ = self.ensure_sheet_input(window, cx);
    }

    pub(crate) fn persist_pref(&mut self, key: &str, value: &str) {
        if let Err(err) = self.storage.set_pref(key, value) {
            self.errors.push(format!("failed to save {key}: {err:#}"));
        }
    }

    pub(crate) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        if self.window_width <= OVERLAY_BREAKPOINT {
            self.overlay_sidebar_open = !self.overlay_sidebar_open;
        } else {
            self.sidebar_collapsed = !self.sidebar_collapsed;
            let value = if self.sidebar_collapsed { "true" } else { "false" };
            self.persist_pref("sidebar_collapsed", value);
        }
        cx.notify();
    }

    pub(crate) fn collapse_sidebar(&mut self, cx: &mut Context<Self>) {
        if self.window_width <= OVERLAY_BREAKPOINT {
            self.overlay_sidebar_open = false;
        } else {
            self.sidebar_collapsed = true;
            self.persist_pref("sidebar_collapsed", "true");
        }
        cx.notify();
    }

    pub(crate) fn close_overlay(&mut self, cx: &mut Context<Self>) {
        let sidebar = self.overlay_sidebar_open;
        self.overlay_sidebar_open = false;
        let quick_ref = quick_ref::close_on_escape(&mut self.quick_ref_open);
        if sidebar || quick_ref {
            cx.notify();
        }
    }

    pub(crate) fn navigate(&mut self, route: Route, cx: &mut Context<Self>) {
        self.route = route;
        if route == Route::Lesson {
            self.lesson_focus_pending = true;
        } else {
            self.playback_token = self.playback_token.wrapping_add(1);
            if let Some(session) = &mut self.lesson_session {
                session.playing = false;
            }
        }
        self.persist_pref("last_route", route.as_str());
        self.overlay_sidebar_open = false;
        cx.notify();
    }

    pub(crate) fn set_track(&mut self, track: Track, cx: &mut Context<Self>) {
        self.track = track;
        let value = match track {
            Track::Complete => "complete",
            Track::Sprint => "sprint",
        };
        self.persist_pref("track", value);
        if let Some(session) = &mut self.lesson_session {
            let resolved = resolve_toc_section(
                &session.loaded.doc,
                track,
                session.toc_section.as_deref(),
            );
            session.toc_section = resolved.clone();
            self.lesson_saved_section = resolved;
            if let Some(index) = session
                .loaded
                .doc
                .visible_sections(track)
                .iter()
                .position(|section| Some(section.id.as_str()) == session.toc_section.as_deref())
            {
                self.lesson_scroll.scroll_to_item(index);
            }
        }
        cx.notify();
    }

    pub(crate) fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        self.theme = match self.theme {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
        };
        let value = match self.theme {
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
        };
        sync_component_theme(self.theme, cx);
        self.persist_pref("theme", value);
        cx.notify();
    }

    pub(crate) fn toggle_quick_ref(&mut self, cx: &mut Context<Self>) {
        quick_ref::toggle_open(&mut self.quick_ref_open);
        cx.notify();
    }

    pub(crate) fn toggle_volume(&mut self, slug: &str, cx: &mut Context<Self>) {
        if !self.expanded_volumes.remove(slug) {
            self.expanded_volumes.insert(slug.to_string());
        }
        cx.notify();
    }

    pub(crate) fn open_chapter(&mut self, slug: &str, cx: &mut Context<Self>) {
        self.active_chapter = Some(slug.to_string());
        self.route = Route::Lesson;
        self.persist_pref("last_route", Route::Lesson.as_str());
        self.overlay_sidebar_open = false;
        self.load_active_lesson(cx);
    }

    fn render_current_view(
        &mut self,
        tokens: &ThemeTokens,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match self.route {
            Route::Hub => self.render_hub(tokens, cx),
            Route::Topics => self.render_topics(tokens, window, cx),
            Route::Sheet => self.render_sheet(tokens, window, cx),
            Route::Mistakes => self.render_mistakes(tokens, window, cx),
            Route::Lesson => {
                if self.active_chapter.is_some()
                    && self.lesson_session.is_none()
                    && self.lesson_error.is_none()
                {
                    self.load_active_lesson(cx);
                }
                if self.lesson_session.is_some() {
                    if self.lesson_focus_pending {
                        self.lesson_focus_pending = false;
                        window.focus(&self.lesson_focus_handle, cx);
                    }
                    self.render_lesson(tokens, cx)
                } else if let Some(error) = self.lesson_error.clone() {
                    let retry_hover_bg = rgb(tokens.surface_2);
                    div()
                        .id("lesson-load-error")
                        .size_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(12.))
                        .p(px(28.))
                        .child(
                            div()
                                .font_family(FONT_DISPLAY)
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(20.))
                                .text_color(rgb(tokens.ink))
                                .child(text_label(
                                    "lesson-load-error-title",
                                    "Could not load this lesson",
                                )),
                        )
                        .child(
                            div()
                                .max_w(px(560.))
                                .font_family(crate::theme::FONT_MONO)
                                .text_size(px(12.))
                                .text_color(rgb(tokens.ink_secondary))
                                .child(text_label("lesson-load-error-text", error)),
                        )
                        .child(
                            div()
                                .id("lesson-load-retry")
                                .role(gpui_kit::Role::Button)
                                .aria_label("Retry loading lesson")
                                .h_flex()
                                .justify_center()
                                .h(px(34.))
                                .px(px(14.))
                                .rounded(px(8.))
                                .border_1()
                                .border_color(rgb(tokens.control_border))
                                .bg(rgb(tokens.surface))
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(tokens.ink_secondary))
                                .cursor_pointer()
                                .hover(move |style| style.bg(retry_hover_bg))
                                .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                                    this.lesson_error = None;
                                    this.load_active_lesson(cx);
                                }))
                                .child(text_label("lesson-load-retry-label", "Retry")),
                        )
                        .into_any_element()
                } else {
                    placeholder_view(
                        tokens,
                        "Select a lesson",
                        "Choose a chapter from the sidebar course tree.",
                    )
                }
            }
        }
    }

}

pub(crate) fn text_label(
    id: impl Into<SharedString>,
    value: impl Into<SharedString>,
) -> Text {
    Text::new(ElementId::from(id.into()), value.into())
}

fn placeholder_view(tokens: &ThemeTokens, title: &str, subtitle: &str) -> AnyElement {
    div()
        .id("placeholder-view")
        .size_full()
        .overflow_y_scroll()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .p(px(28.))
                .child(
                    div()
                        .font_family(FONT_DISPLAY)
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(28.))
                        .text_color(rgb(tokens.ink))
                        .child(text_label("view-title", title.to_string())),
                )
                .child(
                    div()
                        .text_size(px(14.))
                        .text_color(rgb(tokens.ink_secondary))
                        .child(text_label("view-subtitle", subtitle.to_string())),
                ),
        )
        .into_any_element()
}

impl Render for RustyLeetApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.window_width = f32::from(window.viewport_size().width);
        let tokens = self.theme.tokens();
        let layout = SidebarLayout::for_width(
            self.window_width,
            self.sidebar_collapsed,
            self.overlay_sidebar_open,
        );

        let sidebar = self.render_sidebar(&tokens, layout, cx);
        let topbar = self.render_topbar(&tokens, cx);
        let view = self.render_current_view(&tokens, window, cx);

        let main_column = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .child(topbar)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_hidden()
                    .bg(rgb(tokens.bg))
                    .child(view),
            );

        let scrim_color = rgb(0x000000).alpha(0.55);
        let scrim = div()
            .id("sidebar-scrim")
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .right(px(0.))
            .bottom(px(0.))
            .bg(scrim_color)
            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                this.overlay_sidebar_open = false;
                cx.notify();
            }));

        let root = div()
            .relative()
            .size_full()
            .bg(rgb(tokens.bg))
            .text_color(rgb(tokens.ink))
            .font_family(FONT_SANS)
            .text_size(px(14.))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _window, cx| {
                this.toggle_sidebar(cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleQuickRef, _window, cx| {
                this.toggle_quick_ref(cx)
            }))
            .on_action(cx.listener(|this, _: &CloseOverlay, _window, cx| {
                this.close_overlay(cx)
            }))
            .on_action(cx.listener(|this, _: &GoHub, _window, cx| {
                this.navigate(Route::Hub, cx)
            }))
            .on_action(cx.listener(|this, _: &GoTopics, _window, cx| {
                this.navigate(Route::Topics, cx)
            }))
            .on_action(cx.listener(|this, _: &GoLesson, _window, cx| {
                this.navigate(Route::Lesson, cx)
            }))
            .on_action(cx.listener(|this, _: &GoSheet, _window, cx| {
                this.navigate(Route::Sheet, cx)
            }))
            .on_action(cx.listener(|this, _: &GoMistakes, _window, cx| {
                this.navigate(Route::Mistakes, cx)
            }));

        let mut content = match layout {
            SidebarLayout::Docked => root.flex().flex_row().child(sidebar).child(main_column),
            SidebarLayout::Hidden => root.flex().child(main_column),
            SidebarLayout::Overlay => root
                .flex()
                .child(main_column)
                .child(scrim)
                .child(sidebar),
        };

        if self.quick_ref_open {
            let quick_ref_scrim = div()
                .id("quick-ref-scrim")
                .absolute()
                .top(px(0.))
                .left(px(0.))
                .right(px(0.))
                .bottom(px(0.))
                .bg(scrim_color)
                .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                    if quick_ref::close_on_escape(&mut this.quick_ref_open) {
                        cx.notify();
                    }
                }));
            let drawer = self.render_quick_ref(&tokens, cx);
            content = content.child(quick_ref_scrim).child(drawer);
        }
        content.into_any_element()
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use dsa_storage::repo::Storage;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[test]
    fn sidebar_layout_breakpoint() {
        assert_eq!(
            SidebarLayout::for_width(820.0, false, true),
            SidebarLayout::Overlay
        );
        assert_eq!(
            SidebarLayout::for_width(820.0, false, false),
            SidebarLayout::Hidden
        );
        assert_eq!(
            SidebarLayout::for_width(821.0, false, false),
            SidebarLayout::Docked
        );
        assert_eq!(
            SidebarLayout::for_width(821.0, true, false),
            SidebarLayout::Hidden
        );
        assert_eq!(
            SidebarLayout::for_width(1200.0, true, true),
            SidebarLayout::Hidden
        );
    }

    #[test]
    fn restore_prefs_maps_valid_and_invalid_values() {
        let storage = Storage::open_in_memory().unwrap();
        let defaults = restore_prefs(&storage);
        assert_eq!(defaults, RestoredPrefs::default());
        assert_eq!(defaults.theme, ThemeMode::Dark);
        assert_eq!(defaults.track, Track::Complete);
        assert!(!defaults.sidebar_collapsed);
        assert!((defaults.split_ratio.as_f32() - 0.48).abs() < 1e-6);
        assert_eq!(defaults.last_route, Route::Hub);

        storage.set_pref("theme", "light").unwrap();
        storage.set_pref("track", "sprint").unwrap();
        storage.set_pref("sidebar_collapsed", "true").unwrap();
        storage.set_pref("split_ratio", "0.55").unwrap();
        storage.set_pref("last_route", "sheet").unwrap();
        let restored = restore_prefs(&storage);
        assert_eq!(restored.theme, ThemeMode::Light);
        assert_eq!(restored.track, Track::Sprint);
        assert!(restored.sidebar_collapsed);
        assert!((restored.split_ratio.as_f32() - 0.55).abs() < 1e-6);
        assert_eq!(restored.last_route, Route::Sheet);

        storage.set_pref("theme", "neon").unwrap();
        storage.set_pref("track", "turbo").unwrap();
        storage.set_pref("sidebar_collapsed", "maybe").unwrap();
        storage.set_pref("split_ratio", "not-a-number").unwrap();
        storage.set_pref("last_route", "settings").unwrap();
        assert_eq!(restore_prefs(&storage), RestoredPrefs::default());
    }

    #[test]
    fn component_palette_maps_dota_tokens_without_default_blue() {
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let tokens = mode.tokens();
            let palette = component_palette(&tokens);
            assert_eq!(palette.background, rgb(tokens.surface));
            assert_eq!(palette.foreground, rgb(tokens.ink));
            assert_eq!(palette.muted_foreground, rgb(tokens.ink_muted));
            assert_eq!(palette.border, rgb(tokens.line));
            assert_eq!(palette.input, rgb(tokens.control_border));
            assert_eq!(palette.ring, rgb(tokens.accent_text));
            assert_eq!(palette.caret, rgb(tokens.accent_text));
            assert_eq!(palette.selection, rgb(tokens.accent).opacity(0.35));
        }
    }

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    struct TempRoot {
        path: PathBuf,
    }

    impl TempRoot {
        fn new(tag: &str) -> Self {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "rustyleet-app-{tag}-{}-{id}",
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
    fn disk_assets_load_and_list() {
        let root = TempRoot::new("assets");
        let icons = root.path.join("icons").join("svg");
        std::fs::create_dir_all(&icons).unwrap();
        std::fs::write(icons.join("b.svg"), b"<svg>b</svg>").unwrap();
        std::fs::write(icons.join("a.svg"), b"<svg>a</svg>").unwrap();

        let assets = DiskAssets {
            paths: ContentPaths::new(root.path.clone()),
        };
        let bytes = assets.load("icons/svg/a.svg").unwrap().unwrap();
        assert_eq!(&*bytes, b"<svg>a</svg>");
        assert!(assets.load("icons/svg/missing.svg").unwrap().is_none());
        assert_eq!(
            assets.list("icons/svg").unwrap(),
            vec![SharedString::from("a.svg"), SharedString::from("b.svg")]
        );
        assert!(assets.list("does/not/exist").unwrap().is_empty());
    }

    #[test]
    fn disk_assets_loads_full_color_brand_logo() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let assets = DiskAssets {
            paths: ContentPaths::new(root),
        };
        let bytes = assets
            .load("assets/brand/rustyleet-logo.svg")
            .unwrap()
            .unwrap();
        let svg = String::from_utf8_lossy(&bytes);
        assert!(svg.trim_start().starts_with("<svg"));
        assert!(svg.contains("rl-bg"));
    }
}
