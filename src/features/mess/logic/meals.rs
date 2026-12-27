//! Meal windows and "what is being served now / next".

use crate::features::academic_calendar::logic::query::is_holiday;
use crate::features::academic_calendar::model::AcademicCalendar;
use crate::features::mess::model::{
    ClockTime, DayMenu, LocalDate, LocalDateTime, Meal, MealKind, MealPhase, MealSlot, MealTimings,
    MealWindow, MessMenu, WeekParity, Weekday,
};
use crate::features::timetable::logic::{add_days, weekday_of};

pub(super) const MINUTES_PER_DAY: u16 = 24 * 60;

/// "7:00" plus whether it is PM.
fn h12(t: ClockTime) -> (String, bool) {
    let (h, m) = (t.0 / 60, t.0 % 60);
    let shown = match h % 12 {
        0 => 12,
        x => x,
    };
    (format!("{shown}:{m:02}"), h >= 12)
}

impl MealKind {
    /// "Breakfast", "Lunch", ...
    pub fn label(self) -> &'static str {
        match self {
            Self::Breakfast => "Breakfast",
            Self::Lunch => "Lunch",
            Self::Snacks => "Snacks",
            Self::Dinner => "Dinner",
        }
    }
}

/// Per user spec, same for every mess and weekday:
/// regular B 07:00-08:45, L 11:45-14:00, S 17:30-18:30, D 19:15-20:45;
/// holiday identical except B 08:00-10:00.
pub fn default_timings() -> MealTimings {
    let w = |kind, (sh, sm): (u16, u16), (eh, em): (u16, u16)| MealWindow {
        kind,
        start: ClockTime(sh * 60 + sm),
        end: ClockTime(eh * 60 + em),
    };
    let rest = [
        w(MealKind::Lunch, (11, 45), (14, 0)),
        w(MealKind::Snacks, (17, 30), (18, 30)),
        w(MealKind::Dinner, (19, 15), (20, 45)),
    ];
    let mut regular = vec![w(MealKind::Breakfast, (7, 0), (8, 45))];
    regular.extend(rest);
    let mut holiday = vec![w(MealKind::Breakfast, (8, 0), (10, 0))];
    holiday.extend(rest);
    MealTimings { regular, holiday }
}

/// Holiday timings apply on Sunday or on a published holiday
/// (`academic_calendar::logic::is_holiday`). Unknown calendar = regular.
pub fn uses_holiday_timing(cal: Option<&AcademicCalendar>, date: LocalDate) -> bool {
    weekday_of(date) == Weekday::Sun || cal.is_some_and(|c| is_holiday(c, date))
}

/// The window list to use for a day.
pub fn windows_for(timings: &MealTimings, holiday: bool) -> &[MealWindow] {
    if holiday {
        &timings.holiday
    } else {
        &timings.regular
    }
}

/// Current-or-next meal at `now`. Inside `[start, end)` -> `Serving`;
/// before a start -> `Upcoming`; after the last window -> tomorrow's first
/// window (tomorrow's holiday flag and parity). Never returns "nothing".
/// Minutes are rounded up so "0 min left" is never shown.
pub fn current_or_next(
    now: LocalDateTime,
    timings: &MealTimings,
    is_holiday: &dyn Fn(LocalDate) -> bool,
    parity: &dyn Fn(LocalDate) -> WeekParity,
) -> (MealSlot, MealPhase) {
    let slot = |date: LocalDate, window: MealWindow, holiday: bool| MealSlot {
        date,
        window,
        parity: parity(date),
        holiday_timing: holiday,
    };
    let t = now.time;
    let holiday = is_holiday(now.date);
    for w in windows_for(timings, holiday) {
        if t < w.start {
            let until = minutes_between(t, w.start);
            return (
                slot(now.date, *w, holiday),
                MealPhase::Upcoming {
                    minutes_until: until,
                },
            );
        }
        if t < w.end {
            let left = minutes_between(t, w.end).max(1);
            return (
                slot(now.date, *w, holiday),
                MealPhase::Serving { minutes_left: left },
            );
        }
    }
    // After the last meal: tomorrow's first window, with tomorrow's timing set.
    let tomorrow = add_days(now.date, 1);
    let tomorrow_holiday = is_holiday(tomorrow);
    let first = windows_for(timings, tomorrow_holiday)
        .first()
        .copied()
        .unwrap_or(MealWindow {
            kind: MealKind::Breakfast,
            start: ClockTime(7 * 60),
            end: ClockTime(8 * 60 + 45),
        });
    let until = (MINUTES_PER_DAY - t.0.min(MINUTES_PER_DAY)) + first.start.0;
    (
        slot(tomorrow, first, tomorrow_holiday),
        MealPhase::Upcoming {
            minutes_until: until,
        },
    )
}

/// Menu of one weekday in the given week.
pub fn day_menu(menu: &MessMenu, parity: WeekParity, weekday: Weekday) -> Option<&DayMenu> {
    let week = match parity {
        WeekParity::Odd => &menu.odd,
        WeekParity::Even => &menu.even,
    };
    week.iter().find(|d| d.weekday == weekday)
}

