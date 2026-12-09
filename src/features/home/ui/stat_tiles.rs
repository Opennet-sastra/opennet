//! Row of three tiles: CGPA (maskable), Today status, Fee due.

use dioxus::prelude::*;

use crate::features::home::model::{HomeTarget, StatTiles};

/// Stat tile row; each tile navigates to its own target.
#[component]
pub fn StatTileRow(stats: StatTiles, on_open: EventHandler<HomeTarget>) -> Element {
    todo!()
}

/// Display string for the Today tile.
pub fn day_status_label(_status: &crate::features::home::model::DayStatus) -> String {
    todo!()
}

/// Format rupees with Indian digit grouping, e.g. "₹1,25,000".
pub fn format_inr(_amount: u64) -> String {
    todo!()
}
