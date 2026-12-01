//! One labelled text input of the login form.

use dioxus::prelude::*;

const INPUT_STYLE: &str = "width: 100%; box-sizing: border-box; padding: 10px; \
                           border: 1px solid #cbd5e1; border-radius: 6px; font-size: 0.9rem;";
const LABEL_STYLE: &str =
    "display: block; font-size: 0.82rem; font-weight: 600; margin-bottom: 5px;";

/// Label + input bound to `value`. `kind` is the HTML input type.
#[component]
pub fn Field(
    label: &'static str,
    kind: &'static str,
    placeholder: &'static str,
    value: Signal<String>,
    disabled: bool,
) -> Element {
    rsx! {
        div { style: "margin-bottom: 13px;",
            label { style: LABEL_STYLE, "{label}" }
            FieldInput { kind, placeholder, value, disabled }
        }
    }
}

/// Bare input bound to `value` (also used under the captcha image).
#[component]
pub fn FieldInput(
    kind: &'static str,
    placeholder: &'static str,
    mut value: Signal<String>,
    disabled: bool,
) -> Element {
    rsx! {
        input {
            style: INPUT_STYLE,
            r#type: kind,
            placeholder,
            value: "{value}",
            disabled,
            oninput: move |e| value.set(e.value()),
        }
    }
}
