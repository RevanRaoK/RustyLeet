//! Shared visualizer framework: palette, canvas, badges, variable chips, dispatch.

pub mod array_1d;
pub mod graph;
pub mod grid_2d;
pub mod linear_node;
pub mod recursion_tree;
pub mod tree_heap_trie;

use std::collections::BTreeMap;

use dsa_core::trace::{Trace, TraceKind};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, div, px, rgb};
use serde_json::Value;

use crate::theme::{FONT_MONO, ThemeTokens};

/// Neutral mid-tone border legible on both dark `#101010` and light `#FAF9F7`.
const BADGE_BORDER: u32 = 0x7D7D7D;
const DOT_GRID_COLS: usize = 12;
const DOT_GRID_ROWS: usize = 8;
const DOT_SIZE: f32 = 2.0;
const DOT_GAP: f32 = 14.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VizPalette {
    pub active: u32,
    pub compare: u32,
    pub write: u32,
    pub sorted: u32,
    pub dim: u32,
    pub border: u32,
    pub surface: u32,
    pub surface_2: u32,
    pub surface_code: u32,
    pub ink: u32,
    pub ink_secondary: u32,
    pub warn: u32,
    pub success: u32,
    pub accent: u32,
}

impl VizPalette {
    pub fn from_tokens(tokens: &ThemeTokens) -> Self {
        Self {
            active: tokens.accent,
            compare: tokens.warn,
            write: tokens.accent_text,
            sorted: tokens.success,
            dim: tokens.ink_muted,
            border: tokens.control_border,
            surface: tokens.surface,
            surface_2: tokens.surface_2,
            surface_code: tokens.surface_code,
            ink: tokens.ink,
            ink_secondary: tokens.ink_secondary,
            warn: tokens.warn,
            success: tokens.success,
            accent: tokens.accent,
        }
    }
}

pub fn active_viz_kind(trace: &Trace) -> TraceKind {
    trace.kind()
}

/// Clamp a requested step into a trace with `count` steps; empty traces yield `None`.
pub fn clamp_step(step: usize, count: usize) -> Option<usize> {
    if count == 0 {
        None
    } else {
        Some(step.min(count - 1))
    }
}

pub fn render_trace(trace: &Trace, step: usize, tokens: &ThemeTokens) -> AnyElement {
    let Some(index) = clamp_step(step, trace.step_count()) else {
        return dot_grid_canvas(tokens)
            .child(empty_note(tokens, "no trace steps"))
            .into_any_element();
    };
    match trace {
        Trace::Array1D(trace) => array_1d::render(&trace.steps[index], tokens),
        Trace::Grid2D(trace) => grid_2d::render(&trace.steps[index], tokens),
        Trace::LinearNode(trace) => linear_node::render(&trace.steps[index], tokens),
        Trace::TreeHeapTrie(trace) => tree_heap_trie::render(&trace.steps[index], tokens),
        Trace::Graph(trace) => graph::render(&trace.steps[index], tokens),
        Trace::RecursionTree(trace) => recursion_tree::render(&trace.steps[index], tokens),
    }
}

/// Visualizer canvas with the code-canvas surface and a sparse decorative dot field.
///
/// GPUI 0.3 has no repeating background-image pattern, so the dot texture is a
/// fixed 12×8 grid of 2px dots painted behind the caller's children.
pub fn dot_grid_canvas(tokens: &ThemeTokens) -> Div {
    let mut dots = div()
        .absolute()
        .top(px(6.))
        .left(px(6.))
        .w(px(DOT_GRID_COLS as f32 * (DOT_SIZE + DOT_GAP) - DOT_GAP))
        .h(px(DOT_GRID_ROWS as f32 * (DOT_SIZE + DOT_GAP) - DOT_GAP))
        .flex()
        .flex_wrap()
        .gap(px(DOT_GAP));
    for _ in 0..(DOT_GRID_COLS * DOT_GRID_ROWS) {
        dots = dots.child(
            div()
                .size(px(DOT_SIZE))
                .rounded(px(1.))
                .bg(rgb(tokens.line)),
        );
    }
    div()
        .relative()
        .overflow_hidden()
        .bg(rgb(tokens.surface_code))
        .border_1()
        .border_color(rgb(tokens.line))
        .rounded(px(8.))
        .p(px(12.))
        .child(dots)
}

