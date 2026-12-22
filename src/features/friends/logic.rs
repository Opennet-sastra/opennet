//! Pure friends logic: portal page -> stored timetable -> app timetable,
//! what a friend is doing now, and when you're free together. No IO, no clock.

use sastrakit::portal::modules::timetable::Timetable as PortalTimetable;

use super::model::{Friend, FriendCourse, FriendNow, FriendSlot, FriendTimetable};
use crate::features::timetable::logic::{normalize_text, title_case};
use crate::features::timetable::model::{
    BellSchedule, ClockTime, Course, DayOrder, DaySchedule, LocalDateTime, Owner, PeriodNo,
    RawEntry, SlotKind, Timetable, Weekday,
};

/// Keeps what the app needs from the portal page.
pub fn from_portal(page: &PortalTimetable, fetched_at: i64) -> FriendTimetable {
    FriendTimetable {
        slots: page
            .slots
            .iter()
            .map(|s| FriendSlot {
                day: s.day_of_week,
                period: s.period_no,
                code: s.code.clone(),
            })
            .collect(),
        courses: page
            .courses
            .iter()
            .map(|c| FriendCourse {
                code: c.code.clone(),
                title: c.title.clone(),
                faculty: c.faculty.clone(),
                venue: c.venue.clone(),
            })
            .collect(),
        fetched_at,
    }
}

fn weekday(n: u8) -> Option<Weekday> {
    Some(match n {
        1 => Weekday::Mon,
        2 => Weekday::Tue,
        3 => Weekday::Wed,
        4 => Weekday::Thu,
        5 => Weekday::Fri,
        6 => Weekday::Sat,
        _ => return None,
    })
}

fn clean(text: Option<&String>) -> Option<String> {
    text.map(|t| normalize_text(t)).filter(|t| !t.is_empty())
}

/// The friend's timetable in the app's model, so the timetable pipeline
/// (`build_week`, day view) renders it like the user's own.
pub fn to_timetable(friend: &Friend) -> Timetable {
    let tt = &friend.timetable;
    let course_of = |code: &str| tt.courses.iter().find(|c| c.code == code);
    let entries = tt
        .slots
        .iter()
        .filter_map(|s| {
            let course = course_of(&s.code);
            Some(RawEntry {
                day: weekday(s.day)?,
                period: PeriodNo(s.period),
                subject_raw: s.code.clone(),
                room: course.and_then(|c| clean(c.venue.as_ref())),
                faculty: course.and_then(|c| clean(c.faculty.as_ref())),
            })
        })
        .collect();
    let courses = tt
        .courses
        .iter()
        .map(|c| Course {
            code: c.code.clone(),
            name: c
                .title
                .as_deref()
                .map(title_case)
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| c.code.clone()),
            faculty: clean(c.faculty.as_ref()),
            room: clean(c.venue.as_ref()),
        })
        .collect();
    Timetable {
        owner: Owner::Friend {
            reg_no: friend.reg_no.clone(),
        },
        semester: None,
        entries,
        courses,
        fetched_at: tt.fetched_at,
    }
}

fn is_class(kind: &SlotKind) -> bool {
    matches!(kind, SlotKind::Class(_))
}

/// What a friend is doing at `now`, from their resolved `today`.
/// A lab spanning two periods reports the end of the whole block.
pub fn status_at(today: &DaySchedule, now: LocalDateTime) -> FriendNow {
    match &today.order {
        DayOrder::NoClasses(_) => return FriendNow::NoClasses,
        DayOrder::Unknown => return FriendNow::Unknown,
        DayOrder::Follows(_) => {}
    }
    if today.date != now.date {
        return FriendNow::Unknown;
    }
    let t = now.time;
    let slots = &today.slots;
    if let Some(i) = slots
        .iter()
        .position(|s| s.period.start <= t && t < s.period.end && is_class(&s.kind))
    {
        let SlotKind::Class(info) = &slots[i].kind else {
            return FriendNow::Unknown;
        };
        // Same course in the following periods (labs): free only after the block.
        let mut until = slots[i].period.end;
        for s in &slots[i + 1..] {
            match &s.kind {
                SlotKind::Class(next) if next.course.code == info.course.code => {
                    until = s.period.end;
                }
                _ => break,
            }
        }
        return FriendNow::InClass {
            course: info.course.name.clone(),
            room: info.room.clone(),
            until: until.0,
        };
    }
    let next = slots
        .iter()
        .filter(|s| is_class(&s.kind) && s.period.start > t)
        .map(|s| s.period.start.0)
        .min();
    FriendNow::Free { until: next }
}

/// Periods with a class in `day` (by number).
fn busy(day: &DaySchedule) -> Vec<PeriodNo> {
    if !matches!(day.order, DayOrder::Follows(_)) {
        return Vec::new();
    }
    day.slots
        .iter()
        .filter(|s| is_class(&s.kind))
        .map(|s| s.period.no)
        .collect()
}

/// Time ranges (start, end) on one day when nobody in `days` has a class,
/// over the bell's periods; touching free periods merge into one range.
/// A day with an unknown order counts as busy all day (no guessing).
pub fn free_together(bell: &BellSchedule, days: &[&DaySchedule]) -> Vec<(ClockTime, ClockTime)> {
    if days.iter().any(|d| d.order == DayOrder::Unknown) {
        return Vec::new();
    }
    let taken: Vec<PeriodNo> = days.iter().flat_map(|d| busy(d)).collect();
    let mut out: Vec<(ClockTime, ClockTime)> = Vec::new();
    for p in bell.periods.iter().filter(|p| !taken.contains(&p.no)) {
        match out.last_mut() {
            // Merge across the short break between periods.
            Some(last) if p.start.0 <= last.1 .0 + 15 => last.1 = p.end,
            _ => out.push((p.start, p.end)),
        }
    }
    out
}

