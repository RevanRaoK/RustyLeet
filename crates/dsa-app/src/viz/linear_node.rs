//! Linear-node visualizer: linked list chain with pointer chips and cycle cue.

use std::collections::BTreeMap;

use dsa_core::trace::{LinearNode, LinearNodeStep};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, PathBuilder, Window, canvas, div, point, px, rgb};

use crate::theme::{FONT_MONO, ThemeTokens};
use crate::viz::{VizPalette, dot_grid_canvas, empty_note, state_badge, var_chips};

pub const NODE_W: f32 = 92.0;
pub const NODE_H: f32 = 56.0;
const NODE_CENTER_Y: f32 = 72.0;
const PLOT_H: f32 = 240.0;
const MIN_WIDTH: f32 = 560.0;
const TERM_W: f32 = 56.0;
const TERM_H: f32 = 30.0;
const TERM_RESERVE: f32 = TERM_W + 20.0;
const EDGE_STROKE: f32 = 1.5;
const ROUTE_Y: f32 = 196.0;

const POINTER_SLOT_H: f32 = 18.0;
const POINTER_BASE_Y: f32 = NODE_CENTER_Y + NODE_H / 2.0 + 6.0;
const NOTES_ROW_Y: f32 = 214.0;

struct EdgePath {
    points: Vec<(f32, f32)>,
    color: u32,
    dashed: bool,
    arrow: bool,
}

/// Horizontal chain centers: nodes evenly spread across `width`, y fixed.
/// Empty input or non-positive/non-finite width yields no positions.
pub fn node_positions(count: usize, width: f32) -> Vec<(f32, f32)> {
    if count == 0 || !width.is_finite() || width <= 0.0 {
        return Vec::new();
    }
    let stride = width / count as f32;
    (0..count)
        .map(|i| ((i as f32 + 0.5) * stride, NODE_CENTER_Y))
        .collect()
}

/// True if following `next` from any node revisits a node (bounds- and
/// self-loop-safe). Out-of-range targets terminate without a cycle.
pub fn has_cycle(nodes: &[LinearNode]) -> bool {
    let n = nodes.len();
    for start in 0..n {
        let mut seen = vec![false; n];
        let mut cur = start;
        loop {
            if seen[cur] {
                return true;
            }
            seen[cur] = true;
            match nodes[cur].next {
                Some(next) if next < n => cur = next,
                _ => break,
            }
        }
    }
    false
}

fn push_edge(
    edges: &mut Vec<EdgePath>,
    points: Vec<(f32, f32)>,
    color: u32,
    dashed: bool,
) {
    edges.push(EdgePath {
        points,
        color,
        dashed,
        arrow: true,
    });
}

