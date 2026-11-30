//! Bell schedule and clock arithmetic: which period runs when.

use crate::features::timetable::model::{
    BellSchedule, ClockTime, LocalDateTime, PeriodNo, PeriodSlot,
};

impl BellSchedule {
    /// The standard 8-period day (8:45–5:15, breaks 10:45–11:00 and
    /// 3:00–3:15, lunch candidates P4/P5, lab blocks P1, P3, P5, P7).
    pub fn standard() -> Self {
        todo!()
    }
}

/// Builds a `ClockTime` from 24-hour `h:m`; `None` if out of range.
pub fn clock(h: u8, m: u8) -> Option<ClockTime> {
    todo!()
}

/// Formats a time as "9:45 AM" for display.
pub fn format_clock(t: ClockTime) -> String {
    todo!()
}

/// Looks up a period's times in the bell schedule.
pub fn period_slot(bell: &BellSchedule, no: PeriodNo) -> Option<PeriodSlot> {
    todo!()
}

/// Period running at `t` (start inclusive, end exclusive); `None` in breaks
/// and outside the day.
pub fn period_at(bell: &BellSchedule, t: ClockTime) -> Option<PeriodNo> {
    todo!()
}

/// First period whose start is strictly after `t`.
pub fn next_period_after(bell: &BellSchedule, t: ClockTime) -> Option<PeriodSlot> {
    todo!()
}

/// Next instant after `now` at which any derived "now" state can change:
/// a period start/end or local midnight. Drives the UI ticker.
pub fn next_boundary_after(bell: &BellSchedule, now: LocalDateTime) -> LocalDateTime {
    todo!()
}

/// Lab block containing `period` as `(start, start+1)`, if it is inside a
/// configured block and both periods exist.
pub fn lab_pair(bell: &BellSchedule, period: PeriodNo) -> Option<(PeriodNo, PeriodNo)> {
    todo!()
}
