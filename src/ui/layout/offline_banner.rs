//! Connectivity signal + the banner shown while offline.

use dioxus::prelude::*;

/// Shared connectivity state provided by `AppRoot`.
#[derive(Clone, Copy, PartialEq)]
pub struct Connectivity {
    /// `true` when the last network probe/request succeeded.
    pub online: Signal<bool>,
}

/// Reads connectivity. Features use it to show cached data + "offline" hints
/// instead of error states.
pub fn use_online() -> ReadSignal<bool> {
    todo!()
}

/// Marks the app offline/online. Called by services when a request fails with
/// a network error or succeeds (no separate polling loop).
pub fn report_network(online: bool) {
    todo!()
}

/// Warning-tone `Banner` "You're offline — showing saved data", rendered in
/// normal flow under the status bar (pushes content down; never overlaps it).
#[component]
pub fn OfflineBanner() -> Element {
    todo!()
}
