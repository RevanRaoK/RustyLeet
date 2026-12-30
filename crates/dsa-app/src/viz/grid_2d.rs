//! Grid2D visualizer: clamped cell layout with non-color state tags.

use dsa_core::trace::Grid2DStep;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, div, px, rgb};

use crate::theme::{FONT_MONO, ThemeTokens};
use crate::viz::{VizPalette, dot_grid_canvas, empty_note, state_badge, var_chips};

pub const GRID_GAP: f32 = 4.0;
pub const MIN_CELL: f32 = 22.0;
pub const MAX_CELL: f32 = 56.0;
/// Render minimum leaves room for a 12px value plus a 12px state tag.
const RENDER_MIN_CELL: f32 = 48.0;
const LAYOUT_WIDTH: f32 = 600.0;
const ON_ACCENT: u32 = 0xFFFFFF;
const HEADER_SPACE: f32 = 20.0;
const SIDE_SPACE: f32 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridCellRect {
    pub row: usize,
    pub col: usize,
    pub x: f32,
    pub y: f32,
    pub size: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellState {
    Normal,
    Visited,
    Active,
    Path,
    Frontier,
}

/// Fit `cols` square cells with fixed gaps into `width`, clamped to
/// `[min_cell, max_cell]`. Non-positive or non-finite widths fall back to
/// `min_cell`; callers can scroll horizontally when the minimum overflows.
pub fn grid_cell_rect(
    rows: usize,
    cols: usize,
    width: f32,
    max_cell: f32,
    min_cell: f32,
) -> Vec<GridCellRect> {
    if rows == 0 || cols == 0 {
        return Vec::new();
    }
    let max_cell = if max_cell.is_finite() && max_cell > 0.0 {
        max_cell
    } else {
        min_cell.max(1.0)
    };
    let min_cell = if min_cell.is_finite() && min_cell > 0.0 {
        min_cell.min(max_cell)
    } else {
        1.0
    };
    let width = if width.is_finite() && width > 0.0 {
        width
    } else {
        0.0
    };
    let gaps = GRID_GAP * (cols.saturating_sub(1)) as f32;
    let size = ((width - gaps) / cols as f32).clamp(min_cell, max_cell);
    let stride = size + GRID_GAP;
    let mut rects = Vec::with_capacity(rows * cols);
    for row in 0..rows {
        for col in 0..cols {
            rects.push(GridCellRect {
                row,
                col,
                x: col as f32 * stride,
                y: row as f32 * stride,
                size,
            });
        }
    }
    rects
}

/// Priority: active > path > frontier > visited > normal.
pub fn cell_state(step: &Grid2DStep, row: usize, col: usize) -> CellState {
    let target = [row, col];
    if step.active.contains(&target) {
        CellState::Active
    } else if step.path.contains(&target) {
        CellState::Path
    } else if step.frontier.contains(&target) {
        CellState::Frontier
    } else if step.visited.contains(&target) {
        CellState::Visited
    } else {
        CellState::Normal
    }
}

pub fn cell_tag(state: CellState) -> &'static str {
    match state {
        CellState::Normal => "",
        CellState::Visited => "vis",
        CellState::Active => "active",
        CellState::Path => "ok",
        CellState::Frontier => "set",
    }
}

struct CellStyle {
    fill: u32,
    border: u32,
    dashed: bool,
    text: u32,
    tag: u32,
}

fn cell_style(state: CellState, palette: &VizPalette) -> CellStyle {
    match state {
        CellState::Normal => CellStyle {
            fill: palette.surface,
            border: palette.border,
            dashed: false,
            text: palette.ink,
            tag: palette.ink_secondary,
        },
        CellState::Visited => CellStyle {
            fill: palette.surface_2,
            border: palette.border,
            dashed: false,
            text: palette.ink,
            tag: palette.ink_secondary,
        },
        CellState::Active => CellStyle {
            fill: palette.active,
            border: palette.ink,
            dashed: false,
            text: ON_ACCENT,
            tag: ON_ACCENT,
        },
        CellState::Path => CellStyle {
            fill: palette.accent,
            border: palette.accent,
            dashed: false,
            text: ON_ACCENT,
            tag: ON_ACCENT,
        },
        CellState::Frontier => CellStyle {
            fill: palette.surface,
            border: palette.warn,
            dashed: true,
            text: palette.ink,
            tag: palette.warn,
        },
    }
}

