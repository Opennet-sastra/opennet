//! The timetable list card: one date, one row per period.
//! Pure: the resolved day, the bell and the clock are parameters.

use super::long_date;
use crate::features::timetable::{
    logic::{add_days, SATURDAY_HOLIDAY},
    model::{
        BellSchedule, ClockTime, DayOrder, DaySchedule, LocalDate, LocalDateTime, NoClassReason,
        PeriodNo, PeriodSlot, ResolvedSlot, SlotKind,
    },
};

/// The widget shows tomorrow from this moment.
pub const ROLLOVER: ClockTime = ClockTime(18 * 60);

#[derive(Debug, PartialEq, serde::Serialize)]
pub struct Row {
    pub start: String,
    pub end: String,
    pub title: String,
    pub detail: String,
    /// `past`, `now` or `later` at the moment the card was made.
    pub state: &'static str,
    /// Lunch or the free hour, drawn quieter than a class.
    pub pause: bool,
}

/// The centred note a day without classes shows instead of rows.
#[derive(Debug, PartialEq, serde::Serialize)]
pub struct Empty {
    pub emoji: &'static str,
    pub title: String,
    pub subtitle: &'static str,
}

#[derive(Debug, PartialEq, serde::Serialize)]
pub struct ListCard {
    /// "Today" or "Tomorrow".
    pub day: &'static str,
    /// "Thursday, 3 Dec": the date the rows belong to.
    pub header: String,
    pub rows: Vec<Row>,
    /// Set only when there are no rows.
    pub empty: Option<Empty>,
}

/// The date the card describes at `now`: today, or tomorrow from 18:00.
pub fn target_date(now: LocalDateTime) -> LocalDate {
    if now.time >= ROLLOVER {
        add_days(now.date, 1)
    } else {
        now.date
    }
}

/// "08:45": two digits each, so the time column lines up.
fn hm(t: ClockTime) -> String {
    let h = match (t.0 / 60) % 12 {
        0 => 12,
        h => h,
    };
    format!("{h:02}:{:02}", t.0 % 60)
}

fn empty(order: &DayOrder, tomorrow: bool) -> Empty {
    let note = |emoji, title: &str, subtitle| Empty {
        emoji,
        title: title.into(),
        subtitle,
    };
    match order {
        DayOrder::NoClasses(NoClassReason::Sunday) => {
            note("😴", "Happy Sunday!", "Recharge for the week")
        }
        DayOrder::NoClasses(NoClassReason::Holiday(n)) if n == SATURDAY_HOLIDAY => {
            note("🎉", "Saturday holiday", "Enjoy your holiday!")
        }
        DayOrder::NoClasses(NoClassReason::Holiday(n)) => note("🎉", n, "Enjoy your holiday!"),
        DayOrder::NoClasses(NoClassReason::Exams(n)) => note("📝", n, "Exam day. Good luck!"),
        DayOrder::NoClasses(NoClassReason::Event(n)) => note("🎊", n, "No classes scheduled"),
        DayOrder::Unknown => note("📅", "Schedule unknown", "Open the app to check this day"),
        DayOrder::Follows(_) if tomorrow => note("🌙", "No classes tomorrow", "Sleep well!"),
        DayOrder::Follows(_) => note("🎊", "Day off!", "No classes scheduled"),
    }
}

fn class_of(slot: &ResolvedSlot) -> Option<(&str, Option<&str>)> {
    match &slot.kind {
        SlotKind::Class(c) => Some((
            c.course.name.as_str(),
            c.room.as_deref().filter(|r| !r.trim().is_empty()),
        )),
        _ => None,
    }
}

