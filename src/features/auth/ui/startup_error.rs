//! Full-screen error shown when sastrakit or the secure store cannot open.

use dioxus::prelude::*;

use crate::ui::primitives::{EmptyState, IconName};
use crate::ui::theme::Tone;

/// Not recoverable from inside the app, so the only action is a restart.
#[component]
pub fn StartupError(message: String) -> Element {
    rsx! {
        EmptyState {
            icon: IconName::Alert,
            title: "Couldn't start opennet",
            message: "{message} Close and reopen the app; if it keeps happening, check that this device has free storage and a screen lock set.",
            tone: Tone::Danger,
        }
    }
}
