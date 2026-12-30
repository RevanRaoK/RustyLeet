//! Recursion-tree visualizer: depth-row frames with painted parent→child edges.

use dsa_core::trace::{FrameState, RecursionFrame, RecursionTreeStep};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, PathBuilder, Window, canvas, div, point, px, rgb};

use crate::theme::{FONT_MONO, ThemeTokens};
use crate::viz::{VizPalette, dot_grid_canvas, empty_note, state_badge, var_chips};

pub const FRAME_W: f32 = 124.0;
pub const FRAME_H: f32 = 84.0;
const ROW_STRIDE: f32 = 132.0;
const TOP_PAD: f32 = 24.0;
const MIN_WIDTH: f32 = 680.0;
const EDGE_STROKE: f32 = 1.5;
const ARG_CHAR_LIMIT: usize = 16;

/// Bounded parent-chain depth; out-of-range parents and cycles stop cleanly.
fn frame_depth(frames: &[RecursionFrame], index: usize) -> usize {
    let n = frames.len();
    if index >= n {
        return 0;
    }
    let mut depth = 0;
    let mut cur = index;
    let mut seen = vec![false; n];
    seen[cur] = true;
    while let Some(parent) = frames[cur].parent {
        if parent >= n || seen[parent] || depth >= n {
            break;
        }
        seen[parent] = true;
        cur = parent;
        depth += 1;
    }
    depth
}

/// Deterministic frame layout within `width`: `(x, y, depth)` where `x`/`y`
/// are the top-left corner and `depth` is the row. Nodes in each depth row are
/// evenly spread in index order. Non-positive or non-finite widths fall back
/// to `MIN_WIDTH`; cycles and missing parents never loop.
pub fn frame_layout(frames: &[RecursionFrame], width: f32) -> Vec<(f32, f32, f32)> {
    let n = frames.len();
    if n == 0 {
        return Vec::new();
    }
    let width = if width.is_finite() && width > 0.0 {
        width
    } else {
        MIN_WIDTH
    };
    let depths: Vec<usize> = (0..n).map(|i| frame_depth(frames, i)).collect();
    let max_depth = depths.iter().copied().max().unwrap_or(0);
    let mut rows: Vec<Vec<usize>> = vec![Vec::new(); max_depth + 1];
    for (i, &depth) in depths.iter().enumerate() {
        rows[depth].push(i);
    }
    let mut placed = vec![(0.0_f32, 0.0_f32, 0.0_f32); n];
    let max_x = (width - FRAME_W).max(0.0);
    for (depth, row) in rows.iter().enumerate() {
        let count = row.len() as f32;
        for (rank, &index) in row.iter().enumerate() {
            let center = (rank as f32 + 0.5) * width / count;
            let x = (center - FRAME_W / 2.0).clamp(0.0, max_x);
            let y = depth as f32 * ROW_STRIDE;
            placed[index] = (x, y, depths[index] as f32);
        }
    }
    placed
}

/// Display state: `active` index wins over the stored frame state.
pub fn frame_state(step: &RecursionTreeStep, index: usize) -> FrameState {
    if step.active == Some(index) {
        FrameState::Active
    } else {
        step.frames
            .get(index)
            .map(|frame| frame.state)
            .unwrap_or(FrameState::Pending)
    }
}

pub fn frame_tag(state: FrameState) -> &'static str {
    match state {
        FrameState::Pending => "pending",
        FrameState::Active => "active",
        FrameState::Returned => "done",
    }
}

/// Join argument strings for a compact 12px summary, truncating with an
/// ellipsis to at most `max_chars` characters.
pub fn summarize_args(args: &[String], max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let joined = args.join(", ");
    if joined.chars().count() <= max_chars {
        joined
    } else {
        let mut out: String = joined.chars().take(max_chars - 1).collect();
        out.push('…');
        out
    }
}

struct FrameEdge {
    from: (f32, f32),
    to: (f32, f32),
    color: u32,
}