/// One row per class period (labs stay separate), plus lunch in the first
/// lunch candidate no class holds and the free hour right after it. Both use
/// the full bell, so they follow a morning-only day too. When every candidate
/// is taken there is no lunch row and no free hour.
pub fn list_card(day: &DaySchedule, bell: &BellSchedule, now: LocalDateTime) -> ListCard {
    let tomorrow = day.date != now.date;
    let name = if tomorrow { "Tomorrow" } else { "Today" };
    let header = long_date(day.date);
    let mut classes: Vec<(PeriodSlot, &str, Option<&str>)> = match day.order {
        DayOrder::Follows(_) => day
            .slots
            .iter()
            .filter_map(|s| class_of(s).map(|(n, r)| (s.period, n, r)))
            .collect(),
        _ => Vec::new(),
    };
    if classes.is_empty() {
        return ListCard {
            day: name,
            header,
            rows: Vec::new(),
            empty: Some(empty(&day.order, tomorrow)),
        };
    }
    classes.sort_by_key(|(p, _, _)| p.start);
    let taken = |no: PeriodNo| classes.iter().any(|(p, _, _)| p.no == no);
    let row = |period: &PeriodSlot, title: &str, detail: &str, pause| {
        // Start inclusive, end exclusive, as on the current class card.
        let state = if tomorrow || now.time < period.start {
            "later"
        } else if now.time < period.end {
            "now"
        } else {
            "past"
        };
        let row = Row {
            start: hm(period.start),
            end: hm(period.end),
            title: title.into(),
            detail: detail.into(),
            state,
            pause,
        };
        (period.start, row)
    };
    let mut rows: Vec<(ClockTime, Row)> = classes
        .iter()
        .map(|(p, name, room)| row(p, name, room.unwrap_or_default(), false))
        .collect();
    let lunch = bell
        .lunch_candidates
        .iter()
        .copied()
        .find(|c| !taken(*c))
        .and_then(|no| bell.periods.iter().find(|p| p.no == no));
    if let Some(lunch) = lunch {
        rows.push(row(lunch, "Lunch", "", true));
        let after = bell
            .periods
            .iter()
            .find(|p| p.no.0 == lunch.no.0 + 1 && !taken(p.no));
        if let Some(free) = after {
            rows.push(row(free, "Free", "", true));
        }
    }
    rows.sort_by_key(|(start, _)| *start);
    ListCard {
        day: name,
        header,
        rows: rows.into_iter().map(|(_, r)| r).collect(),
        empty: None,
    }
}

