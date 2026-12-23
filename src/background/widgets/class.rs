//! The current and next class card, from the day the Timetable screen shows.
//! Pure: today's resolved schedule and the clock are parameters.

use super::long_date;
use crate::features::timetable::{
    logic::{add_days, format_clock, weekday_of, weekday_short, SATURDAY_HOLIDAY},
    model::{
        ClockTime, DayOrder, DaySchedule, LocalDate, LocalDateTime, NoClassReason, ResolvedSlot,
        SlotKind, UpcomingClass,
    },
};

/// The last bell. Finishing before it reads as finishing early.
const LAST_BELL: ClockTime = ClockTime(17 * 60 + 15);

/// Display strings only. The card carries no course codes, faculty or notes.
#[derive(Debug, PartialEq, serde::Serialize)]
pub struct ClassCard {
    /// "Thursday, 3 Dec".
    pub header: String,
    /// The class, or what the day is when there is none.
    pub title: String,
    /// Beside the clock icon.
    pub time: String,
    /// Beside the pin icon; empty when the class has no room.
    pub venue: String,
    /// Empty when nothing follows.
    pub next: String,
    /// `accent`, `quiet` or `plain`: picks the title colour in the launcher.
    pub tone: &'static str,
}

/// "9:45 AM - 10:45 AM", using the slot's own times so labels and
/// transitions can never disagree.
fn range(slot: &ResolvedSlot) -> String {
    format!(
        "{} - {}",
        format_clock(slot.period.start),
        format_clock(slot.period.end)
    )
}

fn name(slot: &ResolvedSlot) -> &str {
    match &slot.kind {
        SlotKind::Class(c) => c.course.name.as_str(),
        _ => "",
    }
}

fn room(slot: &ResolvedSlot) -> &str {
    match &slot.kind {
        SlotKind::Class(c) => c.room.as_deref().unwrap_or_default().trim(),
        _ => "",
    }
}

fn following(slot: &ResolvedSlot) -> String {
    format!("Next: {} @ {}", name(slot), format_clock(slot.period.start))
}

fn upcoming_line(next: Option<&UpcomingClass>, today: LocalDate) -> String {
    let Some(up) = next else {
        return String::new();
    };
    let when = if up.date == add_days(today, 1) {
        "Tomorrow"
    } else {
        weekday_short(weekday_of(up.date))
    };
    format!(
        "Next: {} @ {when} {}",
        name(&up.slot),
        format_clock(up.slot.period.start)
    )
}

/// Title, two lines and tone for a day without classes.
fn day_off(order: &DayOrder) -> (String, &'static str, &'static str, &'static str) {
    let off = |title: String| (title, "Day Off", "No classes scheduled", "plain");
    match order {
        DayOrder::NoClasses(NoClassReason::Sunday) => off("Happy Sunday! 😴".into()),
        DayOrder::NoClasses(NoClassReason::Holiday(n)) if n == SATURDAY_HOLIDAY => {
            off("Saturday Holiday 🎉".into())
        }
        DayOrder::NoClasses(NoClassReason::Holiday(n)) => off(format!("Holiday: {n} 🎉")),
        DayOrder::NoClasses(NoClassReason::Event(n)) => off(format!("{n} 🎉")),
        DayOrder::NoClasses(NoClassReason::Exams(n)) => {
            (format!("{n} 📝"), "Exam Day", "Good luck!", "accent")
        }
        DayOrder::Unknown => (
            "No class schedule".into(),
            "Day order unknown",
            "Open app to check",
            "plain",
        ),
        DayOrder::Follows(_) => off("No Classes Scheduled".into()),
    }
}

