//! One fee demand row.

use dioxus::prelude::*;

use crate::features::fees::model::FeeId;

/// ListRow: title, subtitle = formatted due date + `logic::due_label`,
/// value = amount; trailing Badge: Overdue (Danger), Due soon (Warning),
/// Processing (Info), "New"/"Updated" (Primary) when in `state.unseen`.
/// Highlighted when it is the current `state.focus`.
#[component]
pub fn DemandRow(id: FeeId) -> Element {
    todo!()
}
