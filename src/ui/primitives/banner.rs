//! Inline, persistent notice strip (offline, stale data, session expired,
//! announcements). Not dismissed automatically, unlike Toast.

use super::icon::IconName;
use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// Tinted strip with icon, message and optional action/close.
/// - `tone`: colour role (Warning for offline/stale, Danger for errors).
/// - `icon`: defaults per tone when `None`.
/// - `message`.
/// - `action_label` + `on_action`: e.g. "Re-login".
/// - `on_close`: shows a close button when set.
#[component]
pub fn Banner(
    #[props(default)] tone: Tone,
    icon: Option<IconName>,
    message: String,
    action_label: Option<String>,
    on_action: Option<EventHandler<()>>,
    on_close: Option<EventHandler<()>>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
