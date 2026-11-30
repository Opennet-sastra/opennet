//! Planning class reminders (platform scheduling is in `service`).

use crate::features::timetable::model::{
    LocalDate, LocalDateTime, Reminder, ReminderSettings, WeekSchedule,
};

/// Reminders to schedule from `now` for `horizon_days`: one per class
/// start (consecutive periods of the same course count once), fired
/// `lead_minutes` before, skipping times already past and no-class days.
pub fn plan_reminders(
    settings: ReminderSettings,
    now: LocalDateTime,
    horizon_days: u16,
    week_for: &dyn Fn(LocalDate) -> WeekSchedule,
) -> Vec<Reminder> {
    todo!()
}
