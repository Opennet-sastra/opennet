//! The current and next class card, from the day the Timetable screen shows.
//! Pure: today's resolved schedule and the clock are parameters.

use super::long_date;
use crate::features::timetable::{
    logic::{add_days, format_clock, format_hm, weekday_of, weekday_short, SATURDAY_HOLIDAY},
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
    /// The pill above the title: "Now", "Up next", "Break", "Done", "Exam"
    /// or "Day off".
    pub label: &'static str,
    /// The class, or what the day is when there is none.
    pub title: String,
    /// Beside the clock icon; empty when the card is not about a time.
    pub time: String,
    /// Beside the pin icon; empty when the class has no room.
    pub venue: String,
    /// A plain line for a day or evening without classes, else empty.
    pub note: &'static str,
    /// The class after this one; empty when nothing follows.
    pub next: String,
    /// When that class starts: "1:00 PM", "Tomorrow 8:45 AM".
    pub next_at: String,
}

/// "9:45 - 10:45 AM", using the slot's own times so labels and transitions
/// can never disagree.
fn range(slot: &ResolvedSlot) -> String {
    format!(
        "{} - {}",
        format_hm(slot.period.start),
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

/// The next class and when it starts.
type Next = (String, String);

fn following(slot: &ResolvedSlot) -> Next {
    (name(slot).into(), format_clock(slot.period.start))
}

fn upcoming_line(next: Option<&UpcomingClass>, today: LocalDate) -> Next {
    let Some(up) = next else {
        return Next::default();
    };
    let when = if up.date == add_days(today, 1) {
        "Tomorrow"
    } else {
        weekday_short(weekday_of(up.date))
    };
    let start = format_clock(up.slot.period.start);
    (name(&up.slot).into(), format!("{when} {start}"))
}

/// Label, title and note for a day without classes.
fn day_off(order: &DayOrder) -> (&'static str, String, &'static str) {
    let off = |title: String| ("Day off", title, "No classes scheduled");
    match order {
        DayOrder::NoClasses(NoClassReason::Sunday) => off("Happy Sunday 😴".into()),
        DayOrder::NoClasses(NoClassReason::Holiday(n)) if n == SATURDAY_HOLIDAY => {
            off("Saturday holiday 🎉".into())
        }
        DayOrder::NoClasses(NoClassReason::Holiday(n) | NoClassReason::Event(n)) => {
            off(format!("{n} 🎉"))
        }
        DayOrder::NoClasses(NoClassReason::Exams(n)) => ("Exam", format!("{n} 📝"), "Good luck!"),
        DayOrder::Unknown => (
            "Today",
            "Schedule unknown".into(),
            "Open the app to check this day",
        ),
        DayOrder::Follows(_) => off("No classes today".into()),
    }
}

/// What the widget shows at `now`. Every period is its own class, so back to
/// back labs stay separate and the next line is always the following period.
pub fn class_card(
    day: &DaySchedule,
    now: LocalDateTime,
    upcoming: Option<&UpcomingClass>,
) -> ClassCard {
    let card = |label, title: &str, time: String, venue: &str, note, next: Next| ClassCard {
        header: long_date(now.date),
        label,
        title: title.into(),
        time,
        venue: venue.into(),
        note,
        next: next.0,
        next_at: next.1,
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
        let (label, title, note) = day_off(&day.order);
        return card(label, &title, String::new(), "", note, later);
    }
    let t = now.time;
    let after = |i: usize| {
        classes
            .get(i + 1)
            .map_or_else(Next::default, |s| following(s))
    };
    // Start inclusive, end exclusive, as everywhere else in the app.
    if let Some(i) = classes
        .iter()
        .position(|s| s.period.start <= t && t < s.period.end)
    {
        let slot = classes[i];
        return card("Now", name(slot), range(slot), room(slot), "", after(i));
    }
    if classes[0].period.start > t {
        let first = classes[0];
        return card(
            "Up next",
            name(first),
            range(first),
            room(first),
            "",
            after(0),
        );
    }
    let Some(next) = classes.iter().find(|s| s.period.start > t) else {
        let (title, note) = if t >= LAST_BELL {
            ("You made it! 🎉", "All classes done. Enjoy your evening")
        } else {
            ("Freedom! 🎊", "Finished early. Time to chill")
        };
        return card("Done", title, String::new(), "", note, later);
    };
    let until = |end| format!("Until {}", format_clock(end));
    let lunch = day
        .slots
        .iter()
        .find(|s| s.kind == SlotKind::Lunch && s.period.start <= t && t < s.period.end);
    let (title, time) = match lunch {
        Some(s) => ("Lunch 🍽️", until(s.period.end)),
        None => ("Free period", until(next.period.start)),
    };
    card("Break", title, time, "", "", following(next))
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

    fn next(c: &ClassCard) -> (&str, &str) {
        (&c.next, &c.next_at)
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
        assert_eq!((c.title.as_str(), c.label), ("Physics Lab", "Up next"));
        assert_eq!(c.time, "8:45 - 9:45 AM");
        assert_eq!(c.venue, "L1");
        // The second period of a lab is its own line, not merged.
        assert_eq!(next(&c), ("Physics Lab", "9:45 AM"));
    }

    #[test]
    fn a_class_runs_from_its_start_until_its_end_exclusive() {
        let d = day();
        for t in [at(8, 45), at(9, 44)] {
            let c = class_card(&d, t, None);
            assert_eq!((c.label, c.time.as_str()), ("Now", "8:45 - 9:45 AM"));
        }
        let second = class_card(&d, at(9, 45), None);
        assert_eq!(second.time, "9:45 - 10:45 AM");
        assert_eq!(next(&second), ("Maths", "1:00 PM"));
        // A class without a room leaves the pin row empty.
        assert_eq!(class_card(&d, at(13, 0), None).venue, "");
    }

    #[test]
    fn breaks_free_periods_and_lunch_are_named() {
        let d = day();
        for t in [at(10, 45), at(11, 0)] {
            let gap = class_card(&d, t, None);
            assert_eq!((gap.title.as_str(), gap.label), ("Free period", "Break"));
            assert_eq!(gap.time, "Until 1:00 PM");
            assert_eq!(gap.venue, "");
            assert_eq!(next(&gap), ("Maths", "1:00 PM"));
        }
        let lunch = class_card(&d, at(12, 59), None);
        assert_eq!(lunch.title, "Lunch 🍽️");
        assert_eq!(lunch.time, "Until 1:00 PM");
        assert_eq!(class_card(&d, at(15, 0), None).time, "Until 3:15 PM");
    }

    #[test]
    fn the_late_afternoon_classes_use_their_real_times() {
        let d = day();
        let c = class_card(&d, at(15, 30), None);
        assert_eq!(c.title, "Chemistry");
        assert_eq!(c.time, "3:15 - 4:15 PM");
        assert_eq!(c.venue, "B2");
        assert_eq!(next(&c), ("", ""));
        assert_eq!(class_card(&d, at(16, 15), None).title, "Freedom! 🎊");
        assert_eq!(class_card(&d, at(17, 15), None).title, "You made it! 🎉");
    }

    #[test]
    fn done_for_the_day_points_at_the_next_teaching_day() {
        let tomorrow = LocalDate { day: 4, ..DAY };
        let c = class_card(&day(), at(17, 15), Some(&up(tomorrow, 8, "Biology")));
        assert_eq!(next(&c), ("Biology", "Tomorrow 8:45 AM"));
        assert_eq!((c.label, c.time.as_str()), ("Done", ""));
        let monday = LocalDate { day: 7, ..DAY };
        let c = class_card(&day(), at(17, 15), Some(&up(monday, 8, "Biology")));
        assert_eq!(next(&c), ("Biology", "Mon 8:45 AM"));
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
        assert_eq!((c.title.as_str(), c.label), ("Pongal 🎉", "Day off"));
        assert_eq!(c.note, "No classes scheduled");
        assert_eq!((c.time.as_str(), c.venue.as_str()), ("", ""));
        assert_eq!(next(&c), ("Maths", "Mon 8:45 AM"));
        let cia = off(DayOrder::NoClasses(NoClassReason::Exams("CIA I".into())));
        let c = class_card(&cia, at(10, 0), None);
        assert_eq!((c.title.as_str(), c.label), ("CIA I 📝", "Exam"));
        assert_eq!(c.note, "Good luck!");
        assert_eq!(
            title(DayOrder::NoClasses(NoClassReason::Holiday(
                SATURDAY_HOLIDAY.into()
            ))),
            "Saturday holiday 🎉"
        );
        assert_eq!(
            title(DayOrder::NoClasses(NoClassReason::Sunday)),
            "Happy Sunday 😴"
        );
        assert_eq!(title(DayOrder::Unknown), "Schedule unknown");
        // A normal weekday with nothing scheduled is not a holiday.
        assert_eq!(title(DayOrder::Follows(Weekday::Thu)), "No classes today");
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
