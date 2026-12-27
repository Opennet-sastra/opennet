//! On/off toggle (settings rows). Usually placed as `ListRow { trailing }`.

use dioxus::prelude::*;

/// Accessible switch (`role="switch"`, `aria-checked`).
/// - `checked`: current value (controlled).
/// - `label`: accessible name (required; the visual label usually lives in the row).
/// - `disabled`.
/// - `onchange(new_value)`.
#[component]
pub fn Switch(
    checked: bool,
    label: String,
    #[props(default)] disabled: bool,
    onchange: EventHandler<bool>,
) -> Element {
    rsx! {
        button {
            class: if checked { "ui-switch ui-switch--on" } else { "ui-switch" },
            role: "switch",
            "aria-checked": if checked { "true" } else { "false" },
            "aria-label": "{label}",
            disabled,
            onclick: move |e| {
                e.stop_propagation();
                onchange.call(!checked);
            },
            span { class: "ui-switch__knob" }
        }
    }
}

pub(crate) const CSS: &str = ".ui-switch{position:relative;flex:none;width:52px;height:32px;border-radius:var(--radius-full);background:var(--c-border);box-shadow:inset 0 0 0 1px var(--c-outline);transition:background-color 160ms ease}.ui-switch::after{content:\"\";position:absolute;inset:-6px -2px}.ui-switch--on{background:var(--c-primary);box-shadow:inset 0 0 0 1px var(--c-accent)}.ui-switch:disabled{opacity:.5;cursor:default}.ui-switch__knob{position:absolute;top:3px;left:3px;width:26px;height:26px;border-radius:50%;background:var(--c-bg);transition:transform 160ms ease}.ui-switch--on .ui-switch__knob{transform:translateX(20px);background:var(--c-on-primary)}";
