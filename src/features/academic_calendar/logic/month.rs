//! Month arithmetic and the month grid.

use crate::features::academic_calendar::model::{
    AcademicCalendar, DateNotes, DayCell, DayKind, EventCategory, LocalDate, MonthCursor,
    MonthGrid, Weekday,
};
use crate::features::timetable::logic::{add_days, weekday_of};

use super::query::{day_entry, events_on};

/// Month containing `date`.
pub fn month_of(date: LocalDate) -> MonthCursor {
    MonthCursor {
        year: date.year,
        month: date.month,
    }
}

/// Shifts a month cursor by `delta` months (handles year roll-over).
pub fn add_months(cursor: MonthCursor, delta: i32) -> MonthCursor {
    // Months since year 0, so the arithmetic never needs a special case.
    let index = cursor.year * 12 + i32::from(cursor.month) - 1 + delta;
    MonthCursor {
        year: index.div_euclid(12),
        month: u8::try_from(index.rem_euclid(12) + 1).unwrap_or(1),
    }
}

/// Days in a month, leap years included.
pub fn days_in_month(cursor: MonthCursor) -> u8 {
    match cursor.month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            let y = cursor.year;
            if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 {
                29
            } else {
                28
            }
        }
    }
}

/// Whole days from `from` to `to` (negative when `to` is earlier).
pub fn days_between(from: LocalDate, to: LocalDate) -> i32 {
    let make = |d: LocalDate| {
        chrono::NaiveDate::from_ymd_opt(d.year, u32::from(d.month), u32::from(d.day))
    };
    match (make(from), make(to)) {
        (Some(a), Some(b)) => i32::try_from((b - a).num_days()).unwrap_or(0),
        _ => 0,
    }
}

/// Monday = 0 .. Sunday = 6.
fn monday_index(day: Weekday) -> i32 {
    match day {
        Weekday::Mon => 0,
        Weekday::Tue => 1,
        Weekday::Wed => 2,
        Weekday::Thu => 3,
        Weekday::Fri => 4,
        Weekday::Sat => 5,
        Weekday::Sun => 6,
    }
}

/// Dot order on a cell: what matters most to a student first.
const MARKER_ORDER: [EventCategory; 5] = [
    EventCategory::Holiday,
    EventCategory::Deadline,
    EventCategory::Fest,
    EventCategory::Academic,
    EventCategory::Notice,
];

fn markers_on(cal: &AcademicCalendar, date: LocalDate) -> Vec<EventCategory> {
    let events = events_on(cal, date);
    MARKER_ORDER
        .into_iter()
        .filter(|c| events.iter().any(|e| e.category == *c))
        .take(3)
        .collect()
}

fn cell(
    cal: Option<&AcademicCalendar>,
    notes: &DateNotes,
    cursor: MonthCursor,
    date: LocalDate,
    today: LocalDate,
    selected: LocalDate,
) -> DayCell {
    let entry = cal.and_then(|c| day_entry(c, date));
    let swapped_to = entry
        .filter(|e| e.kind == DayKind::Instructional)
        .and_then(|e| e.follows)
        .filter(|f| *f != weekday_of(date));
    DayCell {
        date,
        in_month: month_of(date) == cursor,
        is_today: date == today,
        is_selected: date == selected,
        kind: entry.map(|e| e.kind),
        swapped_to,
        markers: cal.map(|c| markers_on(c, date)).unwrap_or_default(),
        has_note: notes.get(&date).is_some_and(|n| !n.trim().is_empty()),
    }
}

/// Monday-first grid for `cursor`: padding cells from neighbouring months,
/// today / selected flags, day kind, Saturday swap, event markers, notes.
pub fn month_grid(
    cal: Option<&AcademicCalendar>,
    notes: &DateNotes,
    cursor: MonthCursor,
    today: LocalDate,
    selected: LocalDate,
) -> MonthGrid {
    let first = LocalDate {
        year: cursor.year,
        month: cursor.month,
        day: 1,
    };
    let lead = monday_index(weekday_of(first));
    let total = lead + i32::from(days_in_month(cursor));
    let week_count = (total + 6) / 7;
    let start = add_days(first, -lead);
    let weeks = (0..week_count)
        .map(|w| {
            std::array::from_fn(|i| {
                let offset = w * 7 + i32::try_from(i).unwrap_or(0);
                cell(cal, notes, cursor, add_days(start, offset), today, selected)
            })
        })
        .collect();
    MonthGrid { cursor, weeks }
}

