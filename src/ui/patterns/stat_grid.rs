//! Grid of StatTiles (home: CGPA / Today / Fee; attendance: present / absent /
//! total; grades: credits / CGPA / SGPA).

use crate::ui::primitives::IconName;
use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// One tile's data (props of `StatTile` as plain data).
#[derive(Clone, Debug, PartialEq)]
pub struct StatItem {
    /// Stable key passed to `onselect`.
    pub key: &'static str,
    pub value: String,
    pub label: String,
    pub hint: Option<String>,
    pub icon: Option<IconName>,
    pub tone: Tone,
}

/// - `items`.
/// - `columns`: default 3 (2 when any value is wider than ~6 chars, decided
///   by the feature).
/// - `loading`: render tile-shaped Skeletons instead (same count).
/// - `onselect(key)`: tiles become pressable.
#[component]
pub fn StatGrid(
    items: Vec<StatItem>,
    #[props(default = 3)] columns: u8,
    #[props(default)] loading: bool,
    onselect: Option<EventHandler<&'static str>>,
) -> Element {
    todo!()
}