pub fn render(step: &Grid2DStep, tokens: &ThemeTokens) -> AnyElement {
    let palette = VizPalette::from_tokens(tokens);
    let mut root = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .text_color(rgb(palette.ink));
    if !step.meta.variables.is_empty() {
        root = root.child(var_chips(&step.meta.variables));
    }
    let rows = step.grid.len();
    let cols = step.grid.iter().map(Vec::len).max().unwrap_or(0);
    if rows == 0 || cols == 0 {
        return root
            .child(dot_grid_canvas(tokens).child(empty_note(tokens, "empty grid")))
            .into_any_element();
    }

    let rects = grid_cell_rect(rows, cols, LAYOUT_WIDTH, MAX_CELL, RENDER_MIN_CELL);
    let size = rects.first().map(|rect| rect.size).unwrap_or(RENDER_MIN_CELL);
    let grid_w = cols as f32 * size + (cols.saturating_sub(1)) as f32 * GRID_GAP;
    let grid_h = rows as f32 * size + (rows.saturating_sub(1)) as f32 * GRID_GAP;
    let mut plot = div()
        .relative()
        .w(px(SIDE_SPACE + grid_w))
        .h(px(HEADER_SPACE + grid_h));

    for col in 0..cols {
        let x = SIDE_SPACE + col as f32 * (size + GRID_GAP);
        plot = plot.child(
            div()
                .absolute()
                .left(px(x))
                .top(px(0.))
                .w(px(size))
                .flex()
                .justify_center()
                .text_size(px(12.))
                .font_family(FONT_MONO)
                .text_color(rgb(palette.ink_secondary))
                .child(col.to_string()),
        );
    }

    for row in 0..rows {
        let y = HEADER_SPACE + row as f32 * (size + GRID_GAP);
        plot = plot.child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(y))
                .w(px(SIDE_SPACE))
                .h(px(size))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.))
                .font_family(FONT_MONO)
                .text_color(rgb(palette.ink_secondary))
                .child(row.to_string()),
        );
        for col in 0..cols {
            let rect = rects[row * cols + col];
            let state = cell_state(step, row, col);
            let style = cell_style(state, &palette);
            let value = step
                .grid
                .get(row)
                .and_then(|line| line.get(col))
                .copied()
                .map(|value| value.to_string())
                .unwrap_or_else(|| "·".to_string());
            let mut cell = div()
                .absolute()
                .left(px(SIDE_SPACE + rect.x))
                .top(px(HEADER_SPACE + rect.y))
                .w(px(size))
                .h(px(size))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .bg(rgb(style.fill))
                .border_1()
                .border_color(rgb(style.border))
                .text_size(px(12.))
                .font_family(FONT_MONO)
                .text_color(rgb(style.text))
                .child(value);
            let tag = cell_tag(state);
            if !tag.is_empty() {
                cell = cell.child(
                    div()
                        .text_size(px(12.))
                        .font_family(FONT_MONO)
                        .text_color(rgb(style.tag))
                        .child(tag),
                );
            }
            if style.dashed {
                cell = cell.border_dashed();
            }
            plot = plot.child(cell);
        }
    }

    let legend = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(6.))
        .child(state_badge("vis = visited"))
        .child(state_badge("active = active"))
        .child(state_badge("ok = path"))
        .child(state_badge("set = frontier (dashed)"));

    let canvas = dot_grid_canvas(tokens)
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .id("viz-grid-scroll")
                .overflow_x_scroll()
                .child(plot),
        )
        .child(legend);
    root.child(canvas).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    use dsa_core::trace::{LineMap, StepMeta};

    fn step(
        grid: Vec<Vec<i64>>,
        active: Vec<[usize; 2]>,
        visited: Vec<[usize; 2]>,
        path: Vec<[usize; 2]>,
        frontier: Vec<[usize; 2]>,
    ) -> Grid2DStep {
        Grid2DStep {
            meta: StepMeta {
                step_index: 0,
                narration: String::new(),
                variables: BTreeMap::new(),
                line_map: LineMap::default(),
            },
            grid,
            active,
            visited,
            path,
            frontier,
        }
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn grid_cell_rect_fits_bounds() {
        assert!(grid_cell_rect(0, 3, 300.0, 48.0, MIN_CELL).is_empty());
        assert!(grid_cell_rect(3, 0, 300.0, 48.0, MIN_CELL).is_empty());

        let rects = grid_cell_rect(2, 4, 200.0, 48.0, MIN_CELL);
        assert_eq!(rects.len(), 8);
        let expected = (200.0 - 3.0 * GRID_GAP) / 4.0;
        assert!(close(rects[0].size, expected));
        for (index, rect) in rects.iter().enumerate() {
            assert_eq!(rect.row, index / 4);
            assert_eq!(rect.col, index % 4);
            assert!(rect.x >= 0.0 && rect.y >= 0.0);
            assert!(rect.x + rect.size <= 200.01);
            assert!(rect.y + rect.size <= 200.01);
        }

        let capped = grid_cell_rect(1, 1, 1000.0, 64.0, MIN_CELL);
        assert!(close(capped[0].size, 64.0));

        let clamped = grid_cell_rect(2, 4, 50.0, 48.0, MIN_CELL);
        assert_eq!(clamped.len(), 8);
        assert!(close(clamped[0].size, MIN_CELL));
        assert!(clamped.iter().all(|r| r.x.is_finite() && r.y.is_finite()));

        let zero_width = grid_cell_rect(1, 2, 0.0, 48.0, MIN_CELL);
        assert_eq!(zero_width.len(), 2);
        assert!(close(zero_width[0].size, MIN_CELL));
    }

    #[test]
    fn grid_cell_states_and_tags() {
        let s = step(
            vec![vec![1, 2], vec![3, 4]],
            vec![[0, 1]],
            vec![[0, 0]],
            vec![[0, 0]],
            vec![[1, 0]],
        );
        assert_eq!(cell_state(&s, 0, 1), CellState::Active);
        assert_eq!(cell_tag(CellState::Active), "active");
        // Path outranks visited; active outranks path.
        assert_eq!(cell_state(&s, 0, 0), CellState::Path);
        assert_eq!(cell_tag(CellState::Path), "ok");
        assert_eq!(cell_state(&s, 1, 0), CellState::Frontier);
        assert_eq!(cell_tag(CellState::Frontier), "set");

        let visited = step(
            vec![vec![1, 2], vec![3, 4]],
            Vec::new(),
            vec![[1, 1]],
            Vec::new(),
            Vec::new(),
        );
        assert_eq!(cell_state(&visited, 1, 1), CellState::Visited);
        assert_eq!(cell_tag(CellState::Visited), "vis");
        assert_eq!(cell_state(&visited, 0, 0), CellState::Normal);
        assert_eq!(cell_tag(CellState::Normal), "");
    }
}
