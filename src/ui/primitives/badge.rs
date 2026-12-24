//! Small status label. Quiet by default, so a full pill mostly means "tap me"
//! (`Chip`, `Button`); see `BadgeFill` for the exceptions. Plain facts use `Text` instead.

use super::icon::IconName;
use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// Look of a badge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeFill {
    /// A dot (or the icon) and text in the tone colour, no box.
    #[default]
    Quiet,
    /// Pill with a 1px outline: the hours of a day, and fee states.
    Outline,
    /// Pill with a `surface-alt` fill: hours without a mark, calculator credits.
    Soft,
    /// Tinted fill and a dotted outline in the tone colour: "nothing here"
    /// marks (the academic calendar's "No classes" look).
    Dotted,
    /// No fill, a thin solid neutral circle: "expected, nothing yet".
    Plain,
}

/// Status label.
/// - `label`: text.
/// - `tone`: colour role.
/// - `icon`: shown instead of the dot.
/// - `solid`: filled with the tone colour. For the one urgent state of a row.
/// - `fill`: quiet label, or a pill (attendance hours, fees, SGPA calculator).
#[component]
pub fn Badge(
    label: String,
    #[props(default)] tone: Tone,
    icon: Option<IconName>,
    #[props(default)] solid: bool,
    #[props(default)] fill: BadgeFill,
) -> Element {
    let mut class = format!("ui-badge ui-badge--{}", tone.class());
    match fill {
        BadgeFill::Quiet => class.push_str(" ui-badge--quiet"),
        BadgeFill::Outline => {}
        BadgeFill::Soft if solid => {}
        BadgeFill::Soft => class.push_str(" ui-badge--soft"),
        BadgeFill::Dotted if solid => {}
        BadgeFill::Dotted => class.push_str(" ui-badge--dotted"),
        BadgeFill::Plain if solid => {}
        BadgeFill::Plain => class.push_str(" ui-badge--plain"),
    }
    if solid {
        class.push_str(" ui-badge--solid");
    }
    let dot = fill == BadgeFill::Quiet && !solid && icon.is_none();
    rsx! {
        span { class, style: "--t:{tone.var()};--tx:{tone.text_var()}",
            if dot {
                span { class: "ui-badge__dot", "aria-hidden": "true" }
            }
            if let Some(name) = icon {
                super::icon::Icon { name, size: 14 }
            }
            "{label}"
        }
    }
}

pub(crate) const CSS: &str = ".ui-badge{display:inline-flex;align-items:center;gap:var(--space-xs);min-height:28px;max-width:100%;padding:0 var(--space-md);border-radius:14px;border:1px solid var(--t);color:var(--tx,var(--t));font-size:var(--fs-sm);font-weight:600;line-height:1.15;flex-shrink:0;overflow-wrap:break-word}.ui-badge--neutral{--t:var(--c-text-secondary)}.ui-badge--solid{background:var(--t);color:var(--c-bg)}.ui-badge--solid.ui-badge--primary{color:var(--c-on-primary)}.ui-badge--soft{background:var(--c-surface-alt);border-color:transparent}.ui-badge--dotted,.ui-badge--plain{border-width:1.5px;padding:0 calc(var(--space-md) - .5px)}.ui-badge--dotted{background:color-mix(in srgb,var(--t) 14%,transparent);border-style:dotted}.ui-badge--plain{border-color:var(--c-border);color:var(--c-text-secondary)}.ui-badge--quiet{min-height:20px;padding:0;border:0;border-radius:var(--radius-sm);line-height:1.35;flex-shrink:1;min-width:0}.ui-badge--quiet.ui-badge--solid{min-height:24px;padding:0 var(--space-sm)}.ui-badge--quiet .ui-icon{flex:none}.ui-badge__dot{flex:none;width:8px;height:8px;margin-inline-end:2px;border-radius:50%;background:var(--t)}";
