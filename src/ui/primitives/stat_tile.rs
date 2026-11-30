//! Big-number tile (CGPA, attendance %, fee due, present/absent counts).
//! A "summary row" is just several StatTiles in a horizontal `Stack`.

use super::icon::IconName;
use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// Value + label tile.
/// - `value`: pre-formatted value string (formatting belongs to feature logic).
/// - `label`: caption under the value.
/// - `hint`: optional extra line (e.g. "today", "+2 since last week").
/// - `icon`: optional corner icon.
/// - `tone`: colour of the value (e.g. Danger when attendance is below threshold).
/// - `onclick`: optional drill-down.
#[component]
pub fn StatTile(
    value: String,
    label: String,
    hint: Option<String>,
    icon: Option<IconName>,
    #[props(default)] tone: Tone,
    onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
