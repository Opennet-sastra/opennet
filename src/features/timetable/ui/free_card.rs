//! Card for a free or lunch slot, merged across consecutive free periods.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::Card;

use crate::features::timetable::model::FreeBlock;

/// "Free · 2:00–4:15" or "Lunch". `free_with` lists friend nicknames who
/// are also free (empty until the friends feature exists).
#[component]
pub fn FreeCard(block: FreeBlock, is_now: bool, free_with: Vec<String>) -> Element {
    todo!()
}
