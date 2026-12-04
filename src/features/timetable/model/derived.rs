//! Values derived from a resolved schedule: now/next, free blocks,
//! lab choices, and view enums.

use super::calendar::NoClassReason;
use super::schedule::ResolvedSlot;
use super::source::Course;
use super::time::{ClockTime, LocalDate, PeriodNo, Weekday};

/// Where "now" falls relative to today's schedule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NowStatus {
    NoClassesToday(NoClassReason),
    /// Day order unknown (e.g. Saturday without calendar data).
    UnknownDay,
    BeforeFirst {
        next: ResolvedSlot,
        starts_in_min: u16,
    },
    InSlot {
        current: ResolvedSlot,
        ends_in_min: u16,
        next: Option<ResolvedSlot>,
    },
    /// Between periods (short break), before `next` starts.
    Break {
        next: ResolvedSlot,
        starts_in_min: u16,
    },
    DoneForDay,
}

/// The next class from now, possibly on a later day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpcomingClass {
    pub date: LocalDate,
    pub slot: ResolvedSlot,
}

/// A run of consecutive non-class periods (free and/or lunch).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FreeBlock {
    pub weekday: Weekday,
    pub from: PeriodNo,
    pub to: PeriodNo,
    pub start: ClockTime,
    pub end: ClockTime,
    pub includes_lunch: bool,
}

/// A lab that needs a day choice, with the days it can be on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabChoice {
    pub course: Course,
    pub allowed_days: Vec<Weekday>,
    pub current: Option<Weekday>,
}
/// Own day list vs friends' timetables.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ViewMode {
    #[default]
    Day,
    Friends,
}
