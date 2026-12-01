//! Connectivity signal + the banner shown while offline.

use dioxus::prelude::*;

use crate::ui::primitives::{Banner, IconName};
use crate::ui::theme::Tone;

/// Shared connectivity state provided by `AppRoot`.
#[derive(Clone, Copy, PartialEq)]
pub struct Connectivity {
    /// `true` when the last network probe/request succeeded.
    pub online: Signal<bool>,
}

/// Reads connectivity. Features use it to show cached data + "offline" hints
/// instead of error states.
pub fn use_online() -> ReadSignal<bool> {
    use_context::<Connectivity>().online.into()
}

/// Marks the app offline/online. Called by services when a request fails with
/// a network error or succeeds (no separate polling loop). Must run inside
/// the component tree (event handlers and spawned tasks are).
pub fn report_network(online: bool) {
    if let Some(mut c) = try_consume_context::<Connectivity>() {
        if *c.online.peek() != online {
            c.online.set(online);
        }
    }
}

/// Warning-tone `Banner` "You're offline — showing saved data", rendered in
/// normal flow under the status bar (pushes content down; never overlaps it).
#[component]
pub fn OfflineBanner() -> Element {
    let online = use_online();
    if online() {
        return rsx! {};
    }
    rsx! {
        div { class: "ui-offline",
            Banner {
                tone: Tone::Warning,
                icon: IconName::Offline,
                message: "You're offline — showing saved data",
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-offline{flex:none;padding:calc(var(--safe-top) + var(--space-xs)) var(--space-lg) var(--space-xs);background:var(--c-bg)}\
.ui-offline .ui-banner{border-radius:var(--radius-sm)}";
