//! One calculator row: name/code, credits field (when editable), grade chips,
//! include switch, internal-mark hint "38/50" from the internal-marks feature.

use dioxus::prelude::*;

use crate::features::cgpa::model::CalcRow;

#[component]
pub fn CalculatorRow(
    row: CalcRow,
    on_change: EventHandler<CalcRow>,
    on_remove: EventHandler<u64>,
) -> Element {
    todo!()
}
