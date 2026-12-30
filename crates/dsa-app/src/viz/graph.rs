//! Graph visualizer placeholder, replaced in Task 22.

use dsa_core::trace::GraphStep;
use gpui_kit::AnyElement;

use crate::theme::ThemeTokens;
use crate::viz::pending_placeholder;

pub fn render(_step: &GraphStep, tokens: &ThemeTokens) -> AnyElement {
    pending_placeholder(tokens, "graph")
}
