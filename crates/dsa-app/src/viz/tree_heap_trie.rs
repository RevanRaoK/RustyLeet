//! Tree/heap/trie visualizer: cycle-safe depth layout with painted edges.

use dsa_core::trace::{TreeHeapTrieStep, VisNode};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, PathBuilder, Window, canvas, div, point, px, rgb};

use crate::theme::{FONT_MONO, ThemeTokens};
use crate::viz::{VizPalette, dot_grid_canvas, empty_note, state_badge, var_chips};

pub const NODE_W: f32 = 96.0;
pub const NODE_H: f32 = 56.0;
const ROW_STRIDE: f32 = 96.0;
const TOP_PAD: f32 = 28.0;
const MIN_WIDTH: f32 = 640.0;
const DEFAULT_LAYOUT_WIDTH: f32 = 640.0;
const DEFAULT_LAYOUT_HEIGHT: f32 = 320.0;
const EDGE_STROKE: f32 = 1.5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodeRect {
    pub index: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

fn sanitize_dim(value: f32, fallback: f32) -> f32 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        fallback
    }
}

/// Depth from the parent chain, bounded by the node count so cycles terminate.
fn depth_of(nodes: &[VisNode], index: usize) -> usize {
    let n = nodes.len();
    if index >= n {
        return 0;
    }
    let mut depth = 0;
    let mut cur = index;
    let mut seen = vec![false; n];
    seen[cur] = true;
    while let Some(parent) = nodes[cur].parent {
        if parent >= n || seen[parent] || depth >= n {
            break;
        }
        seen[parent] = true;
        cur = parent;
        depth += 1;
    }
    depth
}

fn child_lists(nodes: &[VisNode]) -> Vec<Vec<usize>> {
    let n = nodes.len();
    let mut kids: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, node) in nodes.iter().enumerate() {
        for &child in &node.children {
            if child < n && child != i && !kids[i].contains(&child) {
                kids[i].push(child);
            }
        }
    }
    for (j, node) in nodes.iter().enumerate() {
        if let Some(parent) = node.parent
            && parent < n
            && parent != j
            && !kids[parent].contains(&j)
        {
            kids[parent].push(j);
        }
    }
    kids
}

fn assign_slot(
    index: usize,
    kids: &[Vec<usize>],
    visited: &mut [bool],
    slots: &mut [Option<f32>],
    next_slot: &mut f32,
) -> f32 {
    if let Some(slot) = slots[index] {
        return slot;
    }
    visited[index] = true;
    let mut child_slots = Vec::new();
    for &child in &kids[index] {
        if visited[child] {
            continue;
        }
        child_slots.push(assign_slot(child, kids, visited, slots, next_slot));
    }
    let slot = if let Some(first) = child_slots.first() {
        let last = *child_slots.last().expect("first exists");
        (first + last) / 2.0
    } else {
        let slot = *next_slot;
        *next_slot += 1.0;
        slot
    };
    slots[index] = Some(slot);
    slot
}

