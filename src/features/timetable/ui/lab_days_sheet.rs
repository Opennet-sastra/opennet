//! Sheet to choose which day each split-batch lab is attended.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Button, ListRow, Sheet, TabItem, Tabs, TabsVariant};

use crate::features::timetable::model::{LabChoice, LabDayPreference};

/// One row per lab with only its `allowed_days` selectable. Opened from
/// the menu, or offered once (dismissible card) when `labs_needing_choice`
/// is non-empty. Save is enabled when every row has a day.
#[component]
pub fn LabDaysSheet(
    choices: Vec<LabChoice>,
    on_save: EventHandler<Vec<LabDayPreference>>,
    on_close: EventHandler<()>,
) -> Element {
    todo!()
}
