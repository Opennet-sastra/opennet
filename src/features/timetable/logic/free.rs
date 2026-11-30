//! Free blocks and free-together across owners.

use crate::features::timetable::model::{DaySchedule, FreeBlock, Owner, PeriodNo, WeekSchedule, Weekday};

/// Merges consecutive free/lunch slots into blocks (breaks between
/// periods do not split a block).
pub fn free_blocks(day: &DaySchedule) -> Vec<FreeBlock> {
    todo!()
}

/// Periods free in *every* given day schedule for the same weekday.
/// Used by "free together" with friends; works for one schedule too.
pub fn common_free_blocks(days: &[&DaySchedule]) -> Vec<FreeBlock> {
    todo!()
}

/// Owners (from `others`) who are also free/lunch in the given slot.
/// Powers "Arun is free too" hints on free cards.
pub fn free_together_at(
    weekday: Weekday,
    period: PeriodNo,
    others: &[WeekSchedule],
) -> Vec<Owner> {
    todo!()
}
