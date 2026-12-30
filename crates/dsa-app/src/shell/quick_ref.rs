//! Quick-Reference slide-over drawer: constraint/complexity table and stdlib idioms.

use dsa_runner::Language;
use gpui_kit::base::StyledExt as _;
use gpui_kit::prelude::*;
use gpui_kit::text;
use gpui_kit::{AnyElement, ClickEvent, Context, FontWeight, Role, div, px, rgb, svg};

use crate::shell::{RustyLeetApp, text_label};
use crate::theme::{FONT_DISPLAY, FONT_MONO, ThemeTokens, focus_ring, font_features};

pub struct ConstraintRow {
    pub input_size: &'static str,
    pub max_time: &'static str,
    pub approach: &'static str,
}

pub const TABLE_HEADERS: [&str; 3] = ["INPUT SIZE (N)", "MAX TIME", "TYPICAL APPROACH"];

pub const COMPLEXITY_ROWS: [ConstraintRow; 7] = [
    ConstraintRow {
        input_size: "n ≤ 10",
        max_time: "O(n!)",
        approach: "Permutations, backtracking",
    },
    ConstraintRow {
        input_size: "n ≤ 20",
        max_time: "O(2ⁿ)",
        approach: "Subsets, bitmask DP",
    },
    ConstraintRow {
        input_size: "n ≤ 500",
        max_time: "O(n³)",
        approach: "Floyd-Warshall, interval DP",
    },
    ConstraintRow {
        input_size: "n ≤ 5×10³",
        max_time: "O(n²)",
        approach: "2D DP, nested pair checks",
    },
    ConstraintRow {
        input_size: "n ≤ 2×10⁵",
        max_time: "O(n log n)",
        approach: "Sorting, heaps, segment tree",
    },
    ConstraintRow {
        input_size: "n ≤ 10⁷",
        max_time: "O(n)",
        approach: "Two pointers, sliding window, hash",
    },
    ConstraintRow {
        input_size: "n ≤ 10¹⁸",
        max_time: "O(log n)",
        approach: "Binary search, fast power",
    },
];

pub const IDIOM_LANGS: [Language; 4] = [
    Language::Cpp20,
    Language::C17,
    Language::Python3,
    Language::Java,
];

const CPP_IDIOMS: &str = "#include <algorithm>\n#include <vector>\n\nstd::vector<int> a = {5, 2, 9, 1};\nstd::sort(a.begin(), a.end());\nauto it = std::lower_bound(a.begin(), a.end(), 5);\nbool found = it != a.end() && *it == 5;";

const C_IDIOMS: &str = "#include <stdlib.h>\n\nint cmp_int(const void *a, const void *b) {\n    int x = *(const int *)a, y = *(const int *)b;\n    return (x > y) - (x < y);\n}\n\nqsort(arr, n, sizeof arr[0], cmp_int);\nint key = 5;\nint *hit = bsearch(&key, arr, n, sizeof arr[0], cmp_int);";

const PYTHON_IDIOMS: &str = "import bisect\nimport heapq\nfrom collections import Counter, deque\n\nwindow = deque([1, 2, 3], maxlen=2)\nfreq = Counter(\"hello\")\nheap = [4, 1, 3]\nheapq.heapify(heap)\npos = bisect.bisect_left([1, 2, 2, 5], 2)";

const JAVA_IDIOMS: &str = "import java.util.Arrays;\nimport java.util.HashMap;\nimport java.util.PriorityQueue;\n\nint[] a = {5, 2, 9, 1};\nArrays.sort(a);\nint pos = Arrays.binarySearch(a, 5);\nPriorityQueue<Integer> pq = new PriorityQueue<>();\npq.offer(7);\nHashMap<String, Integer> freq = new HashMap<>();\nfreq.merge(\"key\", 1, Integer::sum);";

pub fn idioms(lang: Language) -> &'static str {
    match lang {
        Language::Cpp20 => CPP_IDIOMS,
        Language::C17 => C_IDIOMS,
        Language::Python3 => PYTHON_IDIOMS,
        Language::Java => JAVA_IDIOMS,
    }
}

pub fn toggle_open(open: &mut bool) {
    *open = !*open;
}

/// Clears the drawer flag and reports whether it was open.
pub fn close_on_escape(open: &mut bool) -> bool {
    let was_open = *open;
    *open = false;
    was_open
}

