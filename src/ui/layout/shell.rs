//! Router layout wrapping every in-app route.

use dioxus::prelude::*;

/// Persistent chrome around `Outlet::<Route>`:
/// - `OfflineBanner` at the top (only when offline).
/// - the routed screen.
/// - `TabBar` at the bottom, shown only on tab-root routes.
/// - `ToastHost` overlay.
/// Also: redirects to `Route::Login` when the route needs a session and none
/// exists (renders a blank `bg` surface meanwhile, never a flash of content),
/// wires Android back via `back_nav::resolve_back`, and triggers
/// `RefreshRegistry::refresh_all` when the app returns to the foreground.
#[component]
pub fn AppShell() -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
