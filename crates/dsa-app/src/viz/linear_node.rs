//! Linear-node visualizer placeholder, replaced in Task 21.

use dsa_core::trace::LinearNodeStep;
use gpui_kit::AnyElement;

use crate::theme::ThemeTokens;
use crate::viz::pending_placeholder;

pub fn render(_step: &LinearNodeStep, tokens: &ThemeTokens) -> AnyElement {
    pending_placeholder(tokens, "linear node")
}