/// The next moment the list can read differently: a bell while today's rows
/// are up, 18:00, else midnight.
pub fn next_change(day: &DaySchedule, bell: &BellSchedule, now: LocalDateTime) -> LocalDateTime {
    if now.time < ROLLOVER {
        let has_rows = matches!(day.order, DayOrder::Follows(_))
            && day.slots.iter().any(|s| class_of(s).is_some());
        let time = day
            .slots
            .iter()
            .map(|s| &s.period)
            .chain(&bell.periods)
            .filter(|_| has_rows)
            .flat_map(|p| [p.start, p.end])
            .filter(|&t| t > now.time)
            .fold(ROLLOVER, ClockTime::min);
        LocalDateTime {
            date: now.date,
            time,
        }
    } else {
        LocalDateTime {
            date: add_days(now.date, 1),
            time: ClockTime(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::timetable::model::{ClassInfo, Course, SlotSource, Weekday};

    const DAY: LocalDate = LocalDate {
        year: 2026,
        month: 12,
        day: 3,
    };

    fn at(date: LocalDate, h: u16, m: u16) -> LocalDateTime {
        LocalDateTime {
            date,
            time: ClockTime(h * 60 + m),
        }
    }

    fn slot(bell: &BellSchedule, no: u8, name: &str, room: Option<&str>) -> ResolvedSlot {
        ResolvedSlot {
            period: *bell.periods.iter().find(|p| p.no.0 == no).unwrap(),
            kind: SlotKind::Class(ClassInfo {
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
            }),
        }
    }

    fn day_with(date: LocalDate, classes: &[(u8, &str)]) -> DaySchedule {
        let bell = BellSchedule::standard();
        DaySchedule {
            weekday: Weekday::Thu,
            date,
            order: DayOrder::Follows(Weekday::Thu),
            slots: classes
                .iter()
                .map(|(no, name)| slot(&bell, *no, name, Some("R1")))
                .collect(),
        }
    }

    fn titles(card: &ListCard) -> Vec<String> {
        card.rows
            .iter()
            .map(|r| format!("{}|{}", r.start, r.title))
            .collect()
    }

    #[test]
    fn lab_periods_stay_separate_rows_with_their_own_times() {
        let bell = BellSchedule::standard();
        let day = day_with(DAY, &[(1, "Physics Lab"), (2, "Physics Lab"), (3, "Maths")]);
        let card = list_card(&day, &bell, at(DAY, 7, 0));
        assert_eq!(
            titles(&card)[..3],
            ["08:45|Physics Lab", "09:45|Physics Lab", "11:00|Maths"]
        );
        assert_eq!(card.rows[0].end, "09:45");
        assert_eq!(card.rows[0].detail, "R1");
        assert_eq!(card.header, "Thursday, 3 Dec");
    }

    #[test]
    fn lunch_takes_the_first_free_candidate_then_one_free_hour() {
        let bell = BellSchedule::standard();
        // P4 is a class, so lunch moves to P5 and the free hour to P6.
        let day = day_with(DAY, &[(3, "Maths"), (4, "Chem"), (7, "Bio")]);
        let card = list_card(&day, &bell, at(DAY, 7, 0));
        assert_eq!(
            titles(&card),
            [
                "11:00|Maths",
                "12:00|Chem",
                "01:00|Lunch",
                "02:00|Free",
                "03:15|Bio"
            ]
        );
    }

    #[test]
    fn a_morning_only_day_still_gets_lunch_and_a_free_hour() {
        let bell = BellSchedule::standard();
        let day = day_with(DAY, &[(1, "Maths"), (2, "Physics")]);
        let card = list_card(&day, &bell, at(DAY, 7, 0));
        assert_eq!(
            titles(&card),
            ["08:45|Maths", "09:45|Physics", "12:00|Lunch", "01:00|Free"]
        );
    }

    #[test]
    fn no_lunch_row_when_both_candidates_hold_classes() {
        let bell = BellSchedule::standard();
        let day = day_with(DAY, &[(4, "Maths"), (5, "Physics"), (6, "Bio")]);
        let card = list_card(&day, &bell, at(DAY, 7, 0));
        assert_eq!(titles(&card), ["12:00|Maths", "01:00|Physics", "02:00|Bio"]);
    }

    #[test]
    fn the_free_hour_is_skipped_when_a_class_holds_the_next_period() {
        let bell = BellSchedule::standard();
        let day = day_with(DAY, &[(1, "Maths"), (5, "Physics")]);
        let card = list_card(&day, &bell, at(DAY, 7, 0));
        // P4 is free, so lunch goes there; P5 is a class, so no free hour.
        assert_eq!(
            titles(&card),
            ["08:45|Maths", "12:00|Lunch", "01:00|Physics"]
        );
    }

    #[test]
    fn the_target_date_rolls_over_at_18_00_across_months_and_years() {
        assert_eq!(target_date(at(DAY, 17, 59)), DAY);
        assert_eq!(target_date(at(DAY, 18, 0)), LocalDate { day: 4, ..DAY });
        let new_year_eve = LocalDate {
            year: 2026,
            month: 12,
            day: 31,
        };
        assert_eq!(
            target_date(at(new_year_eve, 18, 0)),
            LocalDate {
                year: 2027,
                month: 1,
                day: 1
            }
        );
        let month_end = LocalDate {
            year: 2026,
            month: 2,
            day: 28,
        };
        assert_eq!(
            target_date(at(month_end, 23, 59)),
            LocalDate {
                year: 2026,
                month: 3,
                day: 1
            }
        );
    }

    #[test]
    fn the_header_and_rows_describe_the_same_date() {
        let bell = BellSchedule::standard();
        let tomorrow = LocalDate { day: 4, ..DAY };
        let day = day_with(tomorrow, &[(1, "Maths")]);
        let now = at(DAY, 18, 0);
        assert_eq!(target_date(now), day.date);
        let card = list_card(&day, &bell, at(DAY, 7, 0));
        assert_eq!(card.header, "Friday, 4 Dec");
        assert_eq!(card.rows[0].title, "Maths");
    }

    #[test]
    fn empty_days_explain_themselves() {
        let bell = BellSchedule::standard();
        let title = |order, today| {
            let day = DaySchedule {
                order,
                slots: Vec::new(),
                ..day_with(DAY, &[])
            };
            let card = list_card(&day, &bell, at(today, 7, 0));
            assert_eq!(card.rows.len(), 0);
            card.empty.unwrap().title
        };
        let off = |reason| title(DayOrder::NoClasses(reason), DAY);
        assert_eq!(off(NoClassReason::Holiday("Pongal".into())), "Pongal");
        assert_eq!(off(NoClassReason::Sunday), "Happy Sunday!");
        assert_eq!(off(NoClassReason::Exams("CIA I".into())), "CIA I");
        assert_eq!(title(DayOrder::Unknown, DAY), "Schedule unknown");
        let blank = || DayOrder::Follows(Weekday::Thu);
        assert_eq!(title(blank(), DAY), "Day off!");
        let yesterday = LocalDate { day: 2, ..DAY };
        assert_eq!(title(blank(), yesterday), "No classes tomorrow");
    }

    #[test]
    fn the_card_carries_only_display_text() {
        let bell = BellSchedule::standard();
        let day = day_with(DAY, &[(1, "Maths")]);
        let json = serde_json::to_string(&list_card(&day, &bell, at(DAY, 7, 0))).unwrap();
        assert!(!json.contains("hidden"));
    }

    #[test]
    fn rows_know_what_is_over_and_what_is_on() {
        let bell = BellSchedule::standard();
        let day = day_with(DAY, &[(1, "Maths"), (2, "Physics")]);
        let states = |now| -> Vec<&str> {
            let card = list_card(&day, &bell, now);
            card.rows.iter().map(|r| r.state).collect()
        };
        assert_eq!(states(at(DAY, 8, 44)), ["later"; 4]);
        assert_eq!(states(at(DAY, 8, 45)), ["now", "later", "later", "later"]);
        assert_eq!(states(at(DAY, 9, 45)), ["past", "now", "later", "later"]);
        // Between two bells nothing is on; lunch is a row like any other.
        assert_eq!(states(at(DAY, 11, 30)), ["past", "past", "later", "later"]);
        assert_eq!(states(at(DAY, 12, 0)), ["past", "past", "now", "later"]);
        // Tomorrow's rows are all ahead, whatever the hour.
        let eve = at(LocalDate { day: 2, ..DAY }, 20, 0);
        assert_eq!(states(eve), ["later"; 4]);
        assert_eq!(list_card(&day, &bell, eve).day, "Tomorrow");
        let pauses: Vec<bool> = list_card(&day, &bell, eve)
            .rows
            .iter()
            .map(|r| r.pause)
            .collect();
        assert_eq!(pauses, [false, false, true, true]);
    }

    #[test]
    fn the_next_change_is_a_bell_then_18_00_then_midnight() {
        let bell = BellSchedule::standard();
        let day = day_with(DAY, &[(1, "Maths")]);
        let next = |h, m| next_change(&day, &bell, at(DAY, h, m));
        assert_eq!(next(8, 0), at(DAY, 8, 45));
        assert_eq!(next(8, 45), at(DAY, 9, 45));
        // Lunch comes from the full bell even when the day has one class.
        assert_eq!(next(11, 59), at(DAY, 12, 0));
        assert_eq!(next(17, 30), at(DAY, 18, 0));
        assert_eq!(next(18, 0), at(LocalDate { day: 4, ..DAY }, 0, 0));
        // A day without rows only changes at the rollover.
        let off = DaySchedule {
            order: DayOrder::NoClasses(NoClassReason::Sunday),
            slots: Vec::new(),
            ..day_with(DAY, &[])
        };
        assert_eq!(next_change(&off, &bell, at(DAY, 9, 0)), at(DAY, 18, 0));
    }
}
