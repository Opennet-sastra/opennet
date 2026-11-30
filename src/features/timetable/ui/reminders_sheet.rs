//! Sheet for class reminder settings (toggle + minutes before).

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Sheet, Switch, TabItem, Tabs, TabsVariant};

use crate::features::timetable::model::ReminderSettings;

/// Toggle and lead time (5/10/15 min). Shows "Not available on this
/// device" when `supported` is false.
#[component]
pub fn RemindersSheet(
    settings: ReminderSettings,
    supported: bool,
    on_save: EventHandler<ReminderSettings>,
    on_close: EventHandler<()>,
) -> Element {
    todo!()
}