fn paint_edges(
    window: &mut Window,
    origin: gpui_kit::Point<gpui_kit::Pixels>,
    edges: &[FrameEdge],
) {
    for edge in edges {
        let dx = edge.to.0 - edge.from.0;
        let dy = edge.to.1 - edge.from.1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 0.001 {
            continue;
        }
        let mut builder = PathBuilder::stroke(px(EDGE_STROKE));
        builder.move_to(origin + point(px(edge.from.0), px(edge.from.1)));
        builder.line_to(origin + point(px(edge.to.0), px(edge.to.1)));
        if let Ok(path) = builder.build() {
            window.paint_path(path, rgb(edge.color));
        }
        let ux = dx / len;
        let uy = dy / len;
        let size = 6.0_f32;
        let half = 3.0_f32;
        let base = (edge.to.0 - ux * size, edge.to.1 - uy * size);
        let mut head = PathBuilder::fill();
        head.move_to(origin + point(px(edge.to.0), px(edge.to.1)));
        head.line_to(origin + point(px(base.0 - uy * half), px(base.1 + ux * half)));
        head.line_to(origin + point(px(base.0 + uy * half), px(base.1 - ux * half)));
        head.close();
        if let Ok(path) = head.build() {
            window.paint_path(path, rgb(edge.color));
        }
    }
}

fn chip(text: String, color: u32, border: u32) -> Div {
    div()
        .px(px(5.))
        .py(px(1.))
        .rounded(px(4.))
        .border_1()
        .border_color(rgb(border))
        .text_size(px(12.))
        .font_family(FONT_MONO)
        .text_color(rgb(color))
        .child(text)
}

