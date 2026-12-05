//! `EmptyState` when sastrakit has no marks yet (start of semester) or sync failed with
//! no cache; copy distinguishes the two using sastrakit's per-source status.

use dioxus::prelude::*;

use crate::ui::{EmptyState, IconName, Tone};

#[component]
pub fn MarksEmpty(failed: bool, on_retry: EventHandler<()>) -> Element {
    if failed {
        rsx! {
            EmptyState {
                icon: IconName::Alert,
                title: "Couldn't load marks",
                pull_hint: true,
                message: "Check your connection and try again.",
                tone: Tone::Danger,
                action_label: "Retry",
                on_action: on_retry,
            }
        }
    } else {
        rsx! {
            EmptyState {
                icon: IconName::FileText,
                title: "No marks yet",
                pull_hint: true,
                message: "Internal marks appear here as soon as they are published.",
            }
        }
    }
}
