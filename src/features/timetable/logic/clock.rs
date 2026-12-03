//! Bell schedule and clock arithmetic: which period runs when.

use crate::features::timetable::model::{
    BellSchedule, ClockTime, LocalDateTime, PeriodNo, PeriodSlot,
};

use super::dates::add_days;

const MINUTES_PER_DAY: u16 = 24 * 60;

impl BellSchedule {
    /// The standard 8-period day (8:45–5:15, breaks 10:45–11:00 and
    /// 3:00–3:15, lunch candidates P4/P5, lab blocks P1, P3, P5, P7).
    pub fn standard() -> Self {
        // (start, end) in minutes since midnight.
        const TIMES: [(u16, u16); 8] = [
            (8 * 60 + 45, 9 * 60 + 45),
            (9 * 60 + 45, 10 * 60 + 45),
            (11 * 60, 12 * 60),
            (12 * 60, 13 * 60),
            (13 * 60, 14 * 60),
            (14 * 60, 15 * 60),
            (15 * 60 + 15, 16 * 60 + 15),
            (16 * 60 + 15, 17 * 60 + 15),
        ];
        Self {
            periods: TIMES
                .iter()
                .enumerate()
                .map(|(i, &(s, e))| PeriodSlot {
                    no: PeriodNo(i as u8 + 1),
                    start: ClockTime(s),
                    end: ClockTime(e),
                })
                .collect(),
            lunch_candidates: vec![PeriodNo(4), PeriodNo(5)],
            lab_block_starts: vec![PeriodNo(1), PeriodNo(3), PeriodNo(5), PeriodNo(7)],
        }
    }
}

/// Builds a `ClockTime` from 24-hour `h:m`; `None` if out of range.
pub fn clock(h: u8, m: u8) -> Option<ClockTime> {
    (h < 24 && m < 60).then(|| ClockTime(u16::from(h) * 60 + u16::from(m)))
}

/// Formats a time as "9:45 AM" for display.
pub fn format_clock(t: ClockTime) -> String {
    let (h, m) = (t.0 / 60, t.0 % 60);
    let h12 = match h % 12 {
        0 => 12,
        x => x,
    };
    format!("{h12}:{m:02} {}", if h < 12 { "AM" } else { "PM" })
}

/// "9:45" (12-hour, no AM/PM) for compact rows.
pub fn format_hm(t: ClockTime) -> String {
    let h = match (t.0 / 60) % 12 {
        0 => 12,
        x => x,
    };
    format!("{h}:{:02}", t.0 % 60)
}

/// "8:45–9:35" for a row's time span.
pub fn format_range(start: ClockTime, end: ClockTime) -> String {
    format!("{}–{}", format_hm(start), format_hm(end))
}

/// "22 min" or "1 h 50 min" for countdown labels.
pub fn format_minutes(min: u16) -> String {
    match (min / 60, min % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

/// Looks up a period's times in the bell schedule.
pub fn period_slot(bell: &BellSchedule, no: PeriodNo) -> Option<PeriodSlot> {
    bell.periods.iter().find(|p| p.no == no).copied()
}

/// Period running at `t` (start inclusive, end exclusive); `None` in breaks
/// and outside the day.
pub fn period_at(bell: &BellSchedule, t: ClockTime) -> Option<PeriodNo> {
    bell.periods
        .iter()
        .find(|p| p.start <= t && t < p.end)
        .map(|p| p.no)
}

/// First period whose start is strictly after `t`.
pub fn next_period_after(bell: &BellSchedule, t: ClockTime) -> Option<PeriodSlot> {
    bell.periods
        .iter()
        .filter(|p| p.start > t)
        .min_by_key(|p| p.start)
        .copied()
}

/// Next instant after `now` at which any derived "now" state can change:
/// a period start/end or local midnight. Drives the UI ticker.
pub fn next_boundary_after(bell: &BellSchedule, now: LocalDateTime) -> LocalDateTime {
    let next = bell
        .periods
        .iter()
        .flat_map(|p| [p.start, p.end])
        .filter(|&t| t > now.time)
        .min();
    match next {
        Some(time) if time.0 < MINUTES_PER_DAY => LocalDateTime {
            date: now.date,
            time,
        },
        _ => LocalDateTime {
            date: add_days(now.date, 1),
            time: ClockTime(0),
        },
    }
}

/// Lab block containing `period` as `(start, start+1)`, if it is inside a
/// configured block and both periods exist.
pub fn lab_pair(bell: &BellSchedule, period: PeriodNo) -> Option<(PeriodNo, PeriodNo)> {
    let start = bell
        .lab_block_starts
        .iter()
        .copied()
        .find(|s| period == *s || period.0 == s.0 + 1)?;
    let second = PeriodNo(start.0 + 1);
    (period_slot(bell, start).is_some() && period_slot(bell, second).is_some())
        .then_some((start, second))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::timetable::model::LocalDate;

    fn t(h: u8, m: u8) -> ClockTime {
        clock(h, m).unwrap()
    }

    #[test]
    fn period_edges() {
        let b = BellSchedule::standard();
        assert_eq!(period_at(&b, t(8, 44)), None);
        assert_eq!(period_at(&b, t(8, 45)), Some(PeriodNo(1)));
        assert_eq!(period_at(&b, t(9, 45)), Some(PeriodNo(2)));
        assert_eq!(period_at(&b, t(10, 50)), None);
        assert_eq!(period_at(&b, t(17, 15)), None);
    }

    #[test]
    fn next_period() {
        let b = BellSchedule::standard();
        assert_eq!(next_period_after(&b, t(10, 50)).unwrap().no, PeriodNo(3));
        assert_eq!(next_period_after(&b, t(8, 45)).unwrap().no, PeriodNo(2));
        assert!(next_period_after(&b, t(17, 15)).is_none());
    }

    #[test]
    fn boundaries() {
        let b = BellSchedule::standard();
        let d = LocalDate {
            year: 2026,
            month: 12,
            day: 3,
        };
        let at = |time| LocalDateTime { date: d, time };
        assert_eq!(next_boundary_after(&b, at(t(9, 0))).time, t(9, 45));
        assert_eq!(next_boundary_after(&b, at(t(10, 50))).time, t(11, 0));
        let after = next_boundary_after(&b, at(t(18, 0)));
        assert_eq!(after.time, ClockTime(0));
        assert_eq!(after.date.day, 4);
    }

    #[test]
    fn lab_pairs_and_format() {
        let b = BellSchedule::standard();
        assert_eq!(lab_pair(&b, PeriodNo(2)), Some((PeriodNo(1), PeriodNo(2))));
        assert_eq!(lab_pair(&b, PeriodNo(5)), Some((PeriodNo(5), PeriodNo(6))));
        assert_eq!(lab_pair(&b, PeriodNo(9)), None);
        assert_eq!(format_clock(t(9, 45)), "9:45 AM");
        assert_eq!(format_clock(t(13, 0)), "1:00 PM");
        assert_eq!(format_clock(t(0, 5)), "12:05 AM");
        assert!(clock(24, 0).is_none());
        assert_eq!(format_range(t(8, 45), t(9, 35)), "8:45–9:35");
        assert_eq!(format_range(t(13, 0), t(15, 0)), "1:00–3:00");
        assert_eq!(format_minutes(22), "22 min");
        assert_eq!(format_minutes(110), "1 h 50 min");
        assert_eq!(format_minutes(120), "2 h");
    }
}
