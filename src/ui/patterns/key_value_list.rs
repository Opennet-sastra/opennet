//! Card of label → value rows (profile details, streak details, portal vs
//! adjusted numbers, hostel info).

use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// One pair.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyValue {
    pub label: String,
    pub value: String,
    /// Colour of the value (e.g. Danger for "Below 75%").
    pub tone: Tone,
    /// Copy-on-long-press (register number, email).
    pub copyable: bool,
}

/// Card (`padded: false`) of compact rows: label muted on the left, value
/// right-aligned, wrapping under the label when too long.
/// - `items`, `title` (optional SectionHeader above), `dense` (ROW_H_COMPACT).
#[component]
pub fn KeyValueList(
    items: Vec<KeyValue>,
    title: Option<String>,
    #[props(default = true)] dense: bool,
) -> Element {
    todo!()
}
