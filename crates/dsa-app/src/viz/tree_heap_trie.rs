//! Tree/heap/trie visualizer placeholder, replaced in Task 22.

use dsa_core::trace::TreeHeapTrieStep;
use gpui_kit::AnyElement;

use crate::theme::ThemeTokens;
use crate::viz::pending_placeholder;

pub fn render(_step: &TreeHeapTrieStep, tokens: &ThemeTokens) -> AnyElement {
    pending_placeholder(tokens, "tree / heap / trie")
}
