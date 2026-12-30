//! Transient message pill (visual only). Queueing/auto-dismiss lives in
//! `layout::toast_host`; features call `use_toast().show(..)`.

use super::icon::{Icon, IconName};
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
    let icon = match tone {
        Tone::Success => Some(IconName::Check),
        Tone::Warning | Tone::Danger => Some(IconName::Alert),
        Tone::Info => Some(IconName::Info),
        Tone::Neutral | Tone::Primary => None,
    };
    rsx! {
        div {
            class: "ui-toast ui-press ui-toast--{tone.class()}",
            role: "status",
            onclick: move |_| on_dismiss.call(()),
            if let Some(name) = icon {
                Icon { name, size: 18 }
            }
            span { class: "ui-toast__msg", "{message}" }
        }
    }
}

pub(crate) const CSS: &str = ".ui-toast{pointer-events:auto;display:inline-flex;align-items:center;gap:var(--space-sm);max-width:min(90%,420px);padding:var(--space-sm) var(--space-lg);min-height:40px;border-radius:var(--radius-full);background:var(--c-text);color:var(--c-bg);font:var(--type-caption);font-weight:500;box-shadow:0 6px 24px rgba(0,0,0,0.28);animation:ui-toast-in 220ms cubic-bezier(.2,.9,.3,1.2)}.ui-toast__msg{min-width:0}.ui-toast--success .ui-icon{color:var(--c-success)}.ui-toast--warning .ui-icon{color:var(--c-warning)}.ui-toast--danger .ui-icon{color:var(--c-danger)}.ui-toast--info .ui-icon{color:var(--c-info)}@keyframes ui-toast-in{from{opacity:0;transform:translateY(12px) scale(0.96)}to{opacity:1;transform:none}}";
