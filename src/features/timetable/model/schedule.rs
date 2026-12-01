//! Resolved schedule: what the UI renders.

use super::calendar::DayOrder;
use super::source::{Course, Owner};
use super::time::{LocalDate, PeriodSlot, Weekday};

/// Where a resolved class slot came from (shown subtly; helps debugging).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotSource {
    Portal,
    /// Filled-in second hour of a lab the portal listed only once.
    InferredLabPair,
    /// Lab placed here because of a `LabDayPreference`.
    LabPreference,
    UserOverride,
}

/// A class occupying a slot, with per-slot room/faculty already merged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassInfo {
    pub course: Course,
    pub room: Option<String>,
    pub faculty: Option<String>,
    pub is_lab: bool,
    pub note: Option<String>,
    pub color_index: usize,
    pub source: SlotSource,
}

/// What occupies a slot after resolution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SlotKind {
    Class(ClassInfo),
    Lunch,
    Free,
}

/// One rendered cell: a period of a day plus its content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedSlot {
    pub period: PeriodSlot,
    pub kind: SlotKind,
}

/// The resolved schedule for one day tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DaySchedule {
    /// The tab this belongs to (Mon..Sat).
    pub weekday: Weekday,
    /// The concrete date this tab represents in the displayed week.
    pub date: LocalDate,
    /// Which weekday's order is being shown (differs on swapped Saturdays).
    pub order: DayOrder,
    /// Slots trimmed to first..=last occupied period (lunch counts).
    pub slots: Vec<ResolvedSlot>,
}

/// The resolved week, one `DaySchedule` per teaching day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeekSchedule {
    pub owner: Owner,
    pub days: Vec<DaySchedule>,
}
