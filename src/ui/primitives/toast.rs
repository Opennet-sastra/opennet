//! Transient message pill (visual only). Queueing/auto-dismiss lives in
//! `layout::toast_host`; features call `use_toast().show(..)`.

use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// One toast bubble.
/// - `message`.
/// - `tone`: Neutral/Success/Danger etc. (sets icon + accent).
/// - `on_dismiss`: tap-to-dismiss.
#[component]
pub fn Toast(
    message: String,
    #[props(default)] tone: Tone,
    on_dismiss: EventHandler<()>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
