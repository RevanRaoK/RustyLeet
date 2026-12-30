//! Recursion-tree visualizer placeholder, replaced in Task 22.

use dsa_core::trace::RecursionTreeStep;
use gpui_kit::AnyElement;

use crate::theme::ThemeTokens;
use crate::viz::pending_placeholder;

pub fn render(_step: &RecursionTreeStep, tokens: &ThemeTokens) -> AnyElement {
    pending_placeholder(tokens, "recursion tree")
}
