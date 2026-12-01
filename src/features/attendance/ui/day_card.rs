//! One day of the hour-wise list.

use dioxus::prelude::*;

use crate::features::attendance::model::DayRecord;

/// Date + weekday (+ "follows Mon" for working Saturdays), day totals, row of HourChips;
/// tap expands to per-hour course names, times and absence reasons.
#[component]
pub fn DayCard(day: DayRecord) -> Element {
    todo!()
}
