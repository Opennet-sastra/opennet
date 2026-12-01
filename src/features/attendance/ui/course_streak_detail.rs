//! Streak detail for one course.

use dioxus::prelude::*;

use crate::features::attendance::streaks::model::CourseStreak;

/// Sheet: current / longest streak, status, last class date, present/absent totals.
#[component]
pub fn CourseStreakDetail(streak: CourseStreak, on_close: EventHandler<()>) -> Element {
    todo!()
}
