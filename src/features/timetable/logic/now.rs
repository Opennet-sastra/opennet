//! Current / next class relative to a given `now`.

use crate::features::timetable::model::{
    ClockTime, DayOrder, DaySchedule, LocalDate, LocalDateTime, NowStatus, ResolvedSlot, SlotKind,
    UpcomingClass, WeekSchedule, Weekday,
};

use super::dates::weekday_of;

fn course_name(slot: &ResolvedSlot) -> Option<&str> {
    match &slot.kind {
        SlotKind::Class(c) => Some(c.course.name.as_str()),
        _ => None,
    }
}

/// Status of "now" against today's schedule (the tab whose date == today).
pub fn now_status(today: &DaySchedule, now: LocalDateTime) -> NowStatus {
    match &today.order {
        DayOrder::NoClasses(reason) => return NowStatus::NoClassesToday(reason.clone()),
        DayOrder::Unknown => return NowStatus::UnknownDay,
        DayOrder::Follows(_) => {}
    }
    let t = now.time;
    let classes: Vec<&ResolvedSlot> = today
        .slots
        .iter()
        .filter(|s| matches!(s.kind, SlotKind::Class(_)))
        .collect();
    let mins = |from: ClockTime, to: ClockTime| to.0.saturating_sub(from.0);
    if let Some(i) = classes
        .iter()
        .position(|s| s.period.start <= t && t < s.period.end)
    {
        // A lab block (consecutive periods of one course) ends with its last hour.
        let mut end = classes[i].period.end;
        let mut last = i;
        while let Some(n) = classes.get(last + 1) {
            if n.period.start == end && course_name(n) == course_name(classes[i]) {
                end = n.period.end;
                last += 1;
            } else {
                break;
            }
        }
        return NowStatus::InSlot {
            current: classes[i].clone(),
            ends_in_min: mins(t, end),
            next: classes.get(last + 1).map(|s| (*s).clone()),
        };
    }
    match classes.iter().find(|s| s.period.start > t) {
        None => NowStatus::DoneForDay,
        Some(next) => {
            let starts_in_min = mins(t, next.period.start);
            let next = (*next).clone();
            if classes.first().is_some_and(|f| f.period.start > t) {
                NowStatus::BeforeFirst {
                    next,
                    starts_in_min,
                }
            } else {
                NowStatus::Break {
                    next,
                    starts_in_min,
                }
            }
        }
    }
}

/// Whether a slot in `day` is the one running at `now` (date must match,
/// so a swapped Saturday highlights the Saturday tab, never Monday's).
pub fn is_now(day: &DaySchedule, slot: &ResolvedSlot, now: LocalDateTime) -> bool {
    day.date == now.date && slot.period.start <= now.time && now.time < slot.period.end
}

/// The next class starting after `now`, searching forward up to
/// `horizon_days` across weeks (needs the builder to resolve future weeks).
pub fn next_class(
    now: LocalDateTime,
    horizon_days: u16,
    week_for: &dyn Fn(LocalDate) -> WeekSchedule,
) -> Option<UpcomingClass> {
    todo!()
}

/// The tab to open by default: today if Mon–Sat, else Monday.
pub fn default_tab(today: LocalDate) -> Weekday {
    match weekday_of(today) {
        Weekday::Sun => Weekday::Mon,
        wd => wd,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::timetable::logic::clock;
    use crate::features::timetable::model::{
        BellSchedule, ClassInfo, Course, NoClassReason, SlotSource,
    };

    const TODAY: LocalDate = LocalDate {
        year: 2026,
        month: 12,
        day: 3,
    };

    fn at(h: u8, m: u8) -> LocalDateTime {
        LocalDateTime {
            date: TODAY,
            time: clock(h, m).unwrap(),
        }
    }

    fn class(name: &str) -> SlotKind {
        SlotKind::Class(ClassInfo {
            course: Course {
                name: name.into(),
                ..Course::default()
            },
            room: None,
            faculty: None,
            is_lab: false,
            note: None,
            color_index: 0,
            source: SlotSource::Portal,
        })
    }

    /// P1 DBMS, P2 OS, P3 free, P4 lunch, P5-P6 Networks Lab.
    fn day() -> DaySchedule {
        let bell = BellSchedule::standard();
        let kinds = [
            class("DBMS"),
            class("OS"),
            SlotKind::Free,
            SlotKind::Lunch,
            class("Networks Lab"),
            class("Networks Lab"),
        ];
        DaySchedule {
            weekday: Weekday::Thu,
            date: TODAY,
            order: DayOrder::Follows(Weekday::Thu),
            slots: bell
                .periods
                .iter()
                .zip(kinds)
                .map(|(p, kind)| ResolvedSlot { period: *p, kind })
                .collect(),
        }
    }

    #[test]
    fn before_first_class() {
        match now_status(&day(), at(8, 0)) {
            NowStatus::BeforeFirst { starts_in_min, .. } => assert_eq!(starts_in_min, 45),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn in_class_counts_down_and_names_next() {
        match now_status(&day(), at(9, 23)) {
            NowStatus::InSlot {
                ends_in_min, next, ..
            } => {
                assert_eq!(ends_in_min, 22);
                assert_eq!(course_name(&next.unwrap()), Some("OS"));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn boundary_belongs_to_the_new_period() {
        match now_status(&day(), at(9, 45)) {
            NowStatus::InSlot { current, .. } => assert_eq!(course_name(&current), Some("OS")),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn free_gap_is_a_break_with_next_class() {
        match now_status(&day(), at(11, 30)) {
            NowStatus::Break {
                next,
                starts_in_min,
            } => {
                assert_eq!(course_name(&next), Some("Networks Lab"));
                assert_eq!(starts_in_min, 90);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn lab_block_ends_with_its_last_hour() {
        match now_status(&day(), at(13, 10)) {
            NowStatus::InSlot {
                ends_in_min, next, ..
            } => {
                assert_eq!(ends_in_min, 110);
                assert!(next.is_none());
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn done_and_no_class_days() {
        assert_eq!(now_status(&day(), at(16, 0)), NowStatus::DoneForDay);
        let mut sunday = day();
        sunday.order = DayOrder::NoClasses(NoClassReason::Sunday);
        assert_eq!(
            now_status(&sunday, at(10, 0)),
            NowStatus::NoClassesToday(NoClassReason::Sunday)
        );
        sunday.order = DayOrder::Unknown;
        assert_eq!(now_status(&sunday, at(10, 0)), NowStatus::UnknownDay);
    }

    #[test]
    fn is_now_compares_dates() {
        let d = day();
        assert!(is_now(&d, &d.slots[0], at(9, 0)));
        assert!(!is_now(&d, &d.slots[0], at(9, 45)));
        let mut other = at(9, 0);
        other.date.day = 4;
        assert!(!is_now(&d, &d.slots[0], other));
    }

    #[test]
    fn default_tab_skips_sunday() {
        assert_eq!(default_tab(TODAY), Weekday::Thu);
        assert_eq!(default_tab(LocalDate { day: 6, ..TODAY }), Weekday::Mon);
    }
}
