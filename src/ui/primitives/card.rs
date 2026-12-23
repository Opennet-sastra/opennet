//! Surface container for grouped content.

use dioxus::prelude::*;

/// Card look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardVariant {
    /// `surface` fill, no border.
    #[default]
    Plain,
    /// `surface-alt` fill (Mess menu, Bunk planner).
    Tinted,
    /// Transparent with a `border` outline.
    Outlined,
    /// `surface` + low elevation shadow.
    Elevated,
    /// The one leading card of a screen: accent tint and more room. Never two.
    Main,
}

/// Rounded surface with standard padding.
/// - `variant`: look.
/// - `padded`: apply `Space::Lg` padding (default true; false for edge-to-edge
///   lists of `ListRow`).
/// - `onclick`: makes the whole card pressable (adds pressed state + role=button).
/// - `children`: content.
#[component]
pub fn Card(
    #[props(default)] variant: CardVariant,
    #[props(default = true)] padded: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let variant_class = match variant {
        CardVariant::Plain => "ui-card--plain",
        CardVariant::Tinted => "ui-card--tinted",
        CardVariant::Outlined => "ui-card--outlined",
        CardVariant::Elevated => "ui-card--elevated",
        CardVariant::Main => "ui-card--main",
    };
    let padded_class = if padded { " ui-card--padded" } else { "" };
    let pressable = onclick.is_some();
    let press_class = if pressable {
        " ui-press ui-card--pressable"
    } else {
        ""
    };
    rsx! {
        div {
            class: "ui-card {variant_class}{padded_class}{press_class}",
            role: if pressable { "button" },
            onclick: move |e| {
                if let Some(h) = &onclick {
                    h.call(e);
                }
            },
            {children}
        }
    }
}

pub(crate) const CSS: &str = ".ui-card{border-radius:var(--radius-md);overflow:hidden;min-width:0}.ui-card--plain{background:var(--c-surface)}.ui-card--tinted{background:var(--c-surface-alt)}.ui-card--outlined{border:1px solid var(--c-border)}.ui-card--elevated{background:var(--c-surface);box-shadow:var(--shadow-high)}.ui-card--main{background:var(--c-primary-tint);border-radius:var(--radius-lg)}.ui-card--padded{padding:var(--space-lg)}.ui-card--main.ui-card--padded{padding:var(--space-xl)}.ui-card--pressable{cursor:pointer}.ui-card--pressable:active{filter:brightness(0.97)}";
