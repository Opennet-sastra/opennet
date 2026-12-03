//! Inline notices above the summary.

use dioxus::prelude::*;

use crate::ui::primitives::{Banner, IconName};
use crate::ui::theme::Tone;

// TODO(attendance): session-expired sign-in banner and "numbers include ODs".
/// Warning shown above cached data when the last refresh failed.
#[component]
pub fn AttendanceBanners(stale_since: Option<String>, on_retry: EventHandler<()>) -> Element {
    let Some(when) = stale_since else {
        return rsx! {};
    };
    rsx! {
        Banner {
            tone: Tone::Warning,
            icon: IconName::Alert,
            message: format!("Couldn't refresh. Showing data from {when}."),
            action_label: "Retry",
            on_action: move |()| on_retry.call(()),
        }
    }
}