/// Initial month: today's month if the calendar covers it, otherwise the
/// covered month nearest to today (calendar published late / expired).
pub fn nearest_month_with_data(cal: &AcademicCalendar, today: LocalDate) -> MonthCursor {
    let here = month_of(today);
    let first = LocalDate {
        year: here.year,
        month: here.month,
        day: 1,
    };
    let last = LocalDate {
        day: days_in_month(here),
        ..first
    };
    if cal.days.range(first..=last).next().is_some() {
        return here;
    }
    // Closest published date on either side of today.
    let after = cal.days.range(today..).next().map(|(d, _)| *d);
    let before = cal.days.range(..today).next_back().map(|(d, _)| *d);
    match (before, after) {
        (Some(b), Some(a)) if days_between(b, today) < days_between(today, a) => month_of(b),
        (_, Some(a)) => month_of(a),
        (Some(b), None) => month_of(b),
        (None, None) => here,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::academic_calendar::model::{
        CalendarEvent, CalendarTrack, Campus, DayEntry, EventId, Revision, TrackId,
    };
    use std::collections::BTreeMap;

    fn d(year: i32, month: u8, day: u8) -> LocalDate {
        LocalDate { year, month, day }
    }

    fn m(year: i32, month: u8) -> MonthCursor {
        MonthCursor { year, month }
    }

    fn cal(days: Vec<DayEntry>, mut events: Vec<CalendarEvent>) -> AcademicCalendar {
        // Same invariant `parse` guarantees: events sorted by start, then id.
        events.sort_by_key(|e| (e.starts_on, e.id.0));
        AcademicCalendar {
            track: CalendarTrack {
                id: TrackId("btech".into()),
                campus: Campus::Thanjavur,
                label: "B.Tech".into(),
                audience: "x".into(),
                first_year: false,
                sort_order: 1,
            },
            revision: Revision("r".into()),
            fetched_at: 0,
            days: days
                .into_iter()
                .map(|e| (e.date, e))
                .collect::<BTreeMap<_, _>>(),
            events,
            semesters: vec![],
        }
    }

    fn day(date: LocalDate, kind: DayKind, follows: Option<Weekday>) -> DayEntry {
        DayEntry {
            date,
            kind,
            follows,
            instructional_day_no: None,
            label: None,
        }
    }

    #[test]
    fn add_months_rolls_over_years() {
        assert_eq!(add_months(m(2026, 12), 1), m(2027, 1));
        assert_eq!(add_months(m(2027, 1), -1), m(2026, 12));
        assert_eq!(add_months(m(2026, 5), 0), m(2026, 5));
        assert_eq!(add_months(m(2026, 1), -13), m(2024, 12));
        assert_eq!(add_months(m(2026, 11), 26), m(2029, 1));
    }

    #[test]
    fn days_in_month_handles_leap_years() {
        assert_eq!(days_in_month(m(2028, 2)), 29);
        assert_eq!(days_in_month(m(2027, 2)), 28);
        assert_eq!(days_in_month(m(2100, 2)), 28);
        assert_eq!(days_in_month(m(2000, 2)), 29);
        assert_eq!(days_in_month(m(2026, 4)), 30);
        assert_eq!(days_in_month(m(2026, 12)), 31);
    }

    #[test]
    fn month_of_takes_year_and_month() {
        assert_eq!(month_of(d(2027, 1, 14)), m(2027, 1));
    }

    #[test]
    fn grid_pads_to_monday() {
        // 1 Jan 2027 is a Friday: four leading cells.
        let g = month_grid(
            None,
            &DateNotes::new(),
            m(2027, 1),
            d(2027, 1, 5),
            d(2027, 1, 14),
        );
        assert_eq!(g.weeks.len(), 5);
        assert_eq!(g.weeks[0][0].date, d(2026, 12, 28));
        assert!(!g.weeks[0][3].in_month);
        assert_eq!(g.weeks[0][4].date, d(2027, 1, 1));
        assert!(g.weeks[0][4].in_month);
        assert!(g.weeks[4][6].date >= d(2027, 1, 31));
    }

    #[test]
    fn month_starting_on_monday_has_no_leading_padding() {
        // 1 Feb 2027 is a Monday and has 28 days: exactly four weeks.
        let g = month_grid(
            None,
            &DateNotes::new(),
            m(2027, 2),
            d(2027, 2, 1),
            d(2027, 2, 1),
        );
        assert_eq!(g.weeks.len(), 4);
        assert_eq!(g.weeks[0][0].date, d(2027, 2, 1));
        assert!(g.weeks.iter().flatten().all(|c| c.in_month));
    }

    #[test]
    fn leap_february_and_six_week_months() {
        // Feb 2028: 29 days starting on Tuesday -> 5 weeks.
        let g = month_grid(
            None,
            &DateNotes::new(),
            m(2028, 2),
            d(2028, 2, 1),
            d(2028, 2, 1),
        );
        assert_eq!(g.weeks.len(), 5);
        assert_eq!(g.weeks.iter().flatten().filter(|c| c.in_month).count(), 29);
        // Oct 2022: starts on Saturday with 31 days -> 6 weeks.
        let g = month_grid(
            None,
            &DateNotes::new(),
            m(2022, 10),
            d(2022, 10, 1),
            d(2022, 10, 1),
        );
        assert_eq!(g.weeks.len(), 6);
    }

    #[test]
    fn cells_carry_today_selected_kind_swap_markers_and_notes() {
        let sat = d(2027, 1, 9); // Saturday following Wednesday's order
        let own = d(2027, 1, 11); // Monday following Monday
        let ev = |id, cat, a, b| CalendarEvent {
            id: EventId(id),
            title: "x".into(),
            category: cat,
            starts_on: a,
            ends_on: b,
            note: None,
        };
        let cal = cal(
            vec![
                day(sat, DayKind::Instructional, Some(Weekday::Wed)),
                day(own, DayKind::Instructional, Some(Weekday::Mon)),
                day(d(2027, 1, 14), DayKind::Holiday, None),
            ],
            vec![
                ev(1, EventCategory::Notice, d(2027, 1, 14), d(2027, 1, 14)),
                ev(2, EventCategory::Holiday, d(2027, 1, 13), d(2027, 1, 15)),
                ev(3, EventCategory::Fest, d(2027, 1, 14), d(2027, 1, 14)),
                ev(4, EventCategory::Deadline, d(2027, 1, 14), d(2027, 1, 14)),
                ev(5, EventCategory::Academic, d(2027, 1, 14), d(2027, 1, 14)),
            ],
        );
        let mut notes = DateNotes::new();
        notes.insert(d(2027, 1, 12), "buy ticket".into());
        notes.insert(d(2027, 1, 16), "  ".into());
        let g = month_grid(
            Some(&cal),
            &notes,
            m(2027, 1),
            d(2027, 1, 12),
            d(2027, 1, 14),
        );
        let all: Vec<&DayCell> = g.weeks.iter().flatten().collect();
        let at = |date| all.iter().find(|c| c.date == date).copied().unwrap();
        assert_eq!(at(sat).swapped_to, Some(Weekday::Wed));
        assert_eq!(at(own).swapped_to, None);
        assert_eq!(at(d(2027, 1, 14)).kind, Some(DayKind::Holiday));
        assert!(at(d(2027, 1, 14)).is_selected);
        assert!(at(d(2027, 1, 12)).is_today);
        assert!(at(d(2027, 1, 12)).has_note);
        assert!(!at(d(2027, 1, 16)).has_note);
        assert_eq!(at(d(2027, 1, 20)).kind, None);
        // Three dots at most, in priority order.
        assert_eq!(
            at(d(2027, 1, 14)).markers,
            vec![
                EventCategory::Holiday,
                EventCategory::Deadline,
                EventCategory::Fest
            ]
        );
        assert_eq!(at(d(2027, 1, 13)).markers, vec![EventCategory::Holiday]);
    }

    #[test]
    fn nearest_month_prefers_today_then_closest_covered() {
        let c = cal(
            vec![
                day(d(2026, 7, 9), DayKind::Instructional, None),
                day(d(2027, 4, 23), DayKind::Instructional, None),
            ],
            vec![],
        );
        assert_eq!(nearest_month_with_data(&c, d(2026, 7, 20)), m(2026, 7));
        // Gap month: closer to the later date.
        assert_eq!(nearest_month_with_data(&c, d(2027, 3, 1)), m(2027, 4));
        // Before everything / after everything.
        assert_eq!(nearest_month_with_data(&c, d(2026, 1, 1)), m(2026, 7));
        assert_eq!(nearest_month_with_data(&c, d(2028, 1, 1)), m(2027, 4));
        // Empty calendar: stay on today's month.
        let empty = cal(vec![], vec![]);
        assert_eq!(nearest_month_with_data(&empty, d(2026, 7, 20)), m(2026, 7));
    }

    #[test]
    fn days_between_is_signed() {
        assert_eq!(days_between(d(2026, 12, 3), d(2026, 12, 7)), 4);
        assert_eq!(days_between(d(2026, 12, 7), d(2026, 12, 3)), -4);
        assert_eq!(days_between(d(2026, 12, 31), d(2027, 1, 1)), 1);
    }
}
