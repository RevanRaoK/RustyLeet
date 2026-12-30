//! Graph visualizer: coordinate-normalized nodes, painted edges, and state tags.

use dsa_core::trace::{GraphNode, GraphStep};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, PathBuilder, Window, canvas, div, point, px, rgb};

use crate::theme::{FONT_MONO, ThemeTokens};
use crate::viz::{VizPalette, dot_grid_canvas, empty_note, state_badge, var_chips};

const NODE_RADIUS: f32 = 22.0;
const NODE_SIZE: f32 = NODE_RADIUS * 2.0;
const PLOT_W: f32 = 720.0;
const PLOT_H: f32 = 360.0;
const PLOT_PAD: f32 = 52.0;
const EDGE_STROKE: f32 = 1.5;
const ACTIVE_EDGE_STROKE: f32 = 2.5;
const ARROW_PAD: f32 = 5.0;
/// Text inside the accent-filled active circle only; theme tests verify
/// white/accent contrast >= 4.5 in both themes.
const ON_ACCENT_TEXT: u32 = 0xFFFFFF;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphNodeState {
    Normal,
    Visited,
    Frontier,
    Active,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct GraphPaintEdge {
    from: (f32, f32),
    to: (f32, f32),
    color: u32,
    stroke: f32,
    arrow: bool,
}

fn finite_or_zero(value: f32) -> f32 {
    if value.is_finite() { value } else { 0.0 }
}

/// `(max_x - min_x, max_y - min_y)` span of the node coordinates.
/// Empty input and non-finite coordinates sanitize to zero; spans are finite
/// and non-negative.
pub fn graph_bounds(nodes: &[GraphNode]) -> (f32, f32) {
    let Some(first) = nodes.first() else {
        return (0.0, 0.0);
    };
    let (mut min_x, mut max_x) = (finite_or_zero(first.x), finite_or_zero(first.x));
    let (mut min_y, mut max_y) = (finite_or_zero(first.y), finite_or_zero(first.y));
    for node in &nodes[1..] {
        let x = finite_or_zero(node.x);
        let y = finite_or_zero(node.y);
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    ((max_x - min_x).max(0.0), (max_y - min_y).max(0.0))
}

fn graph_min(nodes: &[GraphNode]) -> (f32, f32) {
    let Some(first) = nodes.first() else {
        return (0.0, 0.0);
    };
    let mut min_x = finite_or_zero(first.x);
    let mut min_y = finite_or_zero(first.y);
    for node in &nodes[1..] {
        min_x = min_x.min(finite_or_zero(node.x));
        min_y = min_y.min(finite_or_zero(node.y));
    }
    (min_x, min_y)
}

/// Trim an edge at both node circles. Directed edges stop slightly earlier so
/// the arrowhead lands on the target border. Returns `(start_x, start_y,
/// end_x, end_y)`; zero-length edges return sanitized endpoints unchanged.
pub fn edge_geometry(
    from: (f32, f32),
    to: (f32, f32),
    directed: bool,
) -> (f32, f32, f32, f32) {
    let (fx, fy) = (finite_or_zero(from.0), finite_or_zero(from.1));
    let (tx, ty) = (finite_or_zero(to.0), finite_or_zero(to.1));
    let dx = tx - fx;
    let dy = ty - fy;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.001 {
        return (fx, fy, tx, ty);
    }
    let ux = dx / len;
    let uy = dy / len;
    let start_trim = NODE_RADIUS.min(len * 0.45);
    let end_trim = (NODE_RADIUS + if directed { ARROW_PAD } else { 0.0 }).min(len * 0.45);
    let sx = fx + ux * start_trim;
    let sy = fy + uy * start_trim;
    let ex = tx - ux * end_trim;
    let ey = ty - uy * end_trim;
    (sx, sy, ex, ey)
}

/// Priority: active > visited > frontier > normal.
pub fn graph_node_state(step: &GraphStep, index: usize) -> GraphNodeState {
    if index >= step.nodes.len() {
        GraphNodeState::Normal
    } else if step.active_node == Some(index) {
        GraphNodeState::Active
    } else if step.visited.contains(&index) {
        GraphNodeState::Visited
    } else if step.frontier.contains(&index) {
        GraphNodeState::Frontier
    } else {
        GraphNodeState::Normal
    }
}

pub fn graph_node_tag(state: GraphNodeState) -> &'static str {
    match state {
        GraphNodeState::Normal => "",
        GraphNodeState::Visited => "ok",
        GraphNodeState::Frontier => "frontier",
        GraphNodeState::Active => "active",
    }
}

/// Canvas-safe tag color for the active node (drawn on `surface_code`).
pub fn active_tag_color(tokens: &ThemeTokens) -> u32 {
    tokens.accent_text
}

fn paint_edges(
    window: &mut Window,
    origin: gpui_kit::Point<gpui_kit::Pixels>,
    edges: &[GraphPaintEdge],
) {
    for edge in edges {
        let dx = edge.to.0 - edge.from.0;
        let dy = edge.to.1 - edge.from.1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 0.001 {
            continue;
        }
        let mut builder = PathBuilder::stroke(px(edge.stroke));
        builder.move_to(origin + point(px(edge.from.0), px(edge.from.1)));
        builder.line_to(origin + point(px(edge.to.0), px(edge.to.1)));
        if let Ok(path) = builder.build() {
            window.paint_path(path, rgb(edge.color));
        }
        if edge.arrow {
            let ux = dx / len;
            let uy = dy / len;
            let size = 6.5_f32;
            let half = 3.4_f32;
            let base = (edge.to.0 - ux * size, edge.to.1 - uy * size);
            let mut head = PathBuilder::fill();
            head.move_to(origin + point(px(edge.to.0), px(edge.to.1)));
            head.line_to(origin + point(
                px(base.0 - uy * half),
                px(base.1 + ux * half),
            ));
            head.line_to(origin + point(
                px(base.0 + uy * half),
                px(base.1 - ux * half),
            ));
            head.close();
            if let Ok(path) = head.build() {
                window.paint_path(path, rgb(edge.color));
            }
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

fn short_label(label: &str) -> String {
    if label.chars().count() <= 4 {
        label.to_string()
    } else {
        let mut out: String = label.chars().take(3).collect();
        out.push('…');
        out
    }
}

pub fn render(step: &GraphStep, tokens: &ThemeTokens) -> AnyElement {
    let palette = VizPalette::from_tokens(tokens);
    let mut root = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .text_color(rgb(palette.ink));
    let n = step.nodes.len();
    if n == 0 {
        return root
            .child(dot_grid_canvas(tokens).child(empty_note(tokens, "empty graph")))
            .into_any_element();
    }

    let (span_x, span_y) = graph_bounds(&step.nodes);
    let (min_x, min_y) = graph_min(&step.nodes);
    let usable_w = PLOT_W - 2.0 * PLOT_PAD;
    let usable_h = PLOT_H - 2.0 * PLOT_PAD;
    let positions: Vec<(f32, f32)> = step
        .nodes
        .iter()
        .map(|node| {
            let x = finite_or_zero(node.x);
            let y = finite_or_zero(node.y);
            let nx = if span_x > 0.0 {
                (x - min_x) / span_x
            } else {
                0.5
            };
            let ny = if span_y > 0.0 {
                (y - min_y) / span_y
            } else {
                0.5
            };
            (PLOT_PAD + nx * usable_w, PLOT_PAD + ny * usable_h)
        })
        .collect();

    let mut paint_edges_list: Vec<GraphPaintEdge> = Vec::new();
    let mut edge_labels: Vec<(f32, f32, String)> = Vec::new();
    for (index, edge) in step.edges.iter().enumerate() {
        if edge.from >= n || edge.to >= n {
            continue;
        }
        let from = positions[edge.from];
        let to = positions[edge.to];
        let active = step.active_edge == Some(index);
        let (sx, sy, ex, ey) = edge_geometry(from, to, edge.directed);
        paint_edges_list.push(GraphPaintEdge {
            from: (sx, sy),
            to: (ex, ey),
            color: if active {
                palette.active
            } else {
                palette.ink_secondary
            },
            stroke: if active {
                ACTIVE_EDGE_STROKE
            } else {
                EDGE_STROKE
            },
            arrow: edge.directed,
        });
        let text = match (&edge.label, edge.weight) {
            (Some(label), Some(weight)) if !label.is_empty() => format!("{label}·{weight}"),
            (Some(label), _) if !label.is_empty() => label.clone(),
            (_, Some(weight)) => weight.to_string(),
            _ => String::new(),
        };
        if !text.is_empty() {
            edge_labels.push(((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0, text));
        }
    }

    let mut header = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(6.));
    let mut has_badges = false;
    if let Some(active) = step.active_node
        && active < n
    {
        header = header.child(state_badge(&format!(
            "active {}",
            step.nodes[active].label
        )));
        has_badges = true;
    }
    if let Some(edge_index) = step.active_edge
        && edge_index < step.edges.len()
    {
        header = header.child(state_badge(&format!("edge {edge_index}")));
        has_badges = true;
    }
    let visited_count = step.visited.iter().filter(|i| **i < n).count();
    if visited_count > 0 {
        header = header.child(state_badge(&format!("ok {visited_count}")));
        has_badges = true;
    }
    let frontier_count = step
        .frontier
        .iter()
        .filter(|i| **i < n && step.active_node != Some(**i))
        .count();
    if frontier_count > 0 {
        header = header.child(state_badge(&format!("frontier {frontier_count}")));
        has_badges = true;
    }

    let mut dist_row = div().flex().flex_row().flex_wrap().gap(px(6.));
    let mut has_distances = false;
    for (index, distance) in step.distances.iter().enumerate() {
        if index >= n {
            break;
        }
        if let Some(value) = distance {
            let label = &step.nodes[index].label;
            dist_row = dist_row.child(chip(
                format!("dist[{label}]={value}"),
                palette.ink_secondary,
                palette.border,
            ));
            has_distances = true;
        }
    }

    let mut plot = div().relative().w(px(PLOT_W)).h(px(PLOT_H));
    plot = plot.child(
        canvas(move |_, _, _| {}, move |bounds, _, window, _| {
            paint_edges(window, bounds.origin, &paint_edges_list);
        })
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w(px(PLOT_W))
        .h(px(PLOT_H)),
    );

    for (mid_x, mid_y, text) in edge_labels {
        plot = plot.child(
            div()
                .absolute()
                .left(px((mid_x + 4.0).max(0.0)))
                .top(px((mid_y - 9.0).max(0.0)))
                .px(px(3.))
                .rounded(px(3.))
                .bg(rgb(palette.surface_code))
                .text_size(px(12.))
                .font_family(FONT_MONO)
                .text_color(rgb(palette.ink_secondary))
                .child(text),
        );
    }

    for (i, node) in step.nodes.iter().enumerate() {
        let (cx, cy) = positions[i];
        let state = graph_node_state(step, i);
        let (fill, border, text, tag_color) = match state {
            GraphNodeState::Active => (
                palette.active,
                palette.ink,
                ON_ACCENT_TEXT,
                active_tag_color(tokens),
            ),
            GraphNodeState::Visited => (
                palette.surface_2,
                palette.accent,
                palette.ink,
                palette.success,
            ),
            GraphNodeState::Frontier => (
                palette.surface,
                palette.warn,
                palette.ink,
                palette.warn,
            ),
            GraphNodeState::Normal => (
                palette.surface_2,
                palette.border,
                palette.ink,
                palette.ink_secondary,
            ),
        };
        let mut node_box = div()
            .absolute()
            .left(px(cx - NODE_RADIUS))
            .top(px(cy - NODE_RADIUS))
            .w(px(NODE_SIZE))
            .h(px(NODE_SIZE))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(NODE_RADIUS))
            .bg(rgb(fill))
            .border_1()
            .border_color(rgb(border))
            .text_size(px(14.))
            .font_family(FONT_MONO)
            .text_color(rgb(text))
            .child(short_label(&node.label));
        if state == GraphNodeState::Active {
            node_box = node_box.border_2();
        }
        if state == GraphNodeState::Frontier {
            node_box = node_box.border_dashed();
        }
        plot = plot.child(node_box);

        let tag = graph_node_tag(state);
        if !tag.is_empty() {
            plot = plot.child(
                div()
                    .absolute()
                    .left(px(cx - NODE_RADIUS - 12.0))
                    .top(px(cy + NODE_RADIUS + 3.0))
                    .w(px(NODE_SIZE + 24.0))
                    .flex()
                    .justify_center()
                    .text_size(px(12.))
                    .font_family(FONT_MONO)
                    .text_color(rgb(tag_color))
                    .child(tag),
            );
        }
    }

    let legend = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(6.))
        .child(state_badge("ok = visited"))
        .child(state_badge("frontier = frontier (dashed)"))
        .child(state_badge("active = active node"))
        .child(state_badge("edge = active edge"));

    if has_badges {
        root = root.child(header);
    }
    if has_distances {
        root = root.child(dist_row);
    }
    root = root.child(
        dot_grid_canvas(tokens)
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .id("viz-graph-scroll")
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
    use dsa_core::trace::{GraphEdge, GraphNode, GraphStep, LineMap, StepMeta};
    use std::collections::BTreeMap;

    fn node(id: &str, x: f32, y: f32) -> GraphNode {
        GraphNode {
            id: id.to_string(),
            label: id.to_string(),
            x,
            y,
        }
    }

    fn step(
        nodes: Vec<GraphNode>,
        edges: Vec<GraphEdge>,
        visited: Vec<usize>,
        frontier: Vec<usize>,
        active_node: Option<usize>,
        active_edge: Option<usize>,
    ) -> GraphStep {
        GraphStep {
            meta: StepMeta {
                step_index: 0,
                narration: String::new(),
                variables: BTreeMap::new(),
                line_map: LineMap::default(),
            },
            nodes,
            edges,
            visited,
            frontier,
            active_node,
            active_edge,
            distances: Vec::new(),
        }
    }

    #[test]
    fn graph_bounds_nonempty_and_empty() {
        assert_eq!(graph_bounds(&[]), (0.0, 0.0));
        let nodes = vec![node("a", 1.0, 2.0), node("b", 4.0, 7.5)];
        assert_eq!(graph_bounds(&nodes), (3.0, 5.5));
        let single = vec![node("a", 2.0, 3.0)];
        assert_eq!(graph_bounds(&single), (0.0, 0.0));
        let bad = vec![node("a", f32::NAN, 1.0), node("b", 2.0, f32::INFINITY)];
        let (w, h) = graph_bounds(&bad);
        assert!(w.is_finite() && h.is_finite());
        assert!(w >= 0.0 && h >= 0.0);
    }

    #[test]
    fn edge_geometry_directed_flag() {
        let from = (0.0, 0.0);
        let to = (100.0, 0.0);
        let (sx, sy, ex, ey) = edge_geometry(from, to, false);
        let (dsx, dsy, dex, dey) = edge_geometry(from, to, true);
        assert!(sx > from.0 && sx < to.0);
        assert_eq!((sx, sy), (dsx, dsy));
        assert!(ex < to.0 && ex > sx);
        assert!(dex < ex, "directed edges trim further for the arrowhead");
        assert!(dex > sx);
        assert_eq!(ey, 0.0);
        assert_eq!(dey, 0.0);
        let (a, b, c, d) = edge_geometry((5.0, 5.0), (5.0, 5.0), true);
        assert!(a.is_finite() && b.is_finite() && c.is_finite() && d.is_finite());
    }

    #[test]
    fn graph_node_states_and_tags() {
        let s = step(
            vec![
                node("a", 0.0, 0.0),
                node("b", 1.0, 0.0),
                node("c", 2.0, 0.0),
                node("d", 3.0, 0.0),
            ],
            Vec::new(),
            vec![0, 1],
            vec![2],
            Some(0),
            Some(0),
        );
        assert_eq!(graph_node_state(&s, 0), GraphNodeState::Active);
        assert_eq!(graph_node_state(&s, 1), GraphNodeState::Visited);
        assert_eq!(graph_node_state(&s, 2), GraphNodeState::Frontier);
        assert_eq!(graph_node_state(&s, 3), GraphNodeState::Normal);
        assert_eq!(graph_node_state(&s, 99), GraphNodeState::Normal);
        assert_eq!(graph_node_tag(GraphNodeState::Active), "active");
        assert_eq!(graph_node_tag(GraphNodeState::Visited), "ok");
        assert_eq!(graph_node_tag(GraphNodeState::Frontier), "frontier");
        assert_eq!(graph_node_tag(GraphNodeState::Normal), "");
    }

    #[test]
    fn active_tag_color_is_surface_safe_in_both_themes() {
        use crate::theme::{ThemeMode, contrast_ratio};
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let tokens = mode.tokens();
            let tag = active_tag_color(&tokens);
            assert_eq!(tag, tokens.accent_text);
            assert_ne!(tag, tokens.surface_code);
            assert!(
                contrast_ratio(tag, tokens.surface_code) >= 4.5,
                "{mode:?} active tag/surface_code = {}",
                contrast_ratio(tag, tokens.surface_code)
            );
            assert!(
                contrast_ratio(ON_ACCENT_TEXT, tokens.accent) >= 4.5,
                "{mode:?} on-accent/accent = {}",
                contrast_ratio(ON_ACCENT_TEXT, tokens.accent)
            );
        }
    }

    #[test]
    fn graph_render_handles_empty_and_populated_without_panicking() {
        for mode in [crate::theme::ThemeMode::Dark, crate::theme::ThemeMode::Light] {
            let tokens = mode.tokens();
            let empty = step(Vec::new(), Vec::new(), Vec::new(), Vec::new(), None, None);
            let _ = render(&empty, &tokens);
            let mut populated = step(
                vec![node("a", 0.0, 0.0), node("b", 1.0, 1.0), node("c", 0.5, 1.0)],
                vec![
                    GraphEdge {
                        from: 0,
                        to: 1,
                        weight: Some(7),
                        directed: true,
                        label: Some("e".to_string()),
                    },
                    GraphEdge {
                        from: 1,
                        to: 2,
                        weight: None,
                        directed: false,
                        label: None,
                    },
                    GraphEdge {
                        from: 2,
                        to: 9,
                        weight: None,
                        directed: false,
                        label: None,
                    },
                ],
                vec![0],
                vec![1],
                Some(0),
                Some(0),
            );
            populated.distances = vec![Some(0), Some(7), None];
            let _ = render(&populated, &tokens);
        }
    }
}