/// Deterministic tree layout. `x`/`y` are the top-left corner of each node
/// rect. Nodes are placed by depth (parent chain) and spread horizontally by
/// DFS leaf slot, so siblings keep `children` order. Cycles, missing roots and
/// forests are bounded and never loop. Returns one rect per node, in index order.
pub fn tree_layout(
    nodes: &[VisNode],
    root: Option<usize>,
    width: f32,
    height: f32,
) -> Vec<NodeRect> {
    let n = nodes.len();
    if n == 0 {
        return Vec::new();
    }
    let width = sanitize_dim(width, DEFAULT_LAYOUT_WIDTH);
    let height = sanitize_dim(height, DEFAULT_LAYOUT_HEIGHT);
    let w = NODE_W.min(width);
    let h = NODE_H.min(height);

    let kids = child_lists(nodes);
    let mut slots: Vec<Option<f32>> = vec![None; n];
    let mut visited = vec![false; n];
    let mut next_slot = 0.0_f32;

    let mut roots: Vec<usize> = Vec::new();
    if let Some(r) = root
        && r < n
    {
        roots.push(r);
    }
    for (i, node) in nodes.iter().enumerate() {
        if node.parent.is_none() && !roots.contains(&i) {
            roots.push(i);
        }
    }
    for i in 0..n {
        if !roots.contains(&i) {
            roots.push(i);
        }
    }
    for r in roots {
        if !visited[r] {
            assign_slot(r, &kids, &mut visited, &mut slots, &mut next_slot);
        }
    }
    let total_slots = next_slot.max(1.0);
    let depths: Vec<usize> = (0..n).map(|i| depth_of(nodes, i)).collect();
    let max_depth = depths.iter().copied().max().unwrap_or(0);
    let avail_y = (height - h).max(0.0);

    (0..n)
        .map(|i| {
            let slot = slots[i].unwrap_or(0.0);
            let center_x = if total_slots <= 1.0 {
                width / 2.0
            } else {
                w / 2.0 + slot / (total_slots - 1.0) * (width - w)
            };
            let x = (center_x - w / 2.0).clamp(0.0, (width - w).max(0.0));
            let y = if max_depth == 0 {
                avail_y / 2.0
            } else {
                avail_y * depths[i] as f32 / max_depth as f32
            };
            NodeRect {
                index: i,
                x,
                y,
                w,
                h,
            }
        })
        .collect()
}

struct TreeEdge {
    from: (f32, f32),
    to: (f32, f32),
    color: u32,
}

