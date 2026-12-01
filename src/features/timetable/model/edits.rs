//! Local, user-made edits layered on top of the portal timetable.

use std::collections::BTreeMap;

use super::calendar::CalendarDay;
use super::time::{LocalDateTime, PeriodNo, Weekday};

/// Which day the user attends a split-batch lab that appears on several days.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabDayPreference {
    pub course_code: String,
    pub day: Weekday,
}

/// What a user override puts into a weekly slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SlotOverrideKind {
    Course { code: String },
    Free,
}

/// A recurring weekly correction to one slot (portal is wrong / outdated).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotOverride {
    pub day: Weekday,
    pub period: PeriodNo,
    pub kind: SlotOverrideKind,
}

/// All local, user-made edits layered on top of the portal timetable.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct UserEdits {
    pub lab_days: Vec<LabDayPreference>,
    pub slot_overrides: Vec<SlotOverride>,
    /// Per-date day-order corrections ("this Saturday follows Wed", "holiday").
    pub day_orders: Vec<CalendarDay>,
    /// Free-text note per course code, e.g. faculty cabin. Max length in logic.
    pub course_notes: BTreeMap<String, String>,
    pub reminders: ReminderSettings,
}
/// Opt-in reminder settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReminderSettings {
    pub enabled: bool,
    /// Minutes before class start.
    pub lead_minutes: u16,
}

impl Default for ReminderSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            lead_minutes: 10,
        }
    }
}

/// One local notification to schedule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reminder {
    /// Stable id (date + period) so rescheduling replaces, not duplicates.
    pub id: String,
    pub fire_at: LocalDateTime,
    pub title: String,
    pub body: String,
}
