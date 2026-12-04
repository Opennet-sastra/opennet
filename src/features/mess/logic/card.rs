//! Home card derivation and its re-render schedule.

use super::meals::{
    current_or_next, day_menu, default_timings, meal_for, uses_holiday_timing, windows_for,
    MINUTES_PER_DAY,
};
use super::week::parity_on;
use crate::features::academic_calendar::model::AcademicCalendar;
use crate::features::mess::model::{
    ClockTime, LocalDateTime, MessCardState, MessCardView, MessMenu, MessPrefs,
};
use crate::features::timetable::logic::{add_days, weekday_of};

/// Minutes before a meal when the card starts counting down.
const COUNTDOWN: u16 = 60;

/// Card state from cached data. `menu = None` + `loading` -> `Loading`;
/// `menu = None` + `error` -> `Error`; `mess_name = None` -> `NoMessChosen`.
/// Otherwise `Ready` with `current_or_next`, `meal_for` and the day's
/// special. Holiday and parity lookups are built from `cal` and `prefs`.
pub fn card_state(
    now: LocalDateTime,
    mess_name: Option<&str>,
    menu: Option<&MessMenu>,
    cal: Option<&AcademicCalendar>,
    prefs: &MessPrefs,
    loading: bool,
    error: Option<&str>,
) -> MessCardState {
    let Some(name) = mess_name else {
        return MessCardState::NoMessChosen;
    };
    let Some(menu) = menu else {
        return match (loading, error) {
            (true, _) => MessCardState::Loading,
            (false, e) => MessCardState::Error(
                e.unwrap_or("The mess menu hasn't been downloaded yet.")
                    .to_string(),
            ),
        };
    };
    let pin = prefs.pin.as_ref();
    let remote = menu.anchors.as_ref();
    let (slot, phase) =
        current_or_next(now, &menu.timings, &|d| uses_holiday_timing(cal, d), &|d| {
            parity_on(d, pin, remote).0
        });
    let items = meal_for(menu, &slot)
        .map(|m| m.items.clone())
        .unwrap_or_default();
    let special =
        day_menu(menu, slot.parity, weekday_of(slot.date)).and_then(|d| d.special.clone());
    MessCardState::Ready(MessCardView {
        mess_name: name.to_string(),
        slot,
        phase,
        is_tomorrow: slot.date != now.date,
        items,
        special,
        anchor_source: parity_on(slot.date, pin, remote).1,
    })
}

/// Next instant the card text can change. Within the countdown zone
/// (serving, or <= 60 min before a start) -> the next whole minute;
/// otherwise the next zone entry, start, end or midnight, whichever is
/// first. Drives one re-armed timer, never a fixed polling interval.
pub fn next_refresh_at(
    now: LocalDateTime,
    menu: Option<&MessMenu>,
    cal: Option<&AcademicCalendar>,
) -> LocalDateTime {
    let default = default_timings();
    let timings = menu.map_or(&default, |m| &m.timings);
    let windows = windows_for(timings, uses_holiday_timing(cal, now.date));
    let t = now.time.0;
    let in_zone = windows
        .iter()
        .any(|w| w.start.0.saturating_sub(COUNTDOWN) <= t && t < w.end.0);
    let next = if in_zone {
        Some(t + 1)
    } else {
        windows
            .iter()
            .flat_map(|w| [w.start.0.saturating_sub(COUNTDOWN), w.start.0, w.end.0])
            .filter(|&x| x > t)
            .min()
    };
    match next.filter(|&x| x < MINUTES_PER_DAY) {
        Some(x) => LocalDateTime {
            date: now.date,
            time: ClockTime(x),
        },
        None => LocalDateTime {
            date: add_days(now.date, 1),
            time: ClockTime(0),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::mess::model::LocalDate;

    fn at(day: u8, h: u16, m: u16) -> LocalDateTime {
        LocalDateTime {
            date: LocalDate {
                year: 2026,
                month: 12,
                day,
            },
            time: ClockTime(h * 60 + m),
        }
    }

    #[test]
    fn refresh_schedule_from_the_doc() {
        // 2026-12-02 is a Wednesday.
        assert_eq!(next_refresh_at(at(2, 10, 0), None, None), at(2, 10, 45));
        assert_eq!(next_refresh_at(at(2, 12, 0), None, None), at(2, 12, 1));
        assert_eq!(next_refresh_at(at(2, 20, 44), None, None), at(2, 20, 45));
        assert_eq!(next_refresh_at(at(2, 21, 0), None, None), at(3, 0, 0));
        // Sunday (holiday timing): 06:00 -> 07:00, an hour before 08:00 breakfast.
        assert_eq!(next_refresh_at(at(6, 6, 0), None, None), at(6, 7, 0));
    }

    #[test]
    fn card_states_without_data() {
        let prefs = MessPrefs::default();
        let now = at(2, 9, 0);
        assert_eq!(
            card_state(now, None, None, None, &prefs, true, None),
            MessCardState::NoMessChosen
        );
        assert_eq!(
            card_state(now, Some("Boys Mess"), None, None, &prefs, true, None),
            MessCardState::Loading
        );
        assert!(matches!(
            card_state(
                now,
                Some("Boys Mess"),
                None,
                None,
                &prefs,
                false,
                Some("offline")
            ),
            MessCardState::Error(_)
        ));
    }
}
