//! Item list shared by the card and the week sheet.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Stack, Text, Tone};

use crate::features::mess::model::MenuItem;

/// Wrapped list of items, each with a small diet dot (veg / egg /
/// non-veg; no dot for `Unknown`). `limit` truncates with "+N more".
/// Empty list renders "Not listed" in muted text.
#[component]
pub fn MealItems(items: Vec<MenuItem>, limit: Option<usize>) -> Element {
    todo!()
}
