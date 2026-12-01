//! Schedule pipeline: infer lab pairs -> lab prefs -> overrides ->
//! resolve each day -> week. Plus lab setup detection.

use crate::features::timetable::model::{
    BellSchedule, CalendarDay, Course, LabChoice, LabDayPreference, LocalDate, PeriodNo, RawEntry,
    ResolvedSlot, SlotOverride, Timetable, UserEdits, WeekSchedule, Weekday,
};

/// Adds the missing partner hour for labs listed in only one period of
/// their block, unless the partner holds a non-lab class or a user override.
pub fn infer_lab_partners(
    bell: &BellSchedule,
    entries: &[RawEntry],
    courses: &[Course],
    overrides: &[SlotOverride],
) -> Vec<RawEntry> {
    todo!()
}

/// Applies lab day preferences: keeps the lab only on the preferred day
/// (moving its block there if needed) and removes it from other days.
/// Skips a preference when the target slots hold a non-lab class or a lab
/// that is unconfigured / prefers the same day.
pub fn apply_lab_preferences(
    bell: &BellSchedule,
    entries: Vec<RawEntry>,
    courses: &[Course],
    prefs: &[LabDayPreference],
) -> Vec<RawEntry> {
    todo!()
}

/// Applies weekly slot overrides last (they always win).
pub fn apply_slot_overrides(
    entries: Vec<RawEntry>,
    courses: &[Course],
    overrides: &[SlotOverride],
) -> Vec<RawEntry> {
    todo!()
}

/// Lunch period for a day given which periods hold classes *after* all
/// resolution: the first free lunch candidate, or `None` if all are taken.
pub fn lunch_period(bell: &BellSchedule, occupied: &[PeriodNo]) -> Option<PeriodNo> {
    todo!()
}

/// Resolves one weekday's slots from fully processed entries: picks one
/// entry per slot (preferring resolvable courses, then the preferred lab),
/// merges per-slot room/faculty over course defaults, marks lunch/free,
/// attaches notes and colours, then trims to first..=last occupied slot.
pub fn resolve_day(
    bell: &BellSchedule,
    order_day: Weekday,
    entries: &[RawEntry],
    courses: &[Course],
    edits: &UserEdits,
) -> Vec<ResolvedSlot> {
    todo!()
}

/// Builds the week shown for the week starting `week_start`: runs the
/// pipeline (infer -> lab prefs -> overrides), then per tab resolves its
/// day order and renders that weekday's slots (empty for no-class/unknown).
pub fn build_week(
    bell: &BellSchedule,
    timetable: &Timetable,
    edits: &UserEdits,
    calendar: &[CalendarDay],
    week_start: LocalDate,
) -> WeekSchedule {
    todo!()
}

/// Labs that need a day choice: scheduled lab courses with more than one
/// possible day and no valid preference (missing, or a day it never runs).
pub fn labs_needing_choice(
    bell: &BellSchedule,
    timetable: &Timetable,
    prefs: &[LabDayPreference],
) -> Vec<LabChoice> {
    todo!()
}
