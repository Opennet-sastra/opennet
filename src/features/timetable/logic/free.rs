//! Free blocks and free-together across owners.

use crate::features::timetable::model::{
    DaySchedule, FreeBlock, Owner, PeriodNo, SlotKind, WeekSchedule, Weekday,
};

/// Merges consecutive free/lunch slots into blocks (breaks between
/// periods do not split a block).
pub fn free_blocks(day: &DaySchedule) -> Vec<FreeBlock> {
    let mut out: Vec<FreeBlock> = Vec::new();
    let mut open = false;
    for slot in &day.slots {
        if matches!(slot.kind, SlotKind::Class(_)) {
            open = false;
            continue;
        }
        let lunch = matches!(slot.kind, SlotKind::Lunch);
        match out.last_mut().filter(|_| open) {
            Some(b) => {
                b.to = slot.period.no;
                b.end = slot.period.end;
                b.includes_lunch |= lunch;
            }
            None => {
                open = true;
                out.push(FreeBlock {
                    weekday: day.weekday,
                    from: slot.period.no,
                    to: slot.period.no,
                    start: slot.period.start,
                    end: slot.period.end,
                    includes_lunch: lunch,
                });
            }
        }
    }
    out
}

/// Periods free in *every* given day schedule for the same weekday.
/// Used by "free together" with friends; works for one schedule too.
pub fn common_free_blocks(days: &[&DaySchedule]) -> Vec<FreeBlock> {
    todo!()
}

/// Owners (from `others`) who are also free/lunch in the given slot.
/// Powers "Arun is free too" hints on free cards.
pub fn free_together_at(weekday: Weekday, period: PeriodNo, others: &[WeekSchedule]) -> Vec<Owner> {
    todo!()
}
