//! Display strings for dates and distances (pure, English, no clock).

use crate::features::academic_calendar::model::{
    AgendaItem, DayEntry, DayKind, LocalDate, MonthCursor, Weekday,
};
use crate::features::timetable::logic::{weekday_of, weekday_short};

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// "January" for month 1; empty for an invalid month.
pub fn month_name(month: u8) -> &'static str {
    MONTHS
        .get(usize::from(month).wrapping_sub(1))
        .copied()
        .unwrap_or("")
}

/// "Jan" for month 1.
pub fn month_short(month: u8) -> &'static str {
    month_name(month).get(..3).unwrap_or("")
}

/// "Wednesday".
pub fn weekday_name(day: Weekday) -> &'static str {
    match day {
        Weekday::Mon => "Monday",
        Weekday::Tue => "Tuesday",
        Weekday::Wed => "Wednesday",
        Weekday::Thu => "Thursday",
        Weekday::Fri => "Friday",
        Weekday::Sat => "Saturday",
        Weekday::Sun => "Sunday",
    }
}

/// "January 2027".
pub fn month_title(cursor: MonthCursor) -> String {
    format!("{} {}", month_name(cursor.month), cursor.year)
}

/// "Thu, 14 January" (the day-detail heading).
pub fn day_title(date: LocalDate) -> String {
    format!(
        "{}, {} {}",
        weekday_short(weekday_of(date)),
        date.day,
        month_name(date.month)
    )
}

/// "25 Dec", "7–9 Dec" or "30 Jan – 3 Feb".
pub fn range_label(from: LocalDate, to: LocalDate) -> String {
    let short = |d: LocalDate| format!("{} {}", d.day, month_short(d.month));
    if from == to {
        short(from)
    } else if from.year == to.year && from.month == to.month {
        format!("{}–{} {}", from.day, to.day, month_short(to.month))
    } else {
        format!("{} – {}", short(from), short(to))
    }
}

/// Day status line: "Classes · follows Wednesday", "Holiday — Pongal",
/// "No classes — CIA I", or "No data for this date".
pub fn day_status(date: LocalDate, entry: Option<&DayEntry>) -> String {
    let Some(entry) = entry else {
        return "No data for this date".into();
    };
    let label = entry
        .label
        .as_deref()
        .map(str::trim)
        .filter(|l| !l.is_empty());
    let with_label = |base: &str| match label {
        Some(l) => format!("{base} — {l}"),
        None => base.to_string(),
    };
    match entry.kind {
        DayKind::Instructional => {
            let follows = entry.follows.unwrap_or_else(|| weekday_of(date));
            format!("Classes · follows {}", weekday_name(follows))
        }
        DayKind::Holiday => with_label("Holiday"),
        DayKind::NoClasses => with_label("No classes"),
    }
}

/// "Today", "Ongoing", "Tomorrow", "in 3 days", "Yesterday", "3 days ago".
pub fn distance_label(item: &AgendaItem) -> String {
    if item.ongoing {
        return "Ongoing".into();
    }
    match item.days_away {
        0 => "Today".into(),
        1 => "Tomorrow".into(),
        -1 => "Yesterday".into(),
        n if n > 1 => format!("in {n} days"),
        n => format!("{} days ago", -n),
    }
}

/// "just now", "5 min ago", "3 h ago", "2 d ago" (`now` and `then` in unix seconds).
pub fn ago_label(then: i64, now: i64) -> String {
    let secs = (now - then).max(0);
    match secs {
        0..=59 => "just now".into(),
        60..=3599 => format!("{} min ago", secs / 60),
        3600..=86_399 => format!("{} h ago", secs / 3600),
        _ => format!("{} d ago", secs / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::academic_calendar::model::{CalendarEvent, EventCategory, EventId};

    fn d(year: i32, month: u8, day: u8) -> LocalDate {
        LocalDate { year, month, day }
    }

    fn item(days_away: i32, ongoing: bool) -> AgendaItem {
        AgendaItem {
            event: CalendarEvent {
                id: EventId(1),
                title: "x".into(),
                category: EventCategory::Notice,
                starts_on: d(2026, 12, 4),
                ends_on: d(2026, 12, 4),
                note: None,
            },
            days_away,
            ongoing,
        }
    }

    #[test]
    fn names_and_titles() {
        assert_eq!(month_name(1), "January");
        assert_eq!(month_name(0), "");
        assert_eq!(month_name(13), "");
        assert_eq!(month_short(12), "Dec");
        assert_eq!(
            month_title(MonthCursor {
                year: 2027,
                month: 1
            }),
            "January 2027"
        );
        assert_eq!(day_title(d(2026, 12, 3)), "Thu, 3 December");
        assert_eq!(weekday_name(Weekday::Wed), "Wednesday");
    }

    #[test]
    fn day_status_lines() {
        let row = |kind, follows, label: Option<&str>| DayEntry {
            date: d(2026, 12, 3),
            kind,
            follows,
            instructional_day_no: None,
            label: label.map(Into::into),
        };
        let thu = d(2026, 12, 3);
        assert_eq!(day_status(thu, None), "No data for this date");
        assert_eq!(
            day_status(thu, Some(&row(DayKind::Instructional, None, None))),
            "Classes · follows Thursday"
        );
        assert_eq!(
            day_status(
                d(2026, 12, 5),
                Some(&row(DayKind::Instructional, Some(Weekday::Wed), None))
            ),
            "Classes · follows Wednesday"
        );
        assert_eq!(
            day_status(thu, Some(&row(DayKind::Holiday, None, Some("Pongal")))),
            "Holiday — Pongal"
        );
        assert_eq!(
            day_status(thu, Some(&row(DayKind::NoClasses, None, Some("CIA I")))),
            "No classes — CIA I"
        );
        assert_eq!(
            day_status(thu, Some(&row(DayKind::NoClasses, None, Some("  ")))),
            "No classes"
        );
    }

    #[test]
    fn ranges() {
        assert_eq!(range_label(d(2026, 12, 25), d(2026, 12, 25)), "25 Dec");
        assert_eq!(range_label(d(2026, 12, 7), d(2026, 12, 9)), "7–9 Dec");
        assert_eq!(range_label(d(2027, 1, 30), d(2027, 2, 3)), "30 Jan – 3 Feb");
    }

    #[test]
    fn distances() {
        assert_eq!(distance_label(&item(0, false)), "Today");
        assert_eq!(distance_label(&item(0, true)), "Ongoing");
        assert_eq!(distance_label(&item(1, false)), "Tomorrow");
        assert_eq!(distance_label(&item(4, false)), "in 4 days");
        assert_eq!(distance_label(&item(-1, false)), "Yesterday");
        assert_eq!(distance_label(&item(-9, false)), "9 days ago");
    }

    #[test]
    fn ages() {
        assert_eq!(ago_label(100, 130), "just now");
        assert_eq!(ago_label(0, 300), "5 min ago");
        assert_eq!(ago_label(0, 7200), "2 h ago");
        assert_eq!(ago_label(0, 2 * 86_400 + 5), "2 d ago");
        assert_eq!(ago_label(500, 100), "just now");
    }
}
