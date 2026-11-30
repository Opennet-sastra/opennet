//! One switch for the loading / empty / error / content states every screen
//! and card repeats.

use dioxus::prelude::*;

/// Phase of one data source, mapped from a feature's own state enum.
#[derive(Clone, Debug, PartialEq)]
pub enum LoadPhase {
    /// First load, nothing cached → `loading` element (Skeleton).
    Loading,
    /// Loaded but nothing to show → `empty` element.
    Empty,
    /// Failed with nothing cached → Danger EmptyState + Retry.
    Failed { message: String },
    /// Content available. `stale` = last refresh failed or offline: content
    /// plus a Warning Banner above it ("Couldn't refresh · showing <when>").
    Ready { stale: Option<String> },
}

/// - `phase`.
/// - `loading`: skeleton matching the final layout (required — no generic spinner).
/// - `empty`: EmptyState for this feature.
/// - `on_retry`: Retry action for `Failed` and the stale banner.
/// - `children`: content, rendered only for `Ready`.
#[component]
pub fn AsyncView(
    phase: LoadPhase,
    loading: Element,
    empty: Element,
    on_retry: Option<EventHandler<()>>,
    children: Element,
) -> Element {
    todo!()
}
