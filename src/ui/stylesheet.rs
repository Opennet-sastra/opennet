//! Assembles the single global stylesheet injected once by the app root.
//!
//! Each primitive/layout file owns a `pub(crate) const CSS: &str` with its own
//! `ui-*` classes; this module concatenates them so there is exactly one
//! `<style>` element and no per-render string building.

use dioxus::prelude::*;

/// Base reset + safe-area + scrollbar rules shared by every page
/// (touch-action manipulation, no overscroll bounce, inputs >= 16px to stop
/// mobile zoom, `env(safe-area-inset-*)` paddings exposed as CSS vars).
pub(crate) const BASE_CSS: &str = "";

/// Returns the full stylesheet: base + theme/metric variable blocks +
/// every primitive/pattern/layout `CSS` constant, in a stable order.
pub fn full_stylesheet() -> String {
    todo!()
}

/// Injects `full_stylesheet()` once (memoised) as a `style` element in the head.
#[component]
pub fn GlobalStyles() -> Element {
    todo!()
}
