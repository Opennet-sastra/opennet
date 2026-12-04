//! Agenda list, filters, search and the home "upcoming" summary.

use crate::features::academic_calendar::model::{
    AcademicCalendar, AgendaItem, CalendarEvent, CalendarFilter, EventCategory, LocalDate,
    MonthCursor, UpcomingSummary,
};
use crate::features::timetable::logic::add_days;

use super::month::{days_between, days_in_month};
use super::parse::parse_date;
use super::query::{events_between, semester_for, working_days_between};

/// True when an event belongs under `filter` (`All` matches everything).
pub fn matches_filter(event: &CalendarEvent, filter: CalendarFilter) -> bool {
    match filter {
        CalendarFilter::All => true,
        CalendarFilter::Holidays => event.category == EventCategory::Holiday,
        CalendarFilter::Fests => event.category == EventCategory::Fest,
        CalendarFilter::Deadlines => event.category == EventCategory::Deadline,
    }
}

fn item(event: &CalendarEvent, today: LocalDate) -> AgendaItem {
    let ongoing = event.starts_on < today && event.ends_on >= today;
    let away = days_between(today, event.starts_on);
    AgendaItem {
        event: event.clone(),
        // An event already running counts as "today", not as past.
        days_away: if ongoing { 0 } else { away },
        ongoing,
    }
}

/// Agenda rows for one month under `filter`, sorted by start date, with
/// `days_away` relative to `today`.
pub fn agenda(
    cal: &AcademicCalendar,
    month: MonthCursor,
    filter: CalendarFilter,
    today: LocalDate,
) -> Vec<AgendaItem> {
    let first = LocalDate {
        year: month.year,
        month: month.month,
        day: 1,
    };
    let last = LocalDate {
        day: days_in_month(month),
        ..first
    };
    events_between(cal, first, last)
        .into_iter()
        .filter(|e| matches_filter(e, filter))
        .map(|e| item(e, today))
        .collect()
}

const MONTH_NAMES: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

/// A date query: a full ISO date, a day number, or day + month name in
/// either order ("14 jan", "january 14").
enum DateQuery {
    Exact(LocalDate),
    Day(u8),
    DayMonth(u8, u8),
}

fn month_from_name(word: &str) -> Option<u8> {
    if word.len() < 3 {
        return None;
    }
    let index = MONTH_NAMES.iter().position(|m| m.starts_with(word))?;
    u8::try_from(index + 1).ok()
}

fn parse_day(word: &str) -> Option<u8> {
    let day: u8 = word.parse().ok()?;
    (1..=31).contains(&day).then_some(day)
}

fn date_query(query: &str) -> Option<DateQuery> {
    if let Ok(date) = parse_date(query) {
        return Some(DateQuery::Exact(date));
    }
    let words: Vec<&str> = query.split_whitespace().collect();
    match words.as_slice() {
        [one] => parse_day(one).map(DateQuery::Day),
        [a, b] => match (
            parse_day(a),
            month_from_name(b),
            month_from_name(a),
            parse_day(b),
        ) {
            (Some(day), Some(month), _, _) | (_, _, Some(month), Some(day)) => {
                Some(DateQuery::DayMonth(day, month))
            }
            _ => None,
        },
        _ => None,
    }
}

/// True when some date in the event's window satisfies the date query.
fn covers(event: &CalendarEvent, query: &DateQuery) -> bool {
    match query {
        DateQuery::Exact(date) => event.starts_on <= *date && *date <= event.ends_on,
        DateQuery::Day(_) | DateQuery::DayMonth(..) => {
            let span = days_between(event.starts_on, event.ends_on).clamp(0, 400);
            (0..=span)
                .map(|n| add_days(event.starts_on, n))
                .any(|d| match query {
                    DateQuery::Day(day) => d.day == *day,
                    DateQuery::DayMonth(day, month) => d.day == *day && d.month == *month,
                    DateQuery::Exact(_) => false,
                })
        }
    }
}

