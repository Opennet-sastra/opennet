//! Home card derivation and its re-render schedule.

use crate::features::academic_calendar::model::AcademicCalendar;
use crate::features::mess::model::{LocalDateTime, MessCardState, MessMenu, MessPrefs};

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
    todo!()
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
    todo!()
}