fn paint_edges(window: &mut Window, origin: gpui_kit::Point<gpui_kit::Pixels>, edges: &[EdgePath]) {
    for edge in edges {
        if edge.points.len() < 2 {
            continue;
        }
        let mut builder = PathBuilder::stroke(px(EDGE_STROKE));
        if edge.dashed {
            builder = builder.dash_array(&[px(5.), px(3.)]);
        }
        let first = edge.points[0];
        builder.move_to(origin + point(px(first.0), px(first.1)));
        for &(x, y) in &edge.points[1..] {
            builder.line_to(origin + point(px(x), px(y)));
        }
        if let Ok(path) = builder.build() {
            window.paint_path(path, rgb(edge.color));
        }
        if edge.arrow {
            let (ax, ay) = edge.points[edge.points.len() - 2];
            let (bx, by) = *edge.points.last().expect("checked length");
            let dx = bx - ax;
            let dy = by - ay;
            let len = (dx * dx + dy * dy).sqrt().max(0.001);
            let ux = dx / len;
            let uy = dy / len;
            let half = 3.2_f32;
            let size = 6.0_f32;
            let base = (bx - ux * size, by - uy * size);
            let mut head = PathBuilder::fill();
            head.move_to(origin + point(px(bx), px(by)));
            head.line_to(origin + point(px(base.0 - uy * half), px(base.1 + ux * half)));
            head.line_to(origin + point(px(base.0 + uy * half), px(base.1 - ux * half)));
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

pub fn render(step: &LinearNodeStep, tokens: &ThemeTokens) -> AnyElement {
    let palette = VizPalette::from_tokens(tokens);
    let mut root = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .text_color(rgb(palette.ink));
    let count = step.nodes.len();
    if count == 0 {
        return root
            .child(dot_grid_canvas(tokens).child(empty_note(tokens, "empty node list")))
            .into_any_element();
    }

    let cycle = has_cycle(&step.nodes);
    let tail_null = step.nodes.last().is_some_and(|node| node.next.is_none());
    let reserve = if tail_null { TERM_RESERVE } else { 0.0 };
    let chain_width = MIN_WIDTH.max(
        count as f32 * NODE_W + (count.saturating_sub(1)) as f32 * 32.0 + 32.0 + reserve,
    );
    let positions = node_positions(count, chain_width - reserve);
    let term_left = (chain_width - reserve) + 16.0;

    let mut header = div().flex().flex_row().flex_wrap().gap(px(6.)).items_center();
    let mut has_badges = false;
    if let Some(active) = step.active && active < count {
        header = header.child(state_badge(&format!("active {active}")));
        has_badges = true;
    }
    let visited_count = step.visited.iter().filter(|index| **index < count).count();
    if visited_count > 0 {
        header = header.child(state_badge(&format!("ok {visited_count}")));
        has_badges = true;
    }
    if cycle {
        header = header.child(state_badge("cycle"));
        has_badges = true;
    }

    let mut edges: Vec<EdgePath> = Vec::new();
    let bottom = NODE_CENTER_Y + NODE_H / 2.0;
    for (i, node) in step.nodes.iter().enumerate() {
        let (xi, _) = positions[i];
        let Some(next) = node.next else { continue };
        if next >= count {
            continue;
        }
        let (xj, _) = positions[next];
        if next == i + 1 {
            push_edge(
                &mut edges,
                vec![
                    (xi + NODE_W / 2.0, NODE_CENTER_Y),
                    (xj - NODE_W / 2.0, NODE_CENTER_Y),
                ],
                palette.ink_secondary,
                false,
            );
        } else if next == i {
            push_edge(
                &mut edges,
                vec![
                    (xi + 10.0, bottom),
                    (xi + 10.0, ROUTE_Y),
                    (xi - 10.0, ROUTE_Y),
                    (xi - 10.0, bottom),
                ],
                palette.warn,
                true,
            );
        } else {
            push_edge(
                &mut edges,
                vec![
                    (xi, bottom),
                    (xi, ROUTE_Y),
                    (xj, ROUTE_Y),
                    (xj, bottom),
                ],
                palette.warn,
                true,
            );
        }
    }
    if tail_null {
        let last = count - 1;
        let (x, y) = positions[last];
        push_edge(
            &mut edges,
            vec![(x + NODE_W / 2.0, y), (term_left, y)],
            palette.ink_secondary,
            false,
        );
    }

    let mut plot = div()
        .relative()
        .w(px(chain_width))
        .h(px(PLOT_H));
    let canvas_width = chain_width;
    plot = plot.child(
        canvas(move |_, _, _| {}, move |bounds, _, window, _| {
            paint_edges(window, bounds.origin, &edges);
        })
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w(px(canvas_width))
        .h(px(PLOT_H)),
    );

    let mut pointer_groups: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    let mut null_pointers: Vec<String> = Vec::new();
    for (name, target) in &step.pointers {
        match target {
            Some(index) if *index < count => {
                pointer_groups.entry(*index).or_default().push(name.clone());
            }
            Some(index) => null_pointers.push(format!("{name}=?{index}")),
            None => null_pointers.push(format!("{name}=null")),
        }
    }

    for (i, node) in step.nodes.iter().enumerate() {
        let (x, y) = positions[i];
        let left = x - NODE_W / 2.0;
        let top = y - NODE_H / 2.0;
        let is_active = step.active == Some(i);
        let is_visited = step.visited.contains(&i);
        let tag = if is_active {
            "active"
        } else if is_visited {
            "ok"
        } else {
            ""
        };
        let border = if is_active {
            palette.active
        } else if is_visited {
            palette.sorted
        } else {
            palette.border
        };
        let tag_color = if is_active {
            palette.write
        } else {
            palette.sorted
        };

        if node.id != node.label {
            plot = plot.child(
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(top - 18.0))
                    .w(px(NODE_W))
                    .flex()
                    .justify_center()
                    .text_size(px(12.))
                    .font_family(FONT_MONO)
                    .text_color(rgb(palette.ink_secondary))
                    .child(node.id.clone()),
            );
        }
        let next_stub = match node.next {
            Some(next) if next < count => format!("next→{next}"),
            Some(next) => format!("next→?{next}"),
            None => "next→null".to_string(),
        };
        let mut node_box = div()
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(NODE_W))
            .h(px(NODE_H))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(2.))
            .rounded(px(8.))
            .bg(rgb(palette.surface_2))
            .border_1()
            .border_color(rgb(border))
            .child(
                div()
                    .text_size(px(14.))
                    .font_family(FONT_MONO)
                    .text_color(rgb(palette.ink))
                    .child(node.label.clone()),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .font_family(FONT_MONO)
                    .text_color(rgb(palette.ink_secondary))
                    .child(next_stub),
            );
        if is_active {
            node_box = node_box.border_2();
        }
        plot = plot.child(node_box);

        if !tag.is_empty() {
            plot = plot.child(
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(top - 18.0))
                    .w(px(NODE_W))
                    .flex()
                    .justify_end()
                    .text_size(px(12.))
                    .font_family(FONT_MONO)
                    .text_color(rgb(tag_color))
                    .child(tag),
            );
        }

        if let Some(names) = pointer_groups.get(&i) {
            for (slot, name) in names.iter().enumerate() {
                plot = plot.child(
                    div()
                        .absolute()
                        .left(px((x - 44.0).max(0.0)))
                        .top(px(POINTER_BASE_Y + slot as f32 * POINTER_SLOT_H))
                        .w(px(88.0))
                        .flex()
                        .justify_center()
                        .child(chip(name.clone(), palette.ink_secondary, palette.border)),
                );
            }
        }
    }

    if tail_null {
        let term_top = NODE_CENTER_Y - TERM_H / 2.0;
        plot = plot.child(
            div()
                .absolute()
                .left(px(term_left))
                .top(px(term_top))
                .w(px(TERM_W))
                .h(px(TERM_H))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.))
                .border_1()
                .border_dashed()
                .border_color(rgb(palette.border))
                .text_size(px(12.))
                .font_family(FONT_MONO)
                .text_color(rgb(palette.ink_secondary))
                .child("null"),
        );
    }

    if !null_pointers.is_empty() {
        let mut row = div()
            .absolute()
            .left(px(12.0))
            .top(px(NOTES_ROW_Y))
            .w(px((chain_width - 24.0).max(1.0)))
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(px(6.));
        if cycle {
            row = row.child(chip(
                "cycle · dashed return".to_string(),
                palette.warn,
                palette.warn,
            ));
        }
        for label in null_pointers {
            row = row.child(chip(label, palette.ink_secondary, palette.border));
        }
        plot = plot.child(row);
    } else if cycle {
        plot = plot.child(
            div()
                .absolute()
                .left(px(12.0))
                .top(px(NOTES_ROW_Y))
                .child(chip(
                    "cycle · dashed return".to_string(),
                    palette.warn,
                    palette.warn,
                )),
        );
    }

    if has_badges {
        root = root.child(header);
    }
    root = root.child(
        div()
            .id("viz-linear-node-scroll")
            .overflow_x_scroll()
            .child(dot_grid_canvas(tokens).child(plot)),
    );
    if !step.meta.variables.is_empty() {
        root = root.child(var_chips(&step.meta.variables));
    }
    root.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dsa_core::trace::{LineMap, LinearNode, StepMeta};
    use std::collections::BTreeMap;

    fn node(id: &str, next: Option<usize>) -> LinearNode {
        LinearNode {
            id: id.to_string(),
            label: id.to_string(),
            next,
        }
    }

    fn step(nodes: Vec<LinearNode>) -> LinearNodeStep {
        LinearNodeStep {
            meta: StepMeta {
                step_index: 0,
                narration: String::new(),
                variables: BTreeMap::new(),
                line_map: LineMap::default(),
            },
            nodes,
            active: None,
            visited: Vec::new(),
            pointers: BTreeMap::new(),
        }
    }

    #[test]
    fn linear_node_positions_spaced_within_width() {
        assert!(node_positions(0, 400.0).is_empty());
        assert!(node_positions(3, 0.0).is_empty());
        assert!(node_positions(3, -10.0).is_empty());
        assert!(node_positions(3, f32::NAN).is_empty());
        assert!(node_positions(3, f32::INFINITY).is_empty());

        let pos = node_positions(4, 500.0);
        assert_eq!(pos.len(), 4);
        for &(x, y) in &pos {
            assert!(x.is_finite() && y.is_finite());
            assert!((0.0..=500.0).contains(&x));
        }
        for pair in pos.windows(2) {
            assert!(pair[0].0 < pair[1].0, "positions must increase left to right");
            assert_eq!(pair[0].1, pair[1].1);
        }
        assert_eq!(pos, node_positions(4, 500.0));

        let single = node_positions(1, 200.0);
        assert_eq!(single.len(), 1);
        assert!((single[0].0 - 100.0).abs() < 0.01);
    }

    #[test]
    fn linear_node_cycle_pointer_detected() {
        let chain = vec![node("a", Some(1)), node("b", None)];
        assert!(!has_cycle(&chain));
        assert!(!has_cycle(&[]));

        let cycle = vec![node("a", Some(1)), node("b", Some(0))];
        assert!(has_cycle(&cycle));

        let self_loop = vec![node("a", Some(0))];
        assert!(has_cycle(&self_loop));

        let tail_into_cycle = vec![
            node("a", Some(1)),
            node("b", Some(2)),
            node("c", Some(1)),
        ];
        assert!(has_cycle(&tail_into_cycle));

        let out_of_range = vec![node("a", Some(9))];
        assert!(!has_cycle(&out_of_range));
    }

    #[test]
    fn linear_node_render_handles_empty_and_cycle_without_panicking() {
        let tokens = crate::theme::ThemeMode::Dark.tokens();
        let _ = render(&step(Vec::new()), &tokens);
        let cyclic = step(vec![node("a", Some(1)), node("b", Some(0))]);
        let _ = render(&cyclic, &tokens);
        let terminated = step(vec![node("a", Some(1)), node("b", None)]);
        let _ = render(&terminated, &tokens);
    }
}
