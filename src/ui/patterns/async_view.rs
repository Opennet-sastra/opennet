//! One switch for the loading / empty / error / content states every screen
//! and card repeats.

use crate::ui::primitives::{Banner, EmptyState, IconName};
use crate::ui::theme::Tone;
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
    match phase {
        LoadPhase::Loading => loading,
        LoadPhase::Empty => empty,
        LoadPhase::Failed { message } => rsx! {
            EmptyState {
                icon: IconName::Alert,
                title: "Something went wrong",
                message,
                tone: Tone::Danger,
                action_label: on_retry.map(|_| "Retry".to_string()),
                on_action: on_retry,
            }
        },
        LoadPhase::Ready { stale } => rsx! {
            if let Some(when) = stale {
                Banner {
                    tone: Tone::Warning,
                    message: format!("Couldn't refresh \u{b7} showing {when}"),
                    action_label: on_retry.map(|_| "Retry".to_string()),
                    on_action: on_retry,
                }
            }
            {children}
        },
    }
}
