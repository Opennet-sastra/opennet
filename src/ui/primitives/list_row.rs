//! Standard row for lists and menus (settings, feature links, key/value info).
//! Replaces separate "list card", "info row" and "menu item" components.

use super::icon::{Icon, IconName};
use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// A single row: [leading icon] title/subtitle … [trailing] [chevron].
/// - `title`: primary text.
/// - `subtitle`: secondary line.
/// - `value`: right-aligned value text (key/value rows, e.g. "Hostel: A-Block").
/// - `leading`: icon in a circle.
/// - `plain`: the leading icon without its circle, for long menus.
/// - `initial`: text (e.g. first letter) in the 40px circle instead of an icon.
/// - `lead`: custom start column (a class time) instead of a circle.
/// - `status_tone`: colours `value` (trailing status text, semibold).
/// - `trailing`: custom right element (Badge, Switch); overrides `value`.
/// - `below`: full-width line under title/subtitle (status labels); wraps.
/// - `selected`: one choice in a list: a check when true, announced as pressed
///   or not, and no chevron.
/// - `expanded`: for a row that opens and closes what is under it: tells
///   screen readers which.
/// - `chevron`: show a ›; defaults to `true` when `onclick` is set.
/// - `disabled`.
/// - `onclick`: makes the row pressable.
/// Rows placed in a `Card { padded: false }` get hairline dividers between them.
#[component]
pub fn ListRow(
    title: String,
    subtitle: Option<String>,
    value: Option<String>,
    leading: Option<IconName>,
    #[props(default)] plain: bool,
    initial: Option<String>,
    lead: Option<Element>,
    status_tone: Option<Tone>,
    trailing: Option<Element>,
    below: Option<Element>,
    selected: Option<bool>,
    expanded: Option<bool>,
    chevron: Option<bool>,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    let pressable = onclick.is_some() && !disabled;
    let show_chevron = chevron.unwrap_or(onclick.is_some() && selected.is_none());
    let mut class = String::from("ui-row");
    // A time column and a line below make a row as tall as a subtitle does.
    if subtitle.is_some() || lead.is_some() || below.is_some() {
        class.push_str(" ui-row--two-line");
    }
    if leading.is_some() || initial.is_some() {
        class.push_str(" ui-row--leading");
    }
    if plain {
        class.push_str(" ui-row--plain");
    }
    if pressable {
        class.push_str(" ui-press ui-row--pressable");
    }
    if disabled {
        class.push_str(" ui-row--disabled");
    }
    rsx! {
        div {
            class,
            role: if pressable { "button" },
            "aria-pressed": selected.filter(|_| pressable).map(|on| if on { "true" } else { "false" }),
            "aria-expanded": expanded.map(|on| if on { "true" } else { "false" }),
            "aria-disabled": if disabled { "true" },
            onclick: move |e| {
                if disabled {
                    return;
                }
                if let Some(h) = &onclick {
                    h.call(e);
                }
            },
            if let Some(lead) = lead {
                div { class: "ui-row__lead", {lead} }
            } else if let Some(ch) = &initial {
                span { class: "ui-row__leading ui-row__leading--text", "{ch}" }
            } else if let Some(icon) = leading {
                span { class: "ui-row__leading",
                    Icon { name: icon, size: if plain { 22 } else { 18 } }
                }
            }
            // Text and trailing share one wrapping line: when the trailing
            // part (badges, amounts) leaves the text less than ~7em, it moves
            // under the text instead of squeezing it.
            div { class: "ui-row__main",
                div { class: "ui-row__text",
                    span { class: "ui-row__title", "{title}" }
                    if let Some(sub) = &subtitle {
                        span { class: "ui-row__subtitle", "{sub}" }
                    }
                }
                if let Some(t) = trailing {
                    div { class: "ui-row__trailing", {t} }
                } else if selected == Some(true) {
                    div { class: "ui-row__trailing",
                        Icon { name: IconName::Check, size: 20, tone: Tone::Primary }
                    }
                } else if let Some(v) = &value {
                    span {
                        class: if status_tone.is_some() { "ui-row__value ui-row__value--status" } else { "ui-row__value" },
                        style: if let Some(t) = status_tone { "color:{t.text_var()}" },
                        "{v}"
                    }
                }
                if let Some(b) = below {
                    div { class: "ui-row__below", {b} }
                }
            }
            if show_chevron {
                span { class: "ui-row__chevron",
                    Icon { name: IconName::ChevronRight, size: 18 }
                }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-row{position:relative;display:flex;align-items:center;gap:var(--space-md);min-height:var(--m-row-h-compact);padding:var(--space-sm) var(--space-lg)}\
.ui-row--two-line{min-height:var(--m-row-h);padding-block:var(--space-md)}\
.ui-row+.ui-row::before{content:'';position:absolute;top:0;right:0;left:var(--space-lg);border-top:1px solid var(--c-border)}\
.ui-row--leading+.ui-row--leading::before{left:calc(var(--space-lg) + 40px + var(--space-md))}\
.ui-row--plain+.ui-row--plain::before{left:calc(var(--space-lg) + 24px + var(--space-md))}.ui-row--pressable{cursor:pointer}.ui-row--pressable:active{background:var(--c-surface-alt)}.ui-row--disabled{opacity:0.45}\
.ui-row__leading{flex:none;display:flex;align-items:center;justify-content:center;width:40px;height:40px;border-radius:var(--radius-full);background:var(--c-surface-alt);color:var(--c-accent)}\
.ui-row--plain .ui-row__leading{width:24px;height:24px;border-radius:0;background:none}.ui-row__leading--text{font:var(--type-heading);color:var(--c-text);white-space:nowrap}\
.ui-row__lead{flex:none}.ui-row__main{flex:1;min-width:0;display:flex;flex-wrap:wrap;align-items:center;gap:var(--space-xs) var(--space-md)}\
.ui-row__text{flex:1 1 7em;min-width:0;display:flex;flex-direction:column;gap:var(--space-xxs)}\
.ui-row__title{font:var(--type-row);color:var(--c-text);overflow-wrap:break-word}\
.ui-row__subtitle{font:var(--type-caption);line-height:1.35;color:var(--c-text-secondary);overflow-wrap:break-word}\
.ui-row__value{flex:0 1 auto;min-width:0;margin-left:auto;font:var(--type-body);color:var(--c-text-secondary);text-align:end;overflow-wrap:anywhere}\
.ui-row__value--status{font-weight:600}\
.ui-row__trailing{flex:0 1 auto;min-width:0;max-width:100%;margin-left:auto;display:flex;align-items:center;justify-content:flex-end}\
.ui-row__trailing .ui-stack--h{flex-wrap:wrap;justify-content:flex-end}\
.ui-row__below{flex:1 0 100%;min-width:0;display:flex;flex-wrap:wrap;align-items:center;gap:var(--space-xs) var(--space-md);padding-top:var(--space-xxs)}.ui-row__below:has(>.ui-badge:not(.ui-badge--quiet)){gap:var(--space-xs)}.ui-row__below .ui-badge:not(.ui-badge--quiet){padding:0 var(--space-sm)}\
.ui-row__chevron{flex:none;color:var(--c-text-muted);margin-inline-end:calc(-1 * var(--space-xs))}";
