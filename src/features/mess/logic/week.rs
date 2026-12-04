//! Odd/even week rotation. Per user spec the mess week is Monday..Sunday
//! (IST) and the parity flips every week, forever, counted from an anchor.
//! No week-of-year numbers, no time of day, no holiday/vacation shifts.
//! "Flips after Sunday dinner" falls out naturally: after dinner the next
//! meal is Monday's, and parity is taken from the meal's date.

use crate::features::mess::model::{
    AnchorSource, LocalDate, RemoteAnchors, UserPin, WeekAnchor, WeekParity,
};
use crate::features::timetable::logic::add_days;

impl WeekParity {
    /// The other week.
    pub fn flip(self) -> Self {
        match self {
            Self::Odd => Self::Even,
            Self::Even => Self::Odd,
        }
    }

    /// "Odd week" / "Even week".
    pub fn label(self) -> &'static str {
        match self {
            Self::Odd => "Odd week",
            Self::Even => "Even week",
        }
    }
}

/// Days since 1970-01-01 (proleptic Gregorian, civil-from-days algorithm).
/// Basis for all week maths; total over every valid `LocalDate`.
pub fn day_number(date: LocalDate) -> i64 {
    // Howard Hinnant's days_from_civil.
    let (m, d) = (i64::from(date.month), i64::from(date.day));
    let y = i64::from(date.year) - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Monday of the mess week containing `date` (Sunday -> the Monday six
/// days earlier, unlike `timetable::logic::teaching_week_start`).
pub fn mess_week_monday(date: LocalDate) -> LocalDate {
    // 1970-01-01 was a Thursday: (n + 3) mod 7 is days since Monday.
    let since_monday = (day_number(date) + 3).rem_euclid(7);
    add_days(date, -(since_monday as i32))
}

/// The seven dates Mon..Sun of the mess week containing `date`.
pub fn week_dates(date: LocalDate) -> [LocalDate; 7] {
    let monday = mess_week_monday(date);
    std::array::from_fn(|i| add_days(monday, i as i32))
}

/// Signed whole weeks from the week of `from` to the week of `to`
/// (`(day_number(monday(to)) - day_number(monday(from))) / 7`, exact).
pub fn weeks_between(from: LocalDate, to: LocalDate) -> i64 {
    (day_number(mess_week_monday(to)) - day_number(mess_week_monday(from))) / 7
}

/// Parity of the week containing `date`: `anchor.parity`, flipped when
/// `weeks_between(anchor.monday, date)` is odd (`rem_euclid(2)`, so dates
/// before the anchor work too).
pub fn week_parity(date: LocalDate, anchor: WeekAnchor) -> WeekParity {
    if weeks_between(anchor.monday, date).rem_euclid(2) == 0 {
        anchor.parity
    } else {
        anchor.parity.flip()
    }
}

/// Among several anchors, the one governing `date`: the latest whose week
/// starts on or before `date`'s week; if all are later, the earliest.
pub fn governing_anchor(anchors: &[WeekAnchor], date: LocalDate) -> Option<WeekAnchor> {
    let week = mess_week_monday(date);
    anchors
        .iter()
        .filter(|a| a.monday <= week)
        .max_by_key(|a| a.monday)
        .or_else(|| anchors.iter().min_by_key(|a| a.monday))
        .copied()
}

/// Built-in fallback when nothing else is known: Monday 2026-11-30 = Even.
/// Must be confirmed against the real mess before release (see doc).
pub fn builtin_anchor() -> WeekAnchor {
    WeekAnchor {
        monday: LocalDate {
            year: 2026,
            month: 11,
            day: 30,
        },
        parity: WeekParity::Even,
    }
}

/// Effective anchor for `date`. A user pin wins only if it was set on or
/// after `remote.published_on`; otherwise the governing remote anchor;
/// otherwise `builtin_anchor()`.
pub fn effective_anchor(
    pin: Option<&UserPin>,
    remote: Option<&RemoteAnchors>,
    date: LocalDate,
) -> (WeekAnchor, AnchorSource) {
    let remote_anchor = remote.and_then(|r| governing_anchor(&r.anchors, date));
    if let Some(pin) = pin {
        let pin_is_newer = match (remote, remote_anchor) {
            (Some(r), Some(_)) => pin.set_on >= r.published_on,
            _ => true,
        };
        if pin_is_newer {
            return (pin.anchor, AnchorSource::UserPin);
        }
    }
    match remote_anchor {
        Some(a) => (a, AnchorSource::Remote),
        None => (builtin_anchor(), AnchorSource::BuiltIn),
    }
}

/// Shorthand: `week_parity(date, effective_anchor(..).0)` plus the source.
pub fn parity_on(
    date: LocalDate,
    pin: Option<&UserPin>,
    remote: Option<&RemoteAnchors>,
) -> (WeekParity, AnchorSource) {
    let (anchor, source) = effective_anchor(pin, remote, date);
    (week_parity(date, anchor), source)
}

/// Pin "the week containing `week_of` is `parity`", stamped `today`.
/// `week_of` is the week the user is looking at, not necessarily today.
pub fn pin_for(week_of: LocalDate, parity: WeekParity, today: LocalDate) -> UserPin {
    UserPin {
        anchor: WeekAnchor {
            monday: mess_week_monday(week_of),
            parity,
        },
        set_on: today,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn d(y: i32, m: u8, day: u8) -> LocalDate {
        LocalDate {
            year: y,
            month: m,
            day,
        }
    }

    #[test]
    fn day_numbers_and_week_mondays() {
        assert_eq!(day_number(d(1970, 1, 1)), 0);
        assert_eq!(day_number(d(2026, 11, 30)), 20_787);
        assert_eq!(mess_week_monday(d(2026, 12, 6)), d(2026, 11, 30));
        assert_eq!(mess_week_monday(d(2026, 11, 30)), d(2026, 11, 30));
        assert_eq!(mess_week_monday(d(2027, 1, 1)), d(2026, 12, 28));
        assert_eq!(mess_week_monday(d(2023, 1, 1)), d(2022, 12, 26));
        assert_eq!(weeks_between(d(2026, 11, 30), d(2026, 11, 23)), -1);
        assert_eq!(weeks_between(d(2026, 12, 2), d(2026, 12, 2)), 0);
        assert_eq!(weeks_between(d(2028, 2, 21), d(2028, 3, 6)), 2);
        assert_eq!(week_dates(d(2026, 12, 3))[6], d(2026, 12, 6));
    }

    #[test]
    fn parity_table_from_the_doc() {
        use WeekParity::{Even, Odd};
        let a = builtin_anchor();
        let table = [
            (d(2026, 11, 23), Odd),
            (d(2026, 11, 29), Odd),
            (d(2026, 11, 30), Even),
            (d(2026, 12, 6), Even),
            (d(2026, 12, 7), Odd),
            (d(2026, 12, 31), Even),
            (d(2027, 1, 3), Even),
            (d(2027, 1, 4), Odd),
            (d(2028, 2, 28), Odd),
            (d(2028, 2, 29), Odd),
            (d(2028, 3, 6), Even),
            (d(2028, 12, 31), Even),
            (d(2029, 1, 1), Odd),
            (d(2022, 12, 31), Odd),
            (d(2023, 1, 1), Odd),
            (d(2023, 1, 2), Even),
            (d(2099, 12, 31), Odd),
        ];
        for (date, want) in table {
            assert_eq!(week_parity(date, a), want, "{date:?}");
        }
    }

    #[test]
    fn parity_flips_every_seven_days_and_holds_within_a_week() {
        let a = builtin_anchor();
        let mut date = d(2025, 12, 20);
        for _ in 0..800 {
            assert_eq!(
                week_parity(add_days(date, 7), a),
                week_parity(date, a).flip()
            );
            for other in week_dates(date) {
                assert_eq!(week_parity(other, a), week_parity(date, a));
            }
            date = add_days(date, 1);
        }
    }

    #[test]
    fn anchors_and_pins() {
        use WeekParity::{Even, Odd};
        let anchors = [
            WeekAnchor {
                monday: d(2026, 7, 6),
                parity: Odd,
            },
            WeekAnchor {
                monday: d(2027, 1, 4),
                parity: Odd,
            },
        ];
        assert_eq!(
            governing_anchor(&anchors, d(2026, 12, 31)),
            Some(anchors[0])
        );
        assert_eq!(week_parity(d(2026, 12, 31), anchors[0]), Even);
        assert_eq!(governing_anchor(&anchors, d(2027, 1, 5)), Some(anchors[1]));
        assert_eq!(governing_anchor(&anchors, d(2020, 1, 1)), Some(anchors[0]));
        assert_eq!(governing_anchor(&[], d(2020, 1, 1)), None);

        let remote = |published_on| RemoteAnchors {
            anchors: anchors.to_vec(),
            published_on,
        };
        let pin = pin_for(d(2026, 12, 6), Odd, d(2026, 12, 2));
        assert_eq!(pin.anchor.monday, d(2026, 11, 30));
        let today = d(2026, 12, 3);
        assert_eq!(
            effective_anchor(Some(&pin), Some(&remote(d(2026, 12, 1))), today).1,
            AnchorSource::UserPin
        );
        assert_eq!(
            effective_anchor(Some(&pin), Some(&remote(d(2026, 12, 3))), today).1,
            AnchorSource::Remote
        );
        assert_eq!(effective_anchor(None, None, today).1, AnchorSource::BuiltIn);
    }
}
