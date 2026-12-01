//! Fallback rendered by the root ErrorBoundary.

use dioxus::prelude::*;

/// Danger-tone `EmptyState` "Something went wrong" with a Retry button that
/// clears the boundary error, plus a collapsed technical detail line.
/// Uses theme tokens (never hard-coded colours) so it matches light/dark.
#[component]
pub fn CrashScreen(error: String, on_retry: EventHandler<()>) -> Element {
    todo!()
}