/// What the widget shows at `now`. Every period is its own class, so back to
/// back labs stay separate and the next line is always the following period.
pub fn class_card(
    day: &DaySchedule,
    now: LocalDateTime,
    upcoming: Option<&UpcomingClass>,
) -> ClassCard {
    let card = |title: &str, time: String, venue: &str, next: String, tone| ClassCard {
        header: long_date(now.date),
        title: title.into(),
        time,
        venue: venue.into(),
        next,
        tone,
    };
    let later = upcoming_line(upcoming, now.date);
    let classes: Vec<&ResolvedSlot> = match day.order {
        DayOrder::Follows(_) => day
            .slots
            .iter()
            .filter(|s| matches!(s.kind, SlotKind::Class(_)))
            .collect(),
        _ => Vec::new(),
    };
    if classes.is_empty() {
        let (title, time, venue, tone) = day_off(&day.order);
        return card(&title, time.into(), venue, later, tone);
    }
    let t = now.time;
    let after = |i: usize| {
        classes
            .get(i + 1)
            .map_or_else(String::new, |s| following(s))
    };
    // Start inclusive, end exclusive, as everywhere else in the app.
    if let Some(i) = classes
        .iter()
        .position(|s| s.period.start <= t && t < s.period.end)
    {
        let slot = classes[i];
        return card(name(slot), range(slot), room(slot), after(i), "accent");
    }
    if classes[0].period.start > t {
        let first = classes[0];
        let starts = format!("Starts at {}", format_clock(first.period.start));
        return card(name(first), starts, room(first), after(0), "accent");
    }
    let Some(next) = classes.iter().find(|s| s.period.start > t) else {
        let (title, time, venue) = if t >= LAST_BELL {
            ("You Made It! 🎉", "All classes done", "Enjoy your evening")
        } else {
            ("Freedom! 🎊", "Finished early", "Time to chill")
        };
        return card(title, time.into(), venue, later, "quiet");
    };
    let next_at = format!("Next at {}", format_clock(next.period.start));
    let at_lunch = day
        .slots
        .iter()
        .any(|s| s.kind == SlotKind::Lunch && s.period.start <= t && t < s.period.end);
    if at_lunch {
        let time = "Lunch break".into();
        return card("Lunch 🍽️", time, &next_at, following(next), "quiet");
    }
    let venue = "No class right now";
    card("Free Period", next_at, venue, following(next), "quiet")
}

