//! One hour cell.

use dioxus::prelude::*;

use crate::features::attendance::model::{HourCell, LocalDate};

/// Colour by effective status; OD / manual-absent / superseded styles. In
/// MarkOd / MarkAbsent mode a tap calls overrides::logic::toggle_* and shows a
/// toast on Rejected; in View mode a tap on an absent opens AbsenceReasonSheet.
#[component]
pub fn HourChip(date: LocalDate, cell: HourCell) -> Element {
    todo!()
}