impl RustyLeetApp {
    pub(super) fn render_quick_ref(
        &mut self,
        tokens: &ThemeTokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let drawer_width = 500.0_f32.min(self.window_width * 0.92);
        let selected = self.quick_ref_lang;
        let ring_color = rgb(tokens.accent_text);

        let close_button = div()
            .id("quick-ref-close")
            .role(Role::Button)
            .aria_label("Close Quick-Reference Drawer")
            .size(px(34.))
            .h_flex()
            .justify_center()
            .rounded(px(6.))
            .tab_index(0)
            .cursor_pointer()
            .hover(move |style| style.bg(rgb(tokens.surface_2)))
            .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                if close_on_escape(&mut this.quick_ref_open) {
                    cx.notify();
                }
            }))
            .child(
                svg()
                    .path("icons/svg/chevron-right.svg")
                    .size(px(16.))
                    .text_color(rgb(tokens.ink_secondary)),
            );

        let header = div()
            .h_flex()
            .flex_shrink_0()
            .h(px(54.))
            .pl(px(20.))
            .pr(px(16.))
            .gap(px(8.))
            .justify_between()
            .border_b_1()
            .border_color(rgb(tokens.line))
            .child(
                div()
                    .h_flex()
                    .gap(px(8.))
                    .font_family(FONT_DISPLAY)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(17.))
                    .text_color(rgb(tokens.ink))
                    .child(
                        svg()
                            .path("icons/svg/search.svg")
                            .size(px(15.))
                            .text_color(rgb(tokens.ink_secondary)),
                    )
                    .child(text!("Quick Reference")),
            )
            .child(close_button);

        let header_cell = |id: &'static str, label: &'static str, width: Option<f32>| {
            let mut cell = div()
                .font_family(FONT_MONO)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(12.))
                .text_color(rgb(tokens.ink_muted))
                .child(text_label(id, label));
            if let Some(width) = width {
                cell = cell.w(px(width)).flex_shrink_0();
            } else {
                cell = cell.flex_1();
            }
            cell
        };
        let table_header = div()
            .h_flex()
            .gap(px(8.))
            .px(px(12.))
            .py(px(8.))
            .bg(rgb(tokens.surface_2))
            .border_b_1()
            .border_color(rgb(tokens.line))
            .child(header_cell(
                "quick-ref-th-size",
                TABLE_HEADERS[0],
                Some(122.),
            ))
            .child(header_cell(
                "quick-ref-th-time",
                TABLE_HEADERS[1],
                Some(102.),
            ))
            .child(header_cell("quick-ref-th-approach", TABLE_HEADERS[2], None));

        let mut table = div()
            .flex()
            .flex_col()
            .rounded(px(12.))
            .border_1()
            .border_color(rgb(tokens.line))
            .bg(rgb(tokens.surface))
            .overflow_hidden()
            .child(table_header);
        for (index, row) in COMPLEXITY_ROWS.iter().enumerate() {
            let mut row_el = div()
                .h_flex()
                .gap(px(8.))
                .px(px(12.))
                .py(px(8.))
                .border_b_1()
                .border_color(rgb(tokens.line))
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(12.))
                        .text_color(rgb(tokens.ink))
                        .w(px(122.))
                        .flex_shrink_0()
                        .child(text_label(
                            format!("quick-ref-size-{index}"),
                            row.input_size,
                        )),
                )
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(12.))
                        .text_color(rgb(tokens.ink))
                        .w(px(102.))
                        .flex_shrink_0()
                        .child(text_label(format!("quick-ref-time-{index}"), row.max_time)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(13.))
                        .text_color(rgb(tokens.ink_secondary))
                        .child(text_label(
                            format!("quick-ref-approach-{index}"),
                            row.approach,
                        )),
                );
            if index + 1 == COMPLEXITY_ROWS.len() {
                row_el = row_el.border_b_0();
            }
            table = table.child(row_el);
        }

        let mut tabs = div()
            .id("quick-ref-lang-tabs")
            .role(Role::TabList)
            .aria_label("Cheat sheet language")
            .h_flex()
            .gap(px(6.))
            .mb(px(10.));
        for lang in IDIOM_LANGS {
            let active = lang == selected;
            let bg = if active {
                rgb(tokens.accent)
            } else {
                rgb(tokens.surface)
            };
            let fg = if active {
                rgb(0xFFFFFF)
            } else {
                rgb(tokens.ink_secondary)
            };
            let border = if active {
                rgb(tokens.accent)
            } else {
                rgb(tokens.control_border)
            };
            let hover_bg = if active {
                rgb(tokens.accent)
            } else {
                rgb(tokens.surface_2)
            };
            tabs = tabs.child(
                div()
                    .id(format!("quick-ref-lang-{}", lang.source_filename()))
                    .role(Role::Tab)
                    .aria_label(lang.label())
                    .aria_selected(active)
                    .min_h(px(30.))
                    .h_flex()
                    .justify_center()
                    .px(px(11.))
                    .rounded_full()
                    .bg(bg)
                    .border_1()
                    .border_color(border)
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .tab_index(0)
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover_bg))
                    .focus_visible(move |style| style.shadow(focus_ring(ring_color)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                        this.quick_ref_lang = lang;
                        cx.notify();
                    }))
                    .child(text_label(
                        format!("quick-ref-lang-label-{}", lang.source_filename()),
                        lang.label(),
                    )),
            );
        }

        let code_block = div()
            .id("quick-ref-code-scroll")
            .role(Role::TabPanel)
            .aria_label(format!("{} standard-library idioms", selected.label()))
            .w_full()
            .overflow_x_scroll()
            .rounded(px(12.))
            .border_1()
            .border_color(rgb(tokens.line))
            .bg(rgb(tokens.surface_code))
            .p(px(12.))
            .child(
                div()
                    .font_family(FONT_MONO)
                    .font_features(font_features())
                    .text_size(px(12.))
                    .text_color(rgb(tokens.ink))
                    .child(text_label("quick-ref-code", idioms(selected))),
            );

        let subhead = |id: &'static str, label: &'static str| {
            div()
                .mb(px(8.))
                .font_family(FONT_MONO)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(12.))
                .text_color(rgb(tokens.accent_text))
                .child(text_label(id, label))
        };

        let body = div()
            .id("quick-ref-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .gap(px(22.))
            .px(px(20.))
            .pt(px(18.))
            .pb(px(32.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(subhead(
                        "quick-ref-constraint-head",
                        "Constraint → Target Complexity",
                    ))
                    .child(table),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(subhead(
                        "quick-ref-idioms-head",
                        "Portable Standard-Library Idioms",
                    ))
                    .child(tabs)
                    .child(code_block),
            );

        div()
            .id("quick-ref-drawer")
            .role(Role::Dialog)
            .aria_label("Quick-Reference Drawer")
            .absolute()
            .top(px(0.))
            .right(px(0.))
            .bottom(px(0.))
            .w(px(drawer_width))
            .h_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(rgb(tokens.surface))
            .border_l_1()
            .border_color(rgb(tokens.control_border))
            .child(header)
            .child(body)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dsa_runner::Language;

    #[test]
    fn quick_ref_data_complete() {
        assert_eq!(COMPLEXITY_ROWS.len(), 7);
        let rows: Vec<(&str, &str, &str)> = COMPLEXITY_ROWS
            .iter()
            .map(|r| (r.input_size, r.max_time, r.approach))
            .collect();
        assert_eq!(
            rows,
            vec![
                ("n ≤ 10", "O(n!)", "Permutations, backtracking"),
                ("n ≤ 20", "O(2ⁿ)", "Subsets, bitmask DP"),
                ("n ≤ 500", "O(n³)", "Floyd-Warshall, interval DP"),
                ("n ≤ 5×10³", "O(n²)", "2D DP, nested pair checks"),
                ("n ≤ 2×10⁵", "O(n log n)", "Sorting, heaps, segment tree"),
                ("n ≤ 10⁷", "O(n)", "Two pointers, sliding window, hash"),
                ("n ≤ 10¹⁸", "O(log n)", "Binary search, fast power"),
            ]
        );
        assert_eq!(
            TABLE_HEADERS,
            ["INPUT SIZE (N)", "MAX TIME", "TYPICAL APPROACH"]
        );
        assert_eq!(
            IDIOM_LANGS.map(Language::label),
            ["C++20", "C17", "Python 3.12", "Java"]
        );
        for lang in IDIOM_LANGS {
            let snippet = idioms(lang);
            assert!(!snippet.trim().is_empty(), "{lang:?} snippet empty");
            assert!(
                snippet.contains('\n'),
                "{lang:?} snippet should be multi-line"
            );
        }
        let cpp = idioms(Language::Cpp20);
        for token in ["std::vector", "std::sort", "std::lower_bound"] {
            assert!(cpp.contains(token), "C++20 snippet missing {token}");
        }
        assert!(!cpp.contains("bits/stdc++.h"));
        assert!(!cpp.contains("using namespace std"));
        let c = idioms(Language::C17);
        for token in ["qsort", "bsearch", "#include <stdlib.h>"] {
            assert!(c.contains(token), "C17 snippet missing {token}");
        }
        let py = idioms(Language::Python3);
        for token in ["bisect", "heapq", "Counter", "deque"] {
            assert!(py.contains(token), "Python snippet missing {token}");
        }
        let java = idioms(Language::Java);
        for token in ["Arrays.sort", "PriorityQueue", "HashMap"] {
            assert!(java.contains(token), "Java snippet missing {token}");
        }
    }

    #[test]
    fn quick_ref_escape_closes() {
        let mut open = false;
        toggle_open(&mut open);
        assert!(open);
        assert!(close_on_escape(&mut open));
        assert!(!open);
        assert!(!close_on_escape(&mut open));
        assert!(!open);
    }
}