/// The next minute at which this card can read differently: a period edge or
/// the last bell still ahead today, else midnight. Empty days only change at
/// midnight.
pub fn next_change(day: &DaySchedule, now: LocalDateTime) -> LocalDateTime {
    let edge = match day.order {
        DayOrder::Follows(_) if !day.slots.is_empty() => day
            .slots
            .iter()
            .flat_map(|s| [s.period.start, s.period.end])
            .chain([LAST_BELL])
            .filter(|&e| e > now.time)
            .min(),
        _ => None,
    };
    match edge {
        Some(time) => LocalDateTime {
            date: now.date,
            time,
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
    use crate::features::timetable::model::{
        ClassInfo, Course, PeriodNo, PeriodSlot, SlotSource, Weekday,
    };

    const DAY: LocalDate = LocalDate {
        year: 2026,
        month: 12,
        day: 3,
    };

    fn at(h: u16, m: u16) -> LocalDateTime {
        LocalDateTime {
            date: DAY,
            time: ClockTime(h * 60 + m),
        }
    }

    fn slot(no: u8, from: (u16, u16), to: (u16, u16), kind: SlotKind) -> ResolvedSlot {
        ResolvedSlot {
            period: PeriodSlot {
                no: PeriodNo(no),
                start: ClockTime(from.0 * 60 + from.1),
                end: ClockTime(to.0 * 60 + to.1),
            },
            kind,
        }
    }

    fn class(name: &str, room: Option<&str>) -> SlotKind {
        SlotKind::Class(ClassInfo {
            course: Course {
                name: name.into(),
                ..Course::default()
            },
            room: room.map(Into::into),
            faculty: Some("hidden".into()),
            is_lab: false,
            note: Some("hidden".into()),
            color_index: 0,
            source: SlotSource::Portal,
        })
    }

    /// Standard bell: classes P1, P2 (a lab pair), P4 and the late P7, with
    /// the 10:45 break, a lunch period and a free period between.
    fn day() -> DaySchedule {
        DaySchedule {
            weekday: Weekday::Thu,
            date: DAY,
            order: DayOrder::Follows(Weekday::Thu),
            slots: vec![
                slot(1, (8, 45), (9, 45), class("Physics Lab", Some("L1"))),
                slot(2, (9, 45), (10, 45), class("Physics Lab", Some("L1"))),
                slot(3, (11, 0), (12, 0), SlotKind::Free),
                slot(4, (12, 0), (13, 0), SlotKind::Lunch),
                slot(5, (13, 0), (14, 0), class("Maths", None)),
                slot(6, (14, 0), (15, 0), SlotKind::Free),
                slot(7, (15, 15), (16, 15), class("Chemistry", Some("B2"))),
            ],
        }
    }

    fn up(date: LocalDate, h: u16, name: &str) -> UpcomingClass {
        UpcomingClass {
            date,
            slot: slot(1, (h, 45), (h + 1, 45), class(name, None)),
        }
    }

    #[test]
    fn before_the_first_bell_shows_first_and_second_period() {
        let c = class_card(&day(), at(8, 44), None);
        assert_eq!(c.header, "Thursday, 3 Dec");
        assert_eq!((c.title.as_str(), c.tone), ("Physics Lab", "accent"));
        assert_eq!(c.time, "Starts at 8:45 AM");
        assert_eq!(c.venue, "L1");
        // The second period of a lab is its own line, not merged.
        assert_eq!(c.next, "Next: Physics Lab @ 9:45 AM");
    }

    #[test]
    fn a_class_runs_from_its_start_until_its_end_exclusive() {
        let d = day();
        for t in [at(8, 45), at(9, 44)] {
            assert_eq!(class_card(&d, t, None).time, "8:45 AM - 9:45 AM");
        }
        let next = class_card(&d, at(9, 45), None);
        assert_eq!(next.time, "9:45 AM - 10:45 AM");
        assert_eq!(next.next, "Next: Maths @ 1:00 PM");
        // A class without a room leaves the pin row empty.
        assert_eq!(class_card(&d, at(13, 0), None).venue, "");
    }

    #[test]
    fn breaks_free_periods_and_lunch_are_named() {
        let d = day();
        for t in [at(10, 45), at(11, 0)] {
            let gap = class_card(&d, t, None);
            assert_eq!((gap.title.as_str(), gap.tone), ("Free Period", "quiet"));
            assert_eq!(gap.time, "Next at 1:00 PM");
            assert_eq!(gap.venue, "No class right now");
            assert_eq!(gap.next, "Next: Maths @ 1:00 PM");
        }
        let lunch = class_card(&d, at(12, 59), None);
        assert_eq!(lunch.title, "Lunch 🍽️");
        assert_eq!(lunch.time, "Lunch break");
        assert_eq!(lunch.venue, "Next at 1:00 PM");
        assert_eq!(class_card(&d, at(15, 0), None).time, "Next at 3:15 PM");
    }

    #[test]
    fn the_late_afternoon_classes_use_their_real_times() {
        let d = day();
        let c = class_card(&d, at(15, 30), None);
        assert_eq!(c.title, "Chemistry");
        assert_eq!(c.time, "3:15 PM - 4:15 PM");
        assert_eq!(c.venue, "B2");
        assert_eq!(c.next, "");
        assert_eq!(class_card(&d, at(16, 15), None).title, "Freedom! 🎊");
        assert_eq!(class_card(&d, at(17, 15), None).title, "You Made It! 🎉");
    }

    #[test]
    fn done_for_the_day_points_at_the_next_teaching_day() {
        let tomorrow = LocalDate { day: 4, ..DAY };
        let c = class_card(&day(), at(17, 15), Some(&up(tomorrow, 8, "Biology")));
        assert_eq!(c.next, "Next: Biology @ Tomorrow 8:45 AM");
        let monday = LocalDate { day: 7, ..DAY };
        let c = class_card(&day(), at(17, 15), Some(&up(monday, 8, "Biology")));
        assert_eq!(c.next, "Next: Biology @ Mon 8:45 AM");
    }

    #[test]
    fn days_without_classes_say_why_and_never_a_stale_class() {
        let monday = LocalDate { day: 7, ..DAY };
        let off = |order| DaySchedule {
            order,
            slots: Vec::new(),
            ..day()
        };
        let title = |order| class_card(&off(order), at(10, 0), None).title;
        let holiday = off(DayOrder::NoClasses(NoClassReason::Holiday("Pongal".into())));
        let c = class_card(&holiday, at(10, 0), Some(&up(monday, 8, "Maths")));
        assert_eq!((c.title.as_str(), c.tone), ("Holiday: Pongal 🎉", "plain"));
        assert_eq!(c.time, "Day Off");
        assert_eq!(c.venue, "No classes scheduled");
        assert_eq!(c.next, "Next: Maths @ Mon 8:45 AM");
        let cia = off(DayOrder::NoClasses(NoClassReason::Exams("CIA I".into())));
        let c = class_card(&cia, at(10, 0), None);
        assert_eq!((c.title.as_str(), c.tone), ("CIA I 📝", "accent"));
        assert_eq!(
            (c.time.as_str(), c.venue.as_str()),
            ("Exam Day", "Good luck!")
        );
        assert_eq!(
            title(DayOrder::NoClasses(NoClassReason::Holiday(
                SATURDAY_HOLIDAY.into()
            ))),
            "Saturday Holiday 🎉"
        );
        assert_eq!(
            title(DayOrder::NoClasses(NoClassReason::Sunday)),
            "Happy Sunday! 😴"
        );
        assert_eq!(title(DayOrder::Unknown), "No class schedule");
        // A normal weekday with nothing scheduled is not a holiday.
        assert_eq!(
            title(DayOrder::Follows(Weekday::Thu)),
            "No Classes Scheduled"
        );
    }

    #[test]
    fn a_swapped_day_uses_the_slots_it_was_given() {
        // A working Saturday following Thursday's order resolves to slots with
        // its own date; the card never looks at the weekday name.
        let sat = DaySchedule {
            weekday: Weekday::Sat,
            date: LocalDate { day: 5, ..DAY },
            ..day()
        };
        let now = LocalDateTime {
            date: sat.date,
            time: ClockTime(13 * 60 + 30),
        };
        assert_eq!(class_card(&sat, now, None).title, "Maths");
    }

    #[test]
    fn the_card_exposes_only_display_text() {
        let json = serde_json::to_string(&class_card(&day(), at(9, 0), None)).unwrap();
        assert!(!json.contains("hidden"));
    }

    #[test]
    fn the_next_change_is_the_next_period_edge_then_midnight() {
        let d = day();
        let edge = |h, m| next_change(&d, at(h, m)).time;
        assert_eq!(edge(8, 0), ClockTime(8 * 60 + 45));
        assert_eq!(edge(8, 45), ClockTime(9 * 60 + 45));
        assert_eq!(edge(10, 45), ClockTime(11 * 60));
        assert_eq!(edge(15, 0), ClockTime(15 * 60 + 15));
        // After the last period: the last bell, then midnight and the next date.
        assert_eq!(edge(16, 15), LAST_BELL);
        let night = next_change(&d, at(17, 15));
        assert_eq!(night.date, LocalDate { day: 4, ..DAY });
        assert_eq!(night.time, ClockTime(0));
        // No classes at all: nothing to do before midnight.
        let off = DaySchedule {
            order: DayOrder::NoClasses(NoClassReason::Sunday),
            slots: Vec::new(),
            ..day()
        };
        assert_eq!(next_change(&off, at(8, 0)).time, ClockTime(0));
    }
}
