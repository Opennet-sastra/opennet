//! Bottom sheet to choose a mess (day scholars, wrong portal mapping).

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{ListRow, Sheet, SheetPlacement};

use crate::features::mess::model::{MessId, MessInfo};

/// One `ListRow` per directory entry, check on `selected`, plus "Use my
/// hostel's mess" (clears the override). Calls `MessState::choose_mess`.
#[component]
pub fn MessPickerSheet(
    open: bool,
    on_close: EventHandler<()>,
    directory: Vec<MessInfo>,
    selected: Option<MessId>,
) -> Element {
    todo!()
}