/// Case-insensitive search over titles and notes across the whole track,
/// plus date queries ("14", "14 Jan", "2027-01-14"). Empty query -> every
/// upcoming event. Upcoming first, then past (most recent first).
pub fn search(cal: &AcademicCalendar, query: &str, today: LocalDate) -> Vec<AgendaItem> {
    let needle = query.trim().to_lowercase();
    let dates = date_query(&needle);
    let matches = |e: &CalendarEvent| {
        needle.is_empty()
            || e.title.to_lowercase().contains(&needle)
            || e.note
                .as_ref()
                .is_some_and(|n| n.to_lowercase().contains(&needle))
            || dates.as_ref().is_some_and(|q| covers(e, q))
    };
    let (mut upcoming, mut past): (Vec<&CalendarEvent>, Vec<&CalendarEvent>) = cal
        .events
        .iter()
        .filter(|e| matches(e))
        .partition(|e| e.ends_on >= today);
    // `events` is already sorted by start; upcoming keeps that order, past
    // reads most recent first.
    past.reverse();
    // A past-first empty query lists nothing; the empty query is "what's next".
    if needle.is_empty() {
        past.clear();
    }
    upcoming.extend(past);
    upcoming.into_iter().map(|e| item(e, today)).collect()
}

/// Next holiday, next `limit` events from today onward, and
/// instructional days left in the current semester.
pub fn upcoming_summary(cal: &AcademicCalendar, today: LocalDate, limit: usize) -> UpcomingSummary {
    let upcoming = || cal.events.iter().filter(|e| e.ends_on >= today);
    let working_days_left = semester_for(cal, today)
        .filter(|s| s.instruction.start <= today)
        .map(|s| working_days_between(cal, today, s.instruction.end));
    UpcomingSummary {
        next_holiday: upcoming()
            .find(|e| e.category == EventCategory::Holiday)
            .map(|e| item(e, today)),
        next: upcoming().take(limit).map(|e| item(e, today)).collect(),
        working_days_left,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::academic_calendar::model::{
        CalendarTrack, Campus, EventId, Revision, Semester, SemesterBounds, Term, TrackId,
    };
    use std::collections::BTreeMap;

    fn d(year: i32, month: u8, day: u8) -> LocalDate {
        LocalDate { year, month, day }
    }

    fn ev(id: i64, title: &str, cat: EventCategory, a: LocalDate, b: LocalDate) -> CalendarEvent {
        CalendarEvent {
            id: EventId(id),
            title: title.into(),
            category: cat,
            starts_on: a,
            ends_on: b,
            note: None,
        }
    }

    fn cal() -> AcademicCalendar {
        let mut pongal = ev(
            3,
            "Pongal",
            EventCategory::Holiday,
            d(2027, 1, 14),
            d(2027, 1, 17),
        );
        pongal.note = Some("Hostel closes early".into());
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
            days: BTreeMap::new(),
            events: vec![
                ev(
                    1,
                    "Diwali",
                    EventCategory::Holiday,
                    d(2026, 11, 8),
                    d(2026, 11, 8),
                ),
                ev(
                    2,
                    "Fee last date",
                    EventCategory::Deadline,
                    d(2026, 12, 20),
                    d(2026, 12, 20),
                ),
                pongal,
                ev(
                    4,
                    "Kuruksastra",
                    EventCategory::Fest,
                    d(2027, 2, 2),
                    d(2027, 2, 2),
                ),
            ],
            semesters: days_placeholder(),
        }
    }

    fn days_placeholder() -> Vec<Semester> {
        vec![Semester {
            academic_year: "2026-27".into(),
            term: Term::Odd,
            instruction: SemesterBounds {
                start: d(2026, 7, 9),
                end: d(2026, 12, 18),
            },
        }]
    }

    #[test]
    fn filter_matches_categories() {
        let c = cal();
        assert!(matches_filter(&c.events[0], CalendarFilter::All));
        assert!(matches_filter(&c.events[0], CalendarFilter::Holidays));
        assert!(!matches_filter(&c.events[0], CalendarFilter::Fests));
        assert!(matches_filter(&c.events[1], CalendarFilter::Deadlines));
        assert!(matches_filter(&c.events[3], CalendarFilter::Fests));
    }

    #[test]
    fn agenda_lists_a_month_with_distances() {
        let c = cal();
        let today = d(2027, 1, 15);
        let rows = agenda(
            &c,
            MonthCursor {
                year: 2027,
                month: 1,
            },
            CalendarFilter::All,
            today,
        );
        assert_eq!(rows.len(), 1);
        assert!(rows[0].ongoing);
        assert_eq!(rows[0].days_away, 0);
        let rows = agenda(
            &c,
            MonthCursor {
                year: 2027,
                month: 2,
            },
            CalendarFilter::All,
            today,
        );
        assert_eq!(rows[0].days_away, 18);
        assert!(!rows[0].ongoing);
        let rows = agenda(
            &c,
            MonthCursor {
                year: 2026,
                month: 11,
            },
            CalendarFilter::All,
            today,
        );
        assert!(rows[0].days_away < 0);
        assert!(agenda(
            &c,
            MonthCursor {
                year: 2027,
                month: 2
            },
            CalendarFilter::Holidays,
            today
        )
        .is_empty());
    }

    #[test]
    fn a_window_that_crosses_months_shows_in_both() {
        let mut c = cal();
        c.events.push(ev(
            9,
            "Long break",
            EventCategory::Notice,
            d(2027, 1, 30),
            d(2027, 2, 3),
        ));
        c.events.sort_by_key(|e| (e.starts_on, e.id));
        let jan = agenda(
            &c,
            MonthCursor {
                year: 2027,
                month: 1,
            },
            CalendarFilter::All,
            d(2027, 1, 1),
        );
        let feb = agenda(
            &c,
            MonthCursor {
                year: 2027,
                month: 2,
            },
            CalendarFilter::All,
            d(2027, 1, 1),
        );
        assert!(jan.iter().any(|i| i.event.id.0 == 9));
        assert!(feb.iter().any(|i| i.event.id.0 == 9));
    }

    #[test]
    fn search_is_case_insensitive_over_titles_and_notes() {
        let c = cal();
        let today = d(2026, 12, 4);
        let ids = |q: &str| {
            search(&c, q, today)
                .iter()
                .map(|i| i.event.id.0)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids("PONGAL"), vec![3]);
        assert_eq!(ids("hostel"), vec![3]);
        assert_eq!(ids("  fee "), vec![2]);
        assert!(ids("zzz").is_empty());
    }

    #[test]
    fn search_understands_dates() {
        let c = cal();
        let today = d(2026, 12, 4);
        let ids = |q: &str| {
            search(&c, q, today)
                .iter()
                .map(|i| i.event.id.0)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids("2027-01-14"), vec![3]);
        // The middle of a multi-day window matches too.
        assert_eq!(ids("2027-01-16"), vec![3]);
        assert!(ids("2027-01-18").is_empty());
        assert_eq!(ids("14"), vec![3]);
        assert_eq!(ids("15"), vec![3]);
        assert_eq!(ids("14 Jan"), vec![3]);
        assert_eq!(ids("jan 15"), vec![3]);
        assert!(ids("14 feb").is_empty());
        assert_eq!(ids("8 nov"), vec![1]);
    }

    #[test]
    fn search_puts_upcoming_before_past() {
        let c = cal();
        let today = d(2026, 12, 4);
        // "a" matches every title; Diwali (past) must come last.
        let rows = search(&c, "a", today);
        let ids: Vec<i64> = rows.iter().map(|i| i.event.id.0).collect();
        assert_eq!(ids.last(), Some(&1));
        assert_eq!(ids.first(), Some(&2));
        // Past events read most recent first.
        let later = d(2027, 3, 1);
        let rows = search(&c, "a", later);
        let ids: Vec<i64> = rows.iter().map(|i| i.event.id.0).collect();
        assert_eq!(ids, vec![4, 3, 2, 1]);
    }

    #[test]
    fn empty_query_lists_only_upcoming_events() {
        let c = cal();
        let rows = search(&c, "  ", d(2026, 12, 4));
        let ids: Vec<i64> = rows.iter().map(|i| i.event.id.0).collect();
        assert_eq!(ids, vec![2, 3, 4]);
    }

    #[test]
    fn upcoming_summary_finds_holiday_events_and_days_left() {
        let c = cal();
        let s = upcoming_summary(&c, d(2026, 12, 4), 2);
        assert_eq!(s.next_holiday.as_ref().map(|i| i.event.id.0), Some(3));
        assert_eq!(s.next.len(), 2);
        assert_eq!(s.next[0].event.id.0, 2);
        // No day rows in this fixture, so no instructional days are counted.
        assert_eq!(s.working_days_left, Some(0));
        // Outside a semester: nothing to count.
        assert_eq!(
            upcoming_summary(&c, d(2027, 1, 20), 3).working_days_left,
            None
        );
    }
}