/// Normalised register number (digits and letters only, upper-case).
pub fn normalize_reg(raw: &str) -> String {
    raw.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::timetable::model::{
        ClassInfo, LocalDate, PeriodSlot, ResolvedSlot, SlotSource,
    };

    fn at(h: u16, m: u16) -> ClockTime {
        ClockTime(h * 60 + m)
    }

    fn date() -> LocalDate {
        LocalDate {
            year: 2026,
            month: 12,
            day: 7,
        }
    }

    fn class(no: u8, start: ClockTime, end: ClockTime, code: &str) -> ResolvedSlot {
        ResolvedSlot {
            period: PeriodSlot {
                no: PeriodNo(no),
                start,
                end,
            },
            kind: SlotKind::Class(ClassInfo {
                course: Course {
                    code: code.into(),
                    name: format!("{code} name"),
                    faculty: None,
                    room: None,
                },
                room: Some("LTC-204".into()),
                faculty: None,
                is_lab: false,
                note: None,
                color_index: 0,
                source: SlotSource::Portal,
            }),
        }
    }

    fn free(no: u8, start: ClockTime, end: ClockTime) -> ResolvedSlot {
        ResolvedSlot {
            period: PeriodSlot {
                no: PeriodNo(no),
                start,
                end,
            },
            kind: SlotKind::Free,
        }
    }

    fn day(slots: Vec<ResolvedSlot>) -> DaySchedule {
        DaySchedule {
            weekday: Weekday::Mon,
            date: date(),
            order: DayOrder::Follows(Weekday::Mon),
            slots,
        }
    }

    fn now(t: ClockTime) -> LocalDateTime {
        LocalDateTime {
            date: date(),
            time: t,
        }
    }

    #[test]
    fn status_reports_class_free_and_lab_blocks() {
        let d = day(vec![
            class(1, at(8, 45), at(9, 45), "CSE301"),
            free(2, at(9, 45), at(10, 45)),
            class(3, at(11, 0), at(12, 0), "LAB1"),
            class(4, at(12, 0), at(13, 0), "LAB1"),
        ]);
        assert_eq!(
            status_at(&d, now(at(9, 0))),
            FriendNow::InClass {
                course: "CSE301 name".into(),
                room: Some("LTC-204".into()),
                until: at(9, 45).0
            }
        );
        assert_eq!(
            status_at(&d, now(at(10, 0))),
            FriendNow::Free {
                until: Some(at(11, 0).0)
            }
        );
        // Two-period lab: busy until the block ends.
        match status_at(&d, now(at(11, 30))) {
            FriendNow::InClass { until, .. } => assert_eq!(until, at(13, 0).0),
            other => panic!("expected InClass, got {other:?}"),
        }
        assert_eq!(
            status_at(&d, now(at(14, 0))),
            FriendNow::Free { until: None }
        );
    }

    #[test]
    fn status_respects_day_order() {
        let mut d = day(vec![]);
        d.order = DayOrder::Unknown;
        assert_eq!(status_at(&d, now(at(9, 0))), FriendNow::Unknown);
        d.order = DayOrder::NoClasses(crate::features::timetable::model::NoClassReason::Sunday);
        assert_eq!(status_at(&d, now(at(9, 0))), FriendNow::NoClasses);
        assert!(FriendNow::NoClasses.is_free());
    }

    #[test]
    fn free_together_merges_common_gaps() {
        let bell = BellSchedule::standard();
        let p = |n: u8| {
            bell.periods
                .iter()
                .find(|s| s.no == PeriodNo(n))
                .map_or((ClockTime(0), ClockTime(0)), |s| (s.start, s.end))
        };
        let (s1, e1) = p(1);
        let (s2, e2) = p(2);
        let me = day(vec![class(1, s1, e1, "A")]);
        let them = day(vec![class(2, s2, e2, "B")]);
        let together = free_together(&bell, &[&me, &them]);
        // Neither period 1 nor 2 is free; everything from period 3 on is.
        assert!(together.iter().all(|(s, _)| *s >= e2));
        assert_ne!(together.len(), 0);
        let mut unknown = day(vec![]);
        unknown.order = DayOrder::Unknown;
        assert_eq!(free_together(&bell, &[&me, &unknown]).len(), 0);
    }

    #[test]
    fn reg_numbers_are_normalised() {
        assert_eq!(normalize_reg(" 1234 56-78a "), "12345678A");
    }

    #[test]
    fn friend_timetable_maps_into_the_app_model() {
        let f = Friend {
            reg_no: "123".into(),
            nickname: "Arun".into(),
            dob: "2004-03-05".into(),
            account_id: None,
            timetable: FriendTimetable {
                slots: vec![
                    FriendSlot {
                        day: 1,
                        period: 2,
                        code: "CSE301".into(),
                    },
                    FriendSlot {
                        day: 7,
                        period: 1,
                        code: "X".into(),
                    },
                ],
                courses: vec![FriendCourse {
                    code: "CSE301".into(),
                    title: Some("DATABASE SYSTEMS".into()),
                    faculty: Some(" Rao, K ".into()),
                    venue: Some("LTC-204".into()),
                }],
                fetched_at: 5,
            },
        };
        let tt = to_timetable(&f);
        // Sunday cell dropped; room/faculty from the course table.
        assert_eq!(tt.entries.len(), 1);
        assert_eq!(tt.entries[0].room.as_deref(), Some("LTC-204"));
        assert_eq!(tt.courses[0].name, "Database Systems");
        assert_eq!(
            tt.owner,
            Owner::Friend {
                reg_no: "123".into()
            }
        );
    }
}
