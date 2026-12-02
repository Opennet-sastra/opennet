//! Labelled text input with helper/error text.

use dioxus::prelude::*;

/// Input type; controls keyboard and masking.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldKind {
    #[default]
    Text,
    Password,
    /// Numeric keypad (register number, captcha digits).
    Number,
    Date,
}

impl FieldKind {
    /// HTML `type` attribute. `Number` stays `text` (with a numeric keypad) so
    /// leading zeros survive and the browser adds no spinner.
    const fn html_type(self) -> &'static str {
        match self {
            Self::Text | Self::Number => "text",
            Self::Password => "password",
            Self::Date => "date",
        }
    }

    const fn input_mode(self) -> &'static str {
        match self {
            Self::Number => "numeric",
            _ => "text",
        }
    }
}

/// Controlled input.
/// - `label`, `placeholder`.
/// - `value`: current text (controlled).
/// - `kind`.
/// - `error`: shown in danger tone below; also sets `aria-invalid`.
/// - `helper`: muted hint below (hidden when `error` is set).
/// - `disabled`.
/// - `trailing`: element inside the field's right edge (e.g. a show/hide button).
/// - `oninput(new_value)`, `onsubmit` (Enter key).
/// Font size is >= 16px to stop mobile webviews zooming on focus.
#[component]
pub fn TextField(
    label: Option<String>,
    placeholder: Option<String>,
    value: String,
    #[props(default)] kind: FieldKind,
    error: Option<String>,
    helper: Option<String>,
    #[props(default)] disabled: bool,
    trailing: Option<Element>,
    oninput: EventHandler<String>,
    onsubmit: Option<EventHandler<()>>,
) -> Element {
    let invalid = error.is_some();
    let mut class = String::from("ui-field__box");
    if invalid {
        class.push_str(" ui-field__box--invalid");
    }
    if disabled {
        class.push_str(" ui-field__box--disabled");
    }
    rsx! {
        label { class: "ui-field",
            if let Some(l) = &label {
                span { class: "ui-field__label", "{l}" }
            }
            span { class,
                input {
                    class: "ui-field__input",
                    r#type: kind.html_type(),
                    inputmode: kind.input_mode(),
                    placeholder: placeholder.unwrap_or_default(),
                    value,
                    disabled,
                    autocapitalize: "off",
                    spellcheck: false,
                    "aria-invalid": if invalid { "true" },
                    oninput: move |e| oninput.call(e.value()),
                    onkeydown: move |e| {
                        if e.key() == Key::Enter {
                            if let Some(h) = &onsubmit {
                                h.call(());
                            }
                        }
                    },
                }
                if let Some(t) = trailing {
                    span { class: "ui-field__trailing", {t} }
                }
            }
            if let Some(e) = &error {
                span { class: "ui-field__error", role: "alert", "{e}" }
            } else if let Some(h) = &helper {
                span { class: "ui-field__helper", "{h}" }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-field{display:flex;flex-direction:column;gap:var(--space-xs);min-width:0}.ui-field__label{font-size:var(--fs-sm);font-weight:600;color:var(--c-text-secondary)}.ui-field__box{display:flex;align-items:center;gap:var(--space-xs);min-height:48px;padding:0 var(--space-md);border-radius:var(--radius-sm);background:var(--c-surface);border:1px solid var(--c-border)}.ui-field__box:focus-within{border-color:var(--c-primary)}.ui-field__box--invalid{border-color:var(--c-danger)}.ui-field__box--disabled{opacity:0.6}.ui-field__input{flex:1;min-width:0;height:46px;border:0;background:transparent;color:var(--c-text)}.ui-field__input::placeholder{color:var(--c-text-muted)}.ui-field__input:focus-visible{outline:none}.ui-field__trailing{display:flex;align-items:center}.ui-field__helper{font-size:var(--fs-sm);color:var(--c-text-muted)}.ui-field__error{font-size:var(--fs-sm);color:var(--c-danger)}";