/// Small 12px text tag + border so state is never conveyed by color alone.
pub fn state_badge(label: &str) -> Div {
    div()
        .px(px(6.))
        .py(px(2.))
        .rounded(px(4.))
        .border_1()
        .border_color(rgb(BADGE_BORDER))
        .text_size(px(12.))
        .font_family(FONT_MONO)
        .child(label.to_string())
}

pub fn format_var_value(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

pub fn var_chips(variables: &BTreeMap<String, Value>) -> Div {
    let mut row = div().flex().flex_row().flex_wrap().gap(px(6.));
    for (name, value) in variables {
        row = row.child(
            div()
                .px(px(6.))
                .py(px(2.))
                .rounded(px(4.))
                .border_1()
                .border_color(rgb(BADGE_BORDER))
                .text_size(px(12.))
                .font_family(FONT_MONO)
                .child(format!("{name}={}", format_var_value(value))),
        );
    }
    row
}

pub(crate) fn empty_note(tokens: &ThemeTokens, message: &str) -> Div {
    div()
        .text_size(px(12.))
        .font_family(FONT_MONO)
        .text_color(rgb(tokens.ink_secondary))
        .child(message.to_string())
}

pub(crate) fn pending_placeholder(tokens: &ThemeTokens, kind: &str) -> AnyElement {
    dot_grid_canvas(tokens)
        .flex()
        .flex_col()
        .gap(px(8.))
        .text_color(rgb(tokens.ink))
        .child(state_badge(kind))
        .child(empty_note(tokens, "visualizer pending"))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dsa_core::trace::{
        Array1DTrace, GraphTrace, Grid2DTrace, LinearNodeTrace, RecursionTreeTrace,
        TreeHeapTrieTrace,
    };
    use serde_json::json;

    #[test]
    fn render_trace_dispatches_correct_kind() {
        let traces = [
            (
                Trace::Array1D(Array1DTrace { steps: vec![] }),
                TraceKind::Array1D,
            ),
            (
                Trace::Grid2D(Grid2DTrace { steps: vec![] }),
                TraceKind::Grid2D,
            ),
            (
                Trace::LinearNode(LinearNodeTrace { steps: vec![] }),
                TraceKind::LinearNode,
            ),
            (
                Trace::TreeHeapTrie(TreeHeapTrieTrace { steps: vec![] }),
                TraceKind::TreeHeapTrie,
            ),
            (Trace::Graph(GraphTrace { steps: vec![] }), TraceKind::Graph),
            (
                Trace::RecursionTree(RecursionTreeTrace { steps: vec![] }),
                TraceKind::RecursionTree,
            ),
        ];
        for (trace, kind) in traces {
            assert_eq!(active_viz_kind(&trace), kind);
            assert_eq!(trace.kind(), kind);
        }
    }

    #[test]
    fn clamp_step_clamps_and_handles_empty() {
        assert_eq!(clamp_step(0, 0), None);
        assert_eq!(clamp_step(9, 0), None);
        assert_eq!(clamp_step(0, 3), Some(0));
        assert_eq!(clamp_step(2, 3), Some(2));
        assert_eq!(clamp_step(99, 3), Some(2));
    }

    #[test]
    fn var_value_formatting_keeps_strings_raw() {
        assert_eq!(format_var_value(&json!("hello")), "hello");
        assert_eq!(format_var_value(&json!(42)), "42");
        assert_eq!(format_var_value(&json!(true)), "true");
        assert_eq!(format_var_value(&json!(null)), "null");
        assert_eq!(format_var_value(&json!([1, 2])), "[1,2]");
    }
}
