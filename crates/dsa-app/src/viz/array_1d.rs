//! Array1D visualizer: bars scaled from values with non-color state cues.

use dsa_core::trace::Array1DStep;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, div, px, rgb};

use crate::theme::{FONT_MONO, ThemeTokens};
use crate::viz::{VizPalette, dot_grid_canvas, empty_note, state_badge};

pub const CHART_WIDTH: f32 = 640.0;
pub const CHART_HEIGHT: f32 = 128.0;
pub const AUX_HEIGHT: f32 = 56.0;
const TOP_PAD: f32 = 26.0;
const INDEX_TOP: f32 = TOP_PAD + CHART_HEIGHT + 20.0;
const CHART_TOTAL: f32 = TOP_PAD + CHART_HEIGHT + 64.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarGeom {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarState {
    Normal,
    Active,
    Compare,
    Sorted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarCues {
    pub state: BarState,
    pub dashed: bool,
    pub tag: &'static str,
    pub markers: Vec<String>,
}

/// Deterministic bar geometry. Zero is inside the value range, so negative
/// values extend below the baseline and positives above it.
pub fn array_bars_layout(values: &[i64], width: f32, height: f32) -> Vec<BarGeom> {
    if values.is_empty()
        || !width.is_finite()
        || !height.is_finite()
        || width <= 0.0
        || height <= 0.0
    {
        return Vec::new();
    }
    let n = values.len();
    let raw_gap = (width / n as f32 * 0.15).clamp(1.0, 6.0);
    let mut gap = raw_gap;
    let mut bar_w = (width - gap * (n.saturating_sub(1)) as f32) / n as f32;
    if bar_w < 1.0 {
        gap = 0.0;
        bar_w = width / n as f32;
    }
    let lo = values.iter().copied().min().unwrap_or(0).min(0) as f64;
    let hi = values.iter().copied().max().unwrap_or(0).max(0) as f64;
    let span = (hi - lo).max(f64::EPSILON);
    let height_f = height as f64;
    let baseline = (height_f * (hi / span)) as f32;
    let mut bars = Vec::with_capacity(n);
    for (index, &value) in values.iter().enumerate() {
        let x = index as f32 * (bar_w + gap);
        let scaled = ((value as f64 - lo) / span * height_f) as f32;
        let top = height - scaled;
        let (y, h) = if value >= 0 {
            (top, baseline - top)
        } else {
            (baseline, top - baseline)
        };
        bars.push(BarGeom {
            x,
            y,
            w: bar_w,
            h: h.max(0.0),
        });
    }
    bars
}

fn sorted_prefix(step: &Array1DStep) -> usize {
    step.markers
        .get("sorted")
        .copied()
        .unwrap_or(0)
        .min(step.array.len())
}

/// Convention: marker key `"sorted"` holds the sorted prefix length; pointer
/// markers (`l`, `r`, `i`, `j`, ...) hold bar indices.
pub fn bar_state(step: &Array1DStep, index: usize) -> BarState {
    if index >= step.array.len() {
        return BarState::Normal;
    }
    if step.compare.is_some_and(|pair| pair.contains(&index)) {
        return BarState::Compare;
    }
    if step.active.contains(&index) {
        return BarState::Active;
    }
    if index < sorted_prefix(step) {
        return BarState::Sorted;
    }
    BarState::Normal
}

pub fn bar_cues(step: &Array1DStep, index: usize) -> BarCues {
    let state = bar_state(step, index);
    let tag = match state {
        BarState::Normal => "",
        BarState::Active => "set",
        BarState::Compare => "cmp",
        BarState::Sorted => "ok",
    };
    let markers = step
        .markers
        .iter()
        .filter(|(name, pos)| name.as_str() != "sorted" && **pos == index)
        .map(|(name, _)| name.clone())
        .collect();
    BarCues {
        state,
        dashed: state == BarState::Compare,
        tag,
        markers,
    }
}

pub fn bar_label(cues: &BarCues) -> String {
    let mut parts: Vec<&str> = cues.markers.iter().map(String::as_str).collect();
    if !cues.tag.is_empty() {
        parts.push(cues.tag);
    }
    parts.join("·")
}

fn state_colors(state: BarState, palette: &VizPalette) -> (u32, u32) {
    match state {
        BarState::Normal => (palette.surface_2, palette.border),
        BarState::Active => (palette.active, palette.active),
        BarState::Compare => (palette.surface_2, palette.compare),
        BarState::Sorted => (palette.sorted, palette.sorted),
    }
}

fn tag_color(state: BarState, palette: &VizPalette) -> u32 {
    match state {
        BarState::Normal => palette.ink_secondary,
        BarState::Active => palette.write,
        BarState::Compare => palette.compare,
        BarState::Sorted => palette.sorted,
    }
}

fn clamp_label_span(anchor_x: f32, anchor_w: f32, desired_w: f32) -> (f32, f32) {
    let width = desired_w.clamp(0.0, CHART_WIDTH);
    let centered = anchor_x + (anchor_w - width) / 2.0;
    let max_left = (CHART_WIDTH - width).max(0.0);
    (centered.clamp(0.0, max_left), width)
}

pub fn chip_width_for_label(label: &str, bar_w: f32) -> f32 {
    let text_width = label.chars().count() as f32 * 7.5 + 16.0;
    text_width.max(52.0).max(bar_w).clamp(0.0, CHART_WIDTH)
}

fn render_aux(aux: &[i64], palette: &VizPalette) -> Option<Div> {
    if aux.is_empty() {
        return None;
    }
    let geoms = array_bars_layout(aux, CHART_WIDTH, AUX_HEIGHT);
    let bar_w = geoms.first().map(|geom| geom.w).unwrap_or(0.0);
    let show_values = bar_w >= 16.0 || aux.len() <= 32;
    let base = 16.0;
    let mut plot = div()
        .relative()
        .w(px(CHART_WIDTH))
        .h(px(base + AUX_HEIGHT + 20.0));
    for (index, geom) in geoms.iter().enumerate() {
        plot = plot.child(
            div()
                .absolute()
                .left(px(geom.x))
                .top(px(base + geom.y))
                .w(px(geom.w.max(1.0)))
                .h(px(geom.h.max(2.0)))
                .rounded(px(2.))
                .bg(rgb(palette.surface_2))
                .border_1()
                .border_color(rgb(palette.border)),
        );
        if show_values {
            let value = aux[index];
            let label_top = if value >= 0 {
                (base + geom.y - 16.0).max(0.0)
            } else {
                (base + geom.y + geom.h + 2.0).min(base + AUX_HEIGHT + 2.0)
            };
            let (label_left, label_w) = clamp_label_span(geom.x, geom.w, geom.w.max(40.0));
            plot = plot.child(
                div()
                    .absolute()
                    .left(px(label_left))
                    .top(px(label_top))
                    .w(px(label_w))
                    .flex()
                    .justify_center()
                    .text_size(px(12.))
                    .font_family(FONT_MONO)
                    .text_color(rgb(palette.ink))
                    .child(value.to_string()),
            );
        }
    }
    Some(
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .text_size(px(12.))
                    .font_family(FONT_MONO)
                    .text_color(rgb(palette.ink_secondary))
                    .child("aux"),
            )
            .child(plot),
    )
}

pub fn render(step: &Array1DStep, tokens: &ThemeTokens) -> AnyElement {
    let palette = VizPalette::from_tokens(tokens);
    let mut root = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .text_color(rgb(palette.ink));
    if step.array.is_empty() {
        return root
            .child(dot_grid_canvas(tokens).child(empty_note(tokens, "empty array")))
            .into_any_element();
    }

    let len = step.array.len();
    let mut header = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(6.))
        .items_center();
    let mut has_badges = false;
    if let Some([a, b]) = step.compare
        && (a < len || b < len)
    {
        header = header.child(state_badge(&format!("cmp {a}·{b}")));
        has_badges = true;
    }
    let active_count = step.active.iter().filter(|index| **index < len).count();
    if active_count > 0 {
        header = header.child(state_badge(&format!("active {active_count}")));
        has_badges = true;
    }
    let sorted = sorted_prefix(step);
    if sorted > 0 {
        header = header.child(state_badge(&format!("sorted {sorted}")));
        has_badges = true;
    }
    for (name, pos) in &step.markers {
        if name == "sorted" {
            continue;
        }
        header = header.child(state_badge(&format!("{name}={pos}")));
        has_badges = true;
    }

    let geoms = array_bars_layout(&step.array, CHART_WIDTH, CHART_HEIGHT);
    let bar_w = geoms.first().map(|geom| geom.w).unwrap_or(0.0);
    let show_labels = bar_w >= 14.0 || len <= 32;
    let index_skip = if geoms.is_empty() || show_labels {
        1
    } else {
        (20.0 / (bar_w + 1.0)).ceil().max(1.0) as usize
    };

    let mut plot = div().relative().w(px(CHART_WIDTH)).h(px(CHART_TOTAL));
    for (index, geom) in geoms.iter().enumerate() {
        let cues = bar_cues(step, index);
        let (fill, border) = state_colors(cues.state, &palette);
        let mut bar = div()
            .absolute()
            .left(px(geom.x))
            .top(px(TOP_PAD + geom.y))
            .w(px(geom.w.max(1.0)))
            .h(px(geom.h.max(2.0)))
            .rounded(px(2.))
            .bg(rgb(fill))
            .border_1()
            .border_color(rgb(border));
        if cues.dashed {
            bar = bar.border_dashed();
        }
        plot = plot.child(bar);

        let value = step.array[index];
        if show_labels {
            let label_top = if value >= 0 {
                (TOP_PAD + geom.y - 18.0).max(0.0)
            } else {
                (TOP_PAD + geom.y + geom.h + 2.0).min(TOP_PAD + CHART_HEIGHT + 2.0)
            };
            let (label_left, label_w) = clamp_label_span(geom.x, geom.w, geom.w.max(44.0));
            plot = plot.child(
                div()
                    .absolute()
                    .left(px(label_left))
                    .top(px(label_top))
                    .w(px(label_w))
                    .flex()
                    .justify_center()
                    .text_size(px(12.))
                    .font_family(FONT_MONO)
                    .text_color(rgb(palette.ink))
                    .child(value.to_string()),
            );
        }
        if show_labels || index % index_skip == 0 {
            let (label_left, label_w) = clamp_label_span(geom.x, geom.w, geom.w.max(24.0));
            plot = plot.child(
                div()
                    .absolute()
                    .left(px(label_left))
                    .top(px(INDEX_TOP))
                    .w(px(label_w))
                    .flex()
                    .justify_center()
                    .text_size(px(12.))
                    .font_family(FONT_MONO)
                    .text_color(rgb(palette.ink_secondary))
                    .child(index.to_string()),
            );
        }
        let label = bar_label(&cues);
        let show_tag = !label.is_empty()
            && (show_labels
                || matches!(
                    cues.state,
                    BarState::Compare | BarState::Active | BarState::Sorted
                ));
        if show_tag {
            let color = tag_color(cues.state, &palette);
            let (chip_left, chip_w) =
                clamp_label_span(geom.x, geom.w, chip_width_for_label(&label, geom.w));
            let mut chip = div()
                .absolute()
                .left(px(chip_left))
                .top(px(INDEX_TOP + 16.0))
                .w(px(chip_w))
                .flex()
                .justify_center()
                .rounded(px(4.))
                .text_size(px(12.))
                .font_family(FONT_MONO)
                .text_color(rgb(color))
                .child(label);
            if cues.dashed {
                chip = chip.border_1().border_dashed().border_color(rgb(color));
            }
            plot = plot.child(chip);
        }
    }

    let mut canvas = dot_grid_canvas(tokens).child(plot);
    if let Some(aux_plot) = step
        .aux
        .as_deref()
        .and_then(|aux| render_aux(aux, &palette))
    {
        canvas = canvas.child(div().mt(px(8.)).child(aux_plot));
    }

    if has_badges {
        root = root.child(header);
    }
    root = root.child(
        div()
            .id("viz-array-scroll")
            .overflow_x_scroll()
            .child(canvas),
    );
    root.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    use dsa_core::trace::{LineMap, StepMeta};

    fn step(
        array: Vec<i64>,
        active: Vec<usize>,
        compare: Option<[usize; 2]>,
        markers: BTreeMap<String, usize>,
    ) -> Array1DStep {
        Array1DStep {
            meta: StepMeta {
                step_index: 0,
                narration: String::new(),
                variables: BTreeMap::new(),
                line_map: LineMap::default(),
            },
            array,
            active,
            compare,
            markers,
            aux: None,
        }
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn array_bar_layout_handles_negative_and_empty() {
        assert!(array_bars_layout(&[], 600.0, 120.0).is_empty());
        assert!(array_bars_layout(&[1, 2], 0.0, 100.0).is_empty());
        assert!(array_bars_layout(&[1, 2], f32::NAN, 100.0).is_empty());
        assert!(array_bars_layout(&[1], 10.0, f32::INFINITY).is_empty());

        let bars = array_bars_layout(&[-10, 0, 10], 300.0, 100.0);
        assert_eq!(bars.len(), 3);
        for bar in &bars {
            assert!(bar.x >= 0.0 && bar.y >= 0.0 && bar.w > 0.0);
            assert!(bar.y + bar.h <= 100.01);
        }
        // Baseline at 50: negative bar occupies 50..100, positive 0..50.
        assert!(close(bars[0].y, 50.0) && close(bars[0].h, 50.0));
        assert!(close(bars[1].y, 50.0) && close(bars[1].h, 0.0));
        assert!(close(bars[2].y, 0.0) && close(bars[2].h, 50.0));
        assert!(bars[0].x < bars[1].x && bars[1].x < bars[2].x);
        assert!(bars[2].x + bars[2].w <= 300.01);

        let positive = array_bars_layout(&[4, 8], 200.0, 100.0);
        assert!(close(positive[0].h, 50.0) && close(positive[1].h, 100.0));
        assert!(positive.iter().all(|b| close(b.y + b.h, 100.0)));

        let negative = array_bars_layout(&[-4, -8], 200.0, 100.0);
        assert!(negative.iter().all(|b| close(b.y, 0.0)));
        assert!(close(negative[0].h, 50.0) && close(negative[1].h, 100.0));

        // Deterministic and safe for tiny widths / many values.
        let many = vec![1; 100];
        let tiny = array_bars_layout(&many, 2.0, 100.0);
        assert_eq!(tiny.len(), 100);
        assert_eq!(tiny, array_bars_layout(&many, 2.0, 100.0));
        assert!(tiny.iter().all(|b| b.x.is_finite() && b.y.is_finite()));
        assert!(tiny.last().unwrap().x + tiny.last().unwrap().w <= 2.01);
    }

    #[test]
    fn long_marker_labels_stay_within_chart_bounds() {
        let markers = BTreeMap::from([
            ("quadratic".to_string(), 3usize),
            ("sorted".to_string(), 0usize),
        ]);
        let s = step(vec![1, 2, 3, 4], vec![], Some([3, 0]), markers);
        let cues = bar_cues(&s, 3);
        let label = bar_label(&cues);
        assert_eq!(label, "quadratic·cmp");

        let geoms = array_bars_layout(&s.array, CHART_WIDTH, CHART_HEIGHT);
        let last = geoms.last().expect("bar geometry");
        let chip_w = chip_width_for_label(&label, last.w);
        let (chip_left, chip_w) = clamp_label_span(last.x, last.w, chip_w);
        assert!(chip_w >= label.chars().count() as f32 * 7.0);
        assert!(chip_left >= 0.0);
        assert!(chip_left + chip_w <= CHART_WIDTH + 0.01);

        for desired in [last.w.max(44.0), last.w.max(24.0)] {
            let (left, width) = clamp_label_span(last.x, last.w, desired);
            assert!(left >= 0.0);
            assert!(left + width <= CHART_WIDTH + 0.01);
        }

        let aux_geoms = array_bars_layout(&[1, 2, 3, 100], CHART_WIDTH, AUX_HEIGHT);
        let aux_last = aux_geoms.last().expect("aux geometry");
        let (left, width) = clamp_label_span(aux_last.x, aux_last.w, aux_last.w.max(40.0));
        assert!(left >= 0.0);
        assert!(left + width <= CHART_WIDTH + 0.01);
    }

    #[test]
    fn array_bar_states_compare_dashed_and_sorted() {
        let markers = BTreeMap::from([("sorted".to_string(), 1usize), ("l".to_string(), 1usize)]);
        let s = step(vec![5, 3, 8], vec![1], Some([1, 2]), markers);
        assert_eq!(bar_state(&s, 0), BarState::Sorted);
        assert_eq!(bar_state(&s, 1), BarState::Compare);
        assert_eq!(bar_state(&s, 2), BarState::Compare);

        let cmp = bar_cues(&s, 1);
        assert!(cmp.dashed);
        assert_eq!(cmp.tag, "cmp");
        assert_eq!(cmp.markers, vec!["l".to_string()]);
        assert_eq!(bar_label(&cmp), "l·cmp");

        let sorted = bar_cues(&s, 0);
        assert!(!sorted.dashed);
        assert_eq!(sorted.tag, "ok");
        assert_eq!(bar_label(&sorted), "ok");

        let s2 = step(vec![5, 3, 8], vec![1], None, BTreeMap::new());
        let active = bar_cues(&s2, 1);
        assert_eq!(active.state, BarState::Active);
        assert_eq!(active.tag, "set");
        assert!(!active.dashed);
        assert_eq!(bar_state(&s2, 0), BarState::Normal);
        assert_eq!(bar_cues(&s2, 0).tag, "");

        // Out-of-range compare indices are ignored rather than panicking.
        let s3 = step(vec![1, 2], Vec::new(), Some([99, 1]), BTreeMap::new());
        assert_eq!(bar_state(&s3, 0), BarState::Normal);
        assert_eq!(bar_state(&s3, 1), BarState::Compare);
        assert_eq!(bar_state(&s3, 5), BarState::Normal);
    }
}
