//! Sheet to override one weekly slot: pick a course, mark free, or reset.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Button, ListRow, Sheet};

use crate::features::timetable::model::{Course, PeriodNo, SlotOverrideKind, Weekday};

/// Lists registered courses + "Free"; "Reset to portal" when overridden.
#[component]
pub fn SlotEditorSheet(
    day: Weekday,
    period: PeriodNo,
    courses: Vec<Course>,
    current: Option<SlotOverrideKind>,
    on_save: EventHandler<Option<SlotOverrideKind>>,
    on_close: EventHandler<()>,
) -> Element {
    todo!()
}