/// The meal served in `slot` (right parity, weekday of `slot.date`, kind).
pub fn meal_for<'a>(menu: &'a MessMenu, slot: &MealSlot) -> Option<&'a Meal> {
    day_menu(menu, slot.parity, weekday_of(slot.date))?
        .meals
        .iter()
        .find(|m| m.kind == slot.window.kind)
}

/// "7:00 – 8:45 AM" (single meridiem when both ends share it).
pub fn format_window(window: &MealWindow) -> String {
    let (s, s_pm) = h12(window.start);
    let (e, e_pm) = h12(window.end);
    let mer = |pm: bool| if pm { "PM" } else { "AM" };
    if s_pm == e_pm {
        format!("{s} \u{2013} {e} {}", mer(e_pm))
    } else {
        format!("{s} {} \u{2013} {e} {}", mer(s_pm), mer(e_pm))
    }
}

/// "4:30 PM": when the meal starts.
pub fn format_start(window: &MealWindow) -> String {
    let (start, pm) = h12(window.start);
    format!("{start} {}", if pm { "PM" } else { "AM" })
}

/// "45 min", "1 h", "1 h 05 min".
pub fn format_minutes(minutes: u16) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m:02} min"),
    }
}

/// Minutes from `a` to `b` on the same day (saturating at 0).
pub(super) fn minutes_between(a: ClockTime, b: ClockTime) -> u16 {
    b.0.saturating_sub(a.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::mess::model::MealKind::{Breakfast, Dinner, Lunch};

    fn d(y: i32, m: u8, day: u8) -> LocalDate {
        LocalDate {
            year: y,
            month: m,
            day,
        }
    }

    // 2026-12-02 is a Wednesday (regular), 2026-12-05 a Saturday.
    fn at(date: LocalDate, h: u16, m: u16) -> LocalDateTime {
        LocalDateTime {
            date,
            time: ClockTime(h * 60 + m),
        }
    }

    fn run(now: LocalDateTime, holiday: &dyn Fn(LocalDate) -> bool) -> (MealSlot, MealPhase) {
        current_or_next(now, &default_timings(), holiday, &|_| WeekParity::Even)
    }

    fn sunday_only(d: LocalDate) -> bool {
        weekday_of(d) == Weekday::Sun
    }

    #[test]
    fn current_or_next_table_from_the_doc() {
        use MealPhase::{Serving, Upcoming};
        let wed = d(2026, 12, 2);
        let check = |h, m, kind, phase, date| {
            let (slot, got) = run(at(wed, h, m), &sunday_only);
            assert_eq!(
                (slot.window.kind, got, slot.date),
                (kind, phase, date),
                "{h}:{m}"
            );
        };
        check(6, 30, Breakfast, Upcoming { minutes_until: 30 }, wed);
        check(7, 0, Breakfast, Serving { minutes_left: 105 }, wed);
        check(8, 44, Breakfast, Serving { minutes_left: 1 }, wed);
        check(8, 45, Lunch, Upcoming { minutes_until: 180 }, wed);
        check(10, 0, Lunch, Upcoming { minutes_until: 105 }, wed);
        check(13, 59, Lunch, Serving { minutes_left: 1 }, wed);
        check(18, 30, Dinner, Upcoming { minutes_until: 45 }, wed);
        check(
            20,
            45,
            Breakfast,
            Upcoming { minutes_until: 615 },
            d(2026, 12, 3),
        );
        check(
            23,
            59,
            Breakfast,
            Upcoming { minutes_until: 421 },
            d(2026, 12, 3),
        );
        check(0, 0, Breakfast, Upcoming { minutes_until: 420 }, wed);
        // Saturday night: Sunday breakfast at 08:00.
        let (slot, phase) = run(at(d(2026, 12, 5), 21, 0), &sunday_only);
        assert_eq!(slot.date, d(2026, 12, 6));
        assert!(slot.holiday_timing);
        assert_eq!(phase, Upcoming { minutes_until: 660 });
        // Holiday breakfast window.
        let (_, phase) = run(at(wed, 7, 30), &|_| true);
        assert_eq!(phase, Upcoming { minutes_until: 30 });
        let (_, phase) = run(at(wed, 9, 59), &|_| true);
        assert_eq!(phase, Serving { minutes_left: 1 });
    }

    #[test]
    fn formatting() {
        let t = default_timings();
        assert_eq!(format_window(&t.regular[0]), "7:00 \u{2013} 8:45 AM");
        assert_eq!(format_window(&t.regular[1]), "11:45 AM \u{2013} 2:00 PM");
        assert_eq!(format_start(&t.regular[0]), "7:00 AM");
        assert_eq!(format_start(&t.regular[1]), "11:45 AM");
        assert_eq!(format_minutes(5), "5 min");
        assert_eq!(format_minutes(60), "1 h");
        assert_eq!(format_minutes(65), "1 h 05 min");
    }
}
