//! Yes/no confirmation dialog (e.g. "Credentials changed → Log out").
//! A preset over `Sheet { placement: Center, dismissible }`.

use dioxus::prelude::*;

use super::button::{Button, ButtonVariant};
use super::sheet::{Sheet, SheetPlacement};

/// Centred dialog: title, message, Cancel + Confirm buttons (confirm on the
/// right).
/// - `open`, `title`, `message`.
/// - `confirm_label` (e.g. "Log out"), `cancel_label` (default "Cancel").
/// - `destructive`: confirm uses `ButtonVariant::Danger`.
/// - `busy`: confirm shows loading, both buttons and dismissal disabled.
/// - `dismissible`: scrim/back cancels (default true; false for mandatory
///   prompts, then `cancel_label` may be omitted by passing `hide_cancel`).
/// - `on_confirm`, `on_cancel`.
#[component]
pub fn ConfirmDialog(
    open: bool,
    title: String,
    message: String,
    confirm_label: String,
    #[props(default = "Cancel".to_string())] cancel_label: String,
    #[props(default)] destructive: bool,
    #[props(default)] busy: bool,
    #[props(default = true)] dismissible: bool,
    #[props(default)] hide_cancel: bool,
    on_confirm: EventHandler<()>,
    on_cancel: EventHandler<()>,
) -> Element {
    let confirm_variant = if destructive {
        ButtonVariant::Danger
    } else {
        ButtonVariant::Primary
    };
    rsx! {
        Sheet {
            open,
            placement: SheetPlacement::Center,
            dismissible: dismissible && !busy,
            on_close: move |()| on_cancel.call(()),
            footer: rsx! {
                if !hide_cancel {
                    Button {
                        label: cancel_label,
                        variant: ButtonVariant::Ghost,
                        disabled: busy,
                        onclick: move |_| on_cancel.call(()),
                    }
                }
                Button {
                    label: confirm_label,
                    variant: confirm_variant,
                    loading: busy,
                    onclick: move |_| on_confirm.call(()),
                }
            },
            div { class: "ui-dialog__title", "{title}" }
            div { class: "ui-dialog__message", "{message}" }
        }
    }
}

pub(crate) const CSS: &str = ".ui-dialog__title{font-size:var(--fs-lg);font-weight:600;margin-bottom:var(--space-sm)}.ui-dialog__message{color:var(--c-text-secondary)}";
