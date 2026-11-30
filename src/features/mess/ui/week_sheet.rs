//! Full-week view: bottom sheet with a Mon..Sun day picker (option A in
//! the doc). Opened from the home card; never a screen of its own.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Badge, Button, Section, Sheet, SheetPlacement, TabItem, Tabs, TabsVariant, Text};

use crate::features::mess::model::{DayMenu, LocalDate, MealTimings, WeekParity};

/// Reads `use_mess()`; open while `state.sheet` is `Some(date)`.
/// Title "Mess menu · {mess}", subtitle "Week of 30 Nov · Even week".
/// `Tabs` (Pill) Mon..Sun with dates of that mess week, default = the
/// opened date. Header actions: ‹ › to step a week (parity re-derived),
/// and "Wrong week?" -> `ParityFix`. Body: `DayMeals` for the selected day.
#[component]
pub fn MessWeekSheet() -> Element {
    todo!()
}

/// Four meal sections for one date: name, window from the date's own
/// timing set (holiday breakfast on Sundays/holidays), `MealItems`, and a
/// "Now" / "Next" badge only when `date` is today.
#[component]
fn DayMeals(
    date: LocalDate,
    day: Option<DayMenu>,
    timings: MealTimings,
    today: LocalDate,
) -> Element {
    todo!()
}

/// Inline confirm: "Mark this week as Odd/Even?" -> `MessState::pin_week`
/// for the shown week; "Reset to automatic" -> `clear_pin` when pinned.
#[component]
fn ParityFix(week_of: LocalDate, shown: WeekParity, pinned: bool) -> Element {
    todo!()
}