pub fn render(step: &RecursionTreeStep, tokens: &ThemeTokens) -> AnyElement {
    let palette = VizPalette::from_tokens(tokens);
    let mut root = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .text_color(rgb(palette.ink));
    let n = step.frames.len();
    if n == 0 {
        return root
            .child(dot_grid_canvas(tokens).child(empty_note(tokens, "empty recursion tree")))
            .into_any_element();
    }

    let depths: Vec<usize> = (0..n).map(|i| frame_depth(&step.frames, i)).collect();
    let max_depth = depths.iter().copied().max().unwrap_or(0);
    let mut row_counts = vec![0_usize; max_depth + 1];
    for &depth in &depths {
        row_counts[depth] += 1;
    }
    let max_row = row_counts.iter().copied().max().unwrap_or(1) as f32;
    let width = MIN_WIDTH.max(max_row * (FRAME_W + 16.0) + 32.0);
    let layout = frame_layout(&step.frames, width);
    let canvas_h = max_depth as f32 * ROW_STRIDE + FRAME_H + TOP_PAD + 16.0;

    let mut edges: Vec<FrameEdge> = Vec::new();
    for (i, frame) in step.frames.iter().enumerate() {
        let Some(parent) = frame.parent else {
            continue;
        };
        if parent >= n || parent == i {
            continue;
        }
        let p = layout[parent];
        let c = layout[i];
        let from = (p.0 + FRAME_W / 2.0, p.1 + TOP_PAD + FRAME_H);
        let to = (c.0 + FRAME_W / 2.0, c.1 + TOP_PAD);
        let active = step.active == Some(parent) || step.active == Some(i);
        edges.push(FrameEdge {
            from,
            to,
            color: if active {
                palette.active
            } else {
                palette.ink_secondary
            },
        });
    }

    let mut plot = div().relative().w(px(width)).h(px(canvas_h));
    plot = plot.child(
        canvas(
            move |_, _, _| {},
            move |bounds, _, window, _| {
                paint_edges(window, bounds.origin, &edges);
            },
        )
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w(px(width))
        .h(px(canvas_h)),
    );

    for (i, frame) in step.frames.iter().enumerate() {
        let (x, y, _) = layout[i];
        let top = y + TOP_PAD;
        let state = frame_state(step, i);
        let (border, thick, tag_color) = match state {
            FrameState::Pending => (palette.border, false, palette.ink_secondary),
            FrameState::Active => (palette.active, true, palette.write),
            FrameState::Returned => (palette.sorted, false, palette.success),
        };
        let mut node_box = div()
            .absolute()
            .left(px(x))
            .top(px(top))
            .w(px(FRAME_W))
            .h(px(FRAME_H))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(2.))
            .rounded(px(8.))
            .bg(rgb(palette.surface_2))
            .border_1()
            .border_color(rgb(border));
        if thick {
            node_box = node_box.border_2().border_color(rgb(border));
        }
        node_box = node_box.child(
            div()
                .px(px(4.))
                .text_size(px(14.))
                .font_family(FONT_MONO)
                .text_color(rgb(palette.ink))
                .child(frame.label.clone()),
        );
        let args_text = summarize_args(&frame.args, ARG_CHAR_LIMIT);
        if !args_text.is_empty() {
            node_box = node_box.child(
                div()
                    .px(px(4.))
                    .text_size(px(12.))
                    .font_family(FONT_MONO)
                    .text_color(rgb(palette.ink_secondary))
                    .child(args_text),
            );
        }
        if state == FrameState::Returned
            && let Some(value) = &frame.return_value
            && !value.is_empty()
        {
            node_box = node_box.child(
                div()
                    .px(px(4.))
                    .text_size(px(12.))
                    .font_family(FONT_MONO)
                    .text_color(rgb(palette.success))
                    .child(format!("→ {value}")),
            );
        }
        plot = plot.child(node_box);

        let tag = frame_tag(state);
        plot = plot.child(
            div()
                .absolute()
                .left(px(x))
                .top(px((top - 18.0).max(0.0)))
                .w(px(FRAME_W))
                .flex()
                .justify_end()
                .text_size(px(12.))
                .font_family(FONT_MONO)
                .text_color(rgb(tag_color))
                .child(tag),
        );

        if step.call_stack.contains(&i) {
            plot = plot.child(
                div()
                    .absolute()
                    .left(px(x + 6.0))
                    .top(px(top + FRAME_H - 5.0))
                    .w(px(FRAME_W - 12.0))
                    .h(px(3.))
                    .rounded(px(2.))
                    .bg(rgb(palette.active)),
            );
        }
    }

    let mut stack_row = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(6.));
    if !step.call_stack.is_empty() {
        stack_row = stack_row.child(state_badge("call stack"));
        for (pos, &index) in step.call_stack.iter().enumerate() {
            let label = step
                .frames
                .get(index)
                .map(|frame| frame.label.clone())
                .unwrap_or_else(|| format!("?{index}"));
            let text = if pos == 0 {
                label
            } else {
                format!("→ {label}")
            };
            stack_row = stack_row.child(chip(text, palette.ink_secondary, palette.border));
        }
    }
    let has_stack = !step.call_stack.is_empty();

    let legend = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(6.))
        .child(state_badge("pending = pending"))
        .child(state_badge("active = active frame"))
        .child(state_badge("done = returned"))
        .child(state_badge("bar = call stack"));

    if has_stack {
        root = root.child(stack_row);
    }
    root = root.child(
        dot_grid_canvas(tokens)
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .id("viz-recursion-tree-scroll")
                    .overflow_x_scroll()
                    .child(plot),
            )
            .child(legend),
    );
    if !step.meta.variables.is_empty() {
        root = root.child(var_chips(&step.meta.variables));
    }
    root.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dsa_core::trace::{FrameState, LineMap, RecursionFrame, RecursionTreeStep, StepMeta};
    use std::collections::BTreeMap;

    fn frame(id: &str, parent: Option<usize>, state: FrameState) -> RecursionFrame {
        RecursionFrame {
            id: id.to_string(),
            parent,
            label: id.to_string(),
            args: Vec::new(),
            return_value: None,
            state,
        }
    }

    fn step(
        frames: Vec<RecursionFrame>,
        active: Option<usize>,
        call_stack: Vec<usize>,
    ) -> RecursionTreeStep {
        RecursionTreeStep {
            meta: StepMeta {
                step_index: 0,
                narration: String::new(),
                variables: BTreeMap::new(),
                line_map: LineMap::default(),
            },
            frames,
            active,
            call_stack,
        }
    }

    #[test]
    fn frame_layout_depth_rows_and_cycle_safe() {
        assert!(frame_layout(&[], 600.0).is_empty());

        let frames = vec![
            frame("root", None, FrameState::Returned),
            frame("left", Some(0), FrameState::Active),
            frame("right", Some(0), FrameState::Pending),
            frame("leaf", Some(1), FrameState::Returned),
        ];
        let layout = frame_layout(&frames, 600.0);
        assert_eq!(layout.len(), 4);
        assert!(
            layout
                .iter()
                .all(|(x, y, _)| x.is_finite() && y.is_finite())
        );
        assert_eq!(layout[0].2, 0.0);
        assert_eq!(layout[1].2, 1.0);
        assert_eq!(layout[2].2, 1.0);
        assert_eq!(layout[3].2, 2.0);
        assert!(layout[0].1 < layout[1].1);
        assert_eq!(layout[1].1, layout[2].1);
        assert!(layout[1].1 < layout[3].1);
        assert!(layout[1].0 < layout[2].0);
        for &(x, _, _) in &layout {
            assert!((0.0..=600.01).contains(&x));
        }
        assert_eq!(layout, frame_layout(&frames, 600.0));

        let single = vec![frame("only", None, FrameState::Pending)];
        let single_layout = frame_layout(&single, 600.0);
        assert_eq!(single_layout.len(), 1);
        assert!(single_layout[0].0.is_finite());

        for width in [0.0, -10.0, f32::NAN, f32::INFINITY] {
            let laid = frame_layout(&frames, width);
            assert!(laid.iter().all(|(x, y, _)| x.is_finite() && y.is_finite()));
        }

        let cyclic = vec![
            frame("a", Some(1), FrameState::Pending),
            frame("b", Some(0), FrameState::Pending),
            frame("self", Some(2), FrameState::Pending),
            frame("orphan", Some(99), FrameState::Pending),
        ];
        let laid = frame_layout(&cyclic, 480.0);
        assert_eq!(laid.len(), 4);
        assert!(laid.iter().all(|(x, y, d)| {
            x.is_finite() && y.is_finite() && *d < cyclic.len() as f32 && (0.0..=480.01).contains(x)
        }));
    }

    #[test]
    fn recursion_frame_states_and_tags() {
        let frames = vec![
            frame("pending", None, FrameState::Pending),
            frame("active", Some(0), FrameState::Active),
            frame("returned", Some(0), FrameState::Returned),
        ];
        let s = step(frames.clone(), Some(1), vec![0, 1]);
        assert_eq!(frame_state(&s, 0), FrameState::Pending);
        assert_eq!(frame_state(&s, 1), FrameState::Active);
        assert_eq!(frame_state(&s, 2), FrameState::Returned);
        assert_eq!(frame_state(&s, 99), FrameState::Pending);
        assert_eq!(frame_tag(FrameState::Pending), "pending");
        assert_eq!(frame_tag(FrameState::Active), "active");
        assert_eq!(frame_tag(FrameState::Returned), "done");

        let override_step = step(frames, Some(2), Vec::new());
        assert_eq!(frame_state(&override_step, 2), FrameState::Active);
    }

    #[test]
    fn summarize_args_joins_and_truncates() {
        assert_eq!(summarize_args(&[], 10), "");
        assert_eq!(
            summarize_args(&["1".to_string(), "2".to_string()], 10),
            "1, 2"
        );
        let long = summarize_args(&["abcdefghij".to_string()], 5);
        assert!(long.chars().count() <= 5, "got {long}");
        assert!(long.ends_with('…'));
    }

    #[test]
    fn recursion_render_handles_empty_and_populated_without_panicking() {
        for mode in [
            crate::theme::ThemeMode::Dark,
            crate::theme::ThemeMode::Light,
        ] {
            let tokens = mode.tokens();
            let empty = step(Vec::new(), None, Vec::new());
            let _ = render(&empty, &tokens);
            let mut frames = vec![
                frame("f(3)", None, FrameState::Returned),
                frame("f(2)", Some(0), FrameState::Active),
                frame("f(1)", Some(1), FrameState::Pending),
            ];
            frames[1].args = vec!["2".to_string(), "x".to_string()];
            frames[0].return_value = Some("6".to_string());
            let populated = step(frames, Some(1), vec![0, 1, 99]);
            let _ = render(&populated, &tokens);
        }
    }
}
