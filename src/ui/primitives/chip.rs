//! Selectable / removable chip (filters, tags, day picks, "Now" markers that
//! are interactive). Static labels use `Badge` instead.

use super::icon::IconName;
use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// Pill-shaped toggle, min height `TOUCH_MIN` hit area (32px visual).
/// - `label`, `icon?`.
/// - `selected`: filled with tone colour when true, outlined otherwise.
/// - `tone`: colour role when selected (default Primary).
/// - `count`: optional trailing count ("Absent 3").
/// - `onclick`: toggle/select.
/// - `on_remove`: shows a ✕ (removable tag).
#[component]
pub fn Chip(
    label: String,
    icon: Option<IconName>,
    #[props(default)] selected: bool,
    #[props(default = Tone::Primary)] tone: Tone,
    count: Option<u32>,
    onclick: Option<EventHandler<MouseEvent>>,
    on_remove: Option<EventHandler<()>>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