fn paint_tree_edges(
    window: &mut Window,
    origin: gpui_kit::Point<gpui_kit::Pixels>,
    edges: &[TreeEdge],
) {
    for edge in edges {
        let mut builder = PathBuilder::stroke(px(EDGE_STROKE));
        builder.move_to(origin + point(px(edge.from.0), px(edge.from.1)));
        builder.line_to(origin + point(px(edge.to.0), px(edge.to.1)));
        if let Ok(path) = builder.build() {
            window.paint_path(path, rgb(edge.color));
        }
        let dx = edge.to.0 - edge.from.0;
        let dy = edge.to.1 - edge.from.1;
        let len = (dx * dx + dy * dy).sqrt().max(0.001);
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

fn collect_edges(step: &TreeHeapTrieStep) -> Vec<(usize, usize, String)> {
    let n = step.nodes.len();
    let mut edges: Vec<(usize, usize, String)> = Vec::new();
    for (i, node) in step.nodes.iter().enumerate() {
        for (k, &child) in node.children.iter().enumerate() {
            if child < n && child != i && !edges.iter().any(|e| e.0 == i && e.1 == child) {
                let label = node.edge_labels.get(k).cloned().unwrap_or_default();
                edges.push((i, child, label));
            }
        }
    }
    for (j, node) in step.nodes.iter().enumerate() {
        if let Some(parent) = node.parent
            && parent < n
            && parent != j
            && !edges.iter().any(|e| e.0 == parent && e.1 == j)
        {
            let label = step.nodes[parent]
                .children
                .iter()
                .position(|&c| c == j)
                .and_then(|k| step.nodes[parent].edge_labels.get(k).cloned())
                .unwrap_or_default();
            edges.push((parent, j, label));
        }
    }
    edges
}

fn node_tag(step: &TreeHeapTrieStep, index: usize) -> (&'static str, u32, bool) {
    if step.active == Some(index) {
        ("active", 0, false)
    } else if step.compare.contains(&index) && step.highlighted.contains(&index) {
        ("cmp·set", 1, true)
    } else if step.compare.contains(&index) {
        ("cmp", 1, false)
    } else if step.highlighted.contains(&index) {
        ("set", 1, true)
    } else {
        ("", 0, false)
    }
}

fn tree_chip(text: String, color: u32, border: u32) -> Div {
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

pub fn render(step: &TreeHeapTrieStep, tokens: &ThemeTokens) -> AnyElement {
    let palette = VizPalette::from_tokens(tokens);
    let mut root = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .text_color(rgb(palette.ink));
    let n = step.nodes.len();
    if n == 0 {
        return root
            .child(dot_grid_canvas(tokens).child(empty_note(tokens, "empty tree")))
            .into_any_element();
    }

    let max_depth = (0..n).map(|i| depth_of(&step.nodes, i)).max().unwrap_or(0);
    let width = MIN_WIDTH.max(n as f32 * (NODE_W + 12.0));
    let height = max_depth as f32 * ROW_STRIDE + NODE_H;
    let rects = tree_layout(&step.nodes, step.root, width, height);
    let canvas_h = height + TOP_PAD + 20.0;

    let mut header = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(6.))
        .items_center();
    let mut has_badges = false;
    if let Some(active) = step.active
        && active < n
    {
        header = header.child(state_badge(&format!("active {active}")));
        has_badges = true;
    }
    let highlighted: Vec<usize> = step
        .highlighted
        .iter()
        .copied()
        .filter(|i| *i < n)
        .collect();
    if !highlighted.is_empty() {
        header = header.child(state_badge(&format!("set {}", highlighted.len())));
        has_badges = true;
    }
    let compare: Vec<usize> = step.compare.iter().copied().filter(|i| *i < n).collect();
    if !compare.is_empty() {
        let list = compare
            .iter()
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join("·");
        header = header.child(state_badge(&format!("cmp {list}")));
        has_badges = true;
    }

    let edge_pairs = collect_edges(step);
    let mut tree_edges: Vec<TreeEdge> = Vec::new();
    let mut edge_labels: Vec<(f32, f32, String)> = Vec::new();
    for (parent, child, label) in edge_pairs {
        let p = rects[parent];
        let c = rects[child];
        let from = (p.x + p.w / 2.0, p.y + TOP_PAD + p.h);
        let to = (c.x + c.w / 2.0, c.y + TOP_PAD);
        let active_edge = step.active == Some(parent) || step.active == Some(child);
        let color = if active_edge {
            palette.active
        } else {
            palette.ink_secondary
        };
        if !label.is_empty() {
            let mid = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
            edge_labels.push((mid.0, mid.1, label));
        }
        tree_edges.push(TreeEdge { from, to, color });
    }

    let mut plot = div().relative().w(px(width)).h(px(canvas_h));
    let plot_w = width;
    plot = plot.child(
        canvas(
            move |_, _, _| {},
            move |bounds, _, window, _| {
                paint_tree_edges(window, bounds.origin, &tree_edges);
            },
        )
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w(px(plot_w))
        .h(px(canvas_h)),
    );

    for (label_x, label_y, label) in edge_labels {
        plot = plot.child(
            div()
                .absolute()
                .left(px(label_x + 5.0))
                .top(px((label_y - 16.0).max(0.0)))
                .px(px(3.))
                .rounded(px(3.))
                .bg(rgb(palette.surface_code))
                .text_size(px(12.))
                .font_family(FONT_MONO)
                .text_color(rgb(palette.ink_secondary))
                .child(label),
        );
    }

    for (i, rect) in rects.iter().enumerate() {
        let node = &step.nodes[i];
        let (tag, kind, dashed) = node_tag(step, i);
        let border = match kind {
            0 if step.active == Some(i) => palette.active,
            0 => palette.border,
            _ => palette.warn,
        };
        let tag_color = if kind == 0 {
            palette.write
        } else {
            palette.warn
        };
        let top = rect.y + TOP_PAD;

        plot = plot.child(
            div()
                .absolute()
                .left(px(rect.x))
                .top(px((top - 18.0).max(0.0)))
                .w(px(rect.w))
                .flex()
                .justify_start()
                .text_size(px(12.))
                .font_family(FONT_MONO)
                .text_color(rgb(palette.dim))
                .child(format!("#{i}")),
        );
        if !tag.is_empty() {
            plot = plot.child(
                div()
                    .absolute()
                    .left(px(rect.x))
                    .top(px((top - 18.0).max(0.0)))
                    .w(px(rect.w))
                    .flex()
                    .justify_end()
                    .text_size(px(12.))
                    .font_family(FONT_MONO)
                    .text_color(rgb(tag_color))
                    .child(tag),
            );
        }

        let secondary = match node.value {
            Some(value) if value.to_string() != node.label => Some(format!("= {value}")),
            _ if node.id != node.label => Some(node.id.clone()),
            _ => None,
        };
        let mut node_box = div()
            .absolute()
            .left(px(rect.x))
            .top(px(top))
            .w(px(rect.w))
            .h(px(rect.h))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(2.))
            .rounded(px(10.))
            .bg(rgb(palette.surface_2))
            .border_1()
            .border_color(rgb(border))
            .child(
                div()
                    .text_size(px(14.))
                    .font_family(FONT_MONO)
                    .text_color(rgb(palette.ink))
                    .child(node.label.clone()),
            );
        if let Some(text) = secondary {
            node_box = node_box.child(
                div()
                    .text_size(px(12.))
                    .font_family(FONT_MONO)
                    .text_color(rgb(palette.ink_secondary))
                    .child(text),
            );
        }
        if dashed {
            node_box = node_box.border_dashed();
        }
        if step.active == Some(i) {
            node_box = node_box.border_2();
        }
        plot = plot.child(node_box);
    }

    if has_badges {
        root = root.child(header);
    }
    root = root.child(
        div()
            .id("viz-tree-heap-trie-scroll")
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
    use dsa_core::trace::{StepMeta, TreeHeapTrieStep, VisNode};
    use std::collections::BTreeMap;

    fn vis(id: &str, parent: Option<usize>, children: Vec<usize>) -> VisNode {
        VisNode {
            id: id.to_string(),
            label: id.to_string(),
            parent,
            children,
            edge_labels: Vec::new(),
            value: None,
        }
    }

    fn full_binary_tree() -> Vec<VisNode> {
        vec![
            vis("root", None, vec![1, 2]),
            vis("left", Some(0), vec![3, 4]),
            vis("right", Some(0), vec![5, 6]),
            vis("a", Some(1), vec![]),
            vis("b", Some(1), vec![]),
            vis("c", Some(2), vec![]),
            vis("d", Some(2), vec![]),
        ]
    }

    #[test]
    fn tree_layout_depth_and_sibling_order_no_overlap() {
        let nodes = full_binary_tree();
        let rects = tree_layout(&nodes, Some(0), 640.0, 320.0);
        assert_eq!(rects.len(), nodes.len());
        for (i, rect) in rects.iter().enumerate() {
            assert_eq!(rect.index, i);
            assert!(rect.x.is_finite() && rect.y.is_finite());
            assert!(rect.w > 0.0 && rect.h > 0.0);
            assert!(rect.x >= 0.0 && rect.x + rect.w <= 640.01);
            assert!(rect.y >= 0.0 && rect.y + rect.h <= 320.01);
        }
        // Depth increases down the tree.
        assert!(rects[0].y < rects[1].y);
        assert!(rects[1].y == rects[2].y);
        assert!(rects[1].y < rects[3].y);
        assert!(rects[3].y == rects[4].y);
        assert!(rects[4].y == rects[5].y);
        assert!(rects[5].y == rects[6].y);
        // Sibling order follows `children`.
        assert!(rects[1].x < rects[2].x);
        assert!(rects[3].x < rects[4].x);
        assert!(rects[4].x < rects[5].x);
        assert!(rects[5].x < rects[6].x);
        // Parent centered over its children's leaf slots.
        let mid_1 = (rects[1].x + rects[1].w / 2.0) as f64;
        let mid_2 = (rects[2].x + rects[2].w / 2.0) as f64;
        let mid_0 = (rects[0].x + rects[0].w / 2.0) as f64;
        assert!((mid_1 - mid_2).abs() > 1.0);
        assert!(mid_0 > mid_1 && mid_0 < mid_2);
        // No two rects at the same depth overlap horizontally.
        for i in 0..rects.len() {
            for j in (i + 1)..rects.len() {
                if (rects[i].y - rects[j].y).abs() < 0.01 {
                    let overlap = rects[i].x < rects[j].x + rects[j].w
                        && rects[j].x < rects[i].x + rects[i].w;
                    assert!(
                        !overlap,
                        "rects {i} and {j} overlap: {:?} {:?}",
                        rects[i], rects[j]
                    );
                }
            }
        }
        // Deterministic.
        assert_eq!(rects, tree_layout(&nodes, Some(0), 640.0, 320.0));
    }

    #[test]
    fn tree_layout_handles_degenerate_inputs() {
        assert!(tree_layout(&[], Some(0), 640.0, 320.0).is_empty());
        let nodes = full_binary_tree();
        // root None still lays out every node.
        let no_root = tree_layout(&nodes, None, 640.0, 320.0);
        assert_eq!(no_root.len(), nodes.len());
        assert!(no_root.iter().all(|r| r.x.is_finite() && r.y.is_finite()));
        // Non-finite / non-positive dimensions are sanitized.
        for (w, h) in [(0.0, 0.0), (-5.0, 100.0), (f32::NAN, f32::INFINITY)] {
            let rects = tree_layout(&nodes, Some(0), w, h);
            assert_eq!(rects.len(), nodes.len());
            assert!(rects.iter().all(|r| r.x.is_finite() && r.y.is_finite()));
        }
        // Multiple roots with parent=None are all placed.
        let forest = vec![vis("a", None, vec![]), vis("b", None, vec![])];
        let rects = tree_layout(&forest, None, 400.0, 200.0);
        assert_eq!(rects.len(), 2);
        assert!(rects[0].x < rects[1].x);
    }

    #[test]
    fn tree_layout_handles_cycle_safely() {
        let cyclic = vec![
            vis("a", Some(1), vec![1]),
            vis("b", Some(0), vec![0]),
            vis("c", Some(2), vec![]),
        ];
        let rects = tree_layout(&cyclic, Some(0), 480.0, 240.0);
        assert_eq!(rects.len(), 3);
        assert!(rects.iter().all(|r| {
            r.x.is_finite()
                && r.y.is_finite()
                && r.x >= 0.0
                && r.x + r.w <= 480.01
                && r.y >= 0.0
                && r.y + r.h <= 240.01
        }));
        let self_parent = vec![vis("loop", Some(0), vec![0])];
        let rects = tree_layout(&self_parent, Some(0), 320.0, 160.0);
        assert_eq!(rects.len(), 1);
        assert!(rects[0].x.is_finite() && rects[0].y.is_finite());
    }

    #[test]
    fn tree_render_handles_empty_and_populated_steps_without_panicking() {
        let tokens = crate::theme::ThemeMode::Dark.tokens();
        let empty = TreeHeapTrieStep {
            meta: StepMeta {
                step_index: 0,
                narration: String::new(),
                variables: BTreeMap::new(),
                line_map: Default::default(),
            },
            nodes: Vec::new(),
            root: None,
            active: None,
            highlighted: Vec::new(),
            compare: Vec::new(),
        };
        let _ = render(&empty, &tokens);
        let mut nodes = full_binary_tree();
        nodes[0].edge_labels = vec!["0".to_string(), "1".to_string()];
        let populated = TreeHeapTrieStep {
            meta: empty.meta.clone(),
            nodes,
            root: Some(0),
            active: Some(0),
            highlighted: vec![3],
            compare: vec![1, 2],
        };
        let _ = render(&populated, &tokens);
    }
}
