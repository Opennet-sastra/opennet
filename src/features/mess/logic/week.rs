//! Odd/even week rotation. Per user spec the mess week is Monday..Sunday
//! (IST) and the parity flips every week, forever, counted from an anchor.
//! No week-of-year numbers, no time of day, no holiday/vacation shifts.
//! "Flips after Sunday dinner" falls out naturally: after dinner the next
//! meal is Monday's, and parity is taken from the meal's date.

use crate::features::mess::model::{
    AnchorSource, LocalDate, RemoteAnchors, UserPin, WeekAnchor, WeekParity,
};

/// Days since 1970-01-01 (proleptic Gregorian, civil-from-days algorithm).
/// Basis for all week maths; total over every valid `LocalDate`.
pub fn day_number(date: LocalDate) -> i64 {
    todo!()
}

/// Monday of the mess week containing `date` (Sunday -> the Monday six
/// days earlier, unlike `timetable::logic::teaching_week_start`).
pub fn mess_week_monday(date: LocalDate) -> LocalDate {
    todo!()
}

/// The seven dates Mon..Sun of the mess week containing `date`.
pub fn week_dates(date: LocalDate) -> [LocalDate; 7] {
    todo!()
}

/// Signed whole weeks from the week of `from` to the week of `to`
/// (`(day_number(monday(to)) - day_number(monday(from))) / 7`, exact).
pub fn weeks_between(from: LocalDate, to: LocalDate) -> i64 {
    todo!()
}

/// Parity of the week containing `date`: `anchor.parity`, flipped when
/// `weeks_between(anchor.monday, date)` is odd (`rem_euclid(2)`, so dates
/// before the anchor work too).
pub fn week_parity(date: LocalDate, anchor: WeekAnchor) -> WeekParity {
    todo!()
}

/// Among several anchors, the one governing `date`: the latest whose week
/// starts on or before `date`'s week; if all are later, the earliest.
pub fn governing_anchor(anchors: &[WeekAnchor], date: LocalDate) -> Option<WeekAnchor> {
    todo!()
}

/// Built-in fallback when nothing else is known: Monday 2026-11-30 = Even.
/// Must be confirmed against the real mess before release (see doc).
pub fn builtin_anchor() -> WeekAnchor {
    todo!()
}

/// Effective anchor for `date`. A user pin wins only if it was set on or
/// after `remote.published_on`; otherwise the governing remote anchor;
/// otherwise `builtin_anchor()`.
pub fn effective_anchor(
    pin: Option<&UserPin>,
    remote: Option<&RemoteAnchors>,
    date: LocalDate,
) -> (WeekAnchor, AnchorSource) {
    todo!()
}

/// Shorthand: `week_parity(date, effective_anchor(..).0)` plus the source.
pub fn parity_on(
    date: LocalDate,
    pin: Option<&UserPin>,
    remote: Option<&RemoteAnchors>,
) -> (WeekParity, AnchorSource) {
    todo!()
}

/// Pin "the week containing `week_of` is `parity`", stamped `today`.
/// `week_of` is the week the user is looking at, not necessarily today.
pub fn pin_for(week_of: LocalDate, parity: WeekParity, today: LocalDate) -> UserPin {
    todo!()
}
