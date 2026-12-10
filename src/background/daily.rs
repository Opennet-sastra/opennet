//! End-of-day attendance: which of today's classes were marked present,
//! absent, or not updated on the portal yet.
//!
//! Statuses are the ones the attendance screen shows (your OD and
//! manual-absent marks applied), so the notification never disagrees with
//! the app. Nothing is sent on a day the portal has not marked a single hour
//! (holidays, exam days, a cancelled working day, or the portal running
//! late): "0 present, 6 not updated" would only be noise.
//!
//! The timetable changes every semester and the saved one can lag behind
//! (the app not opened since). When none of the hours the portal marked is a
//! course the timetable plans today, the timetable is taken to be stale and
//! only the portal's own hours count.

use super::notice::{Channel, Notice, DAILY_ID};
use crate::features::attendance::model::HourStatus;

/// One of today's classes from the timetable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planned {
    pub period: u8,
    pub course: String,
    pub code: Option<String>,
}

/// One hour of today's attendance grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marked {
    pub period: u8,
    /// After your OD / manual-absent marks (what the attendance screen shows).
    pub status: HourStatus,
    /// Whether the portal itself marked this hour (present or absent).
    pub from_portal: bool,
    /// Course the portal (or timetable) gives for this hour.
    pub course: Option<String>,
    pub code: Option<String>,
}

/// Letters and digits only, lowercased: "CS 204" = "cs204".
fn norm(s: &str) -> String {
    s.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn same_course(plan: &Planned, mark: &Marked) -> bool {
    let codes = plan.code.as_deref().zip(mark.code.as_deref());
    if let Some((a, b)) = codes.filter(|(a, b)| !norm(a).is_empty() && !norm(b).is_empty()) {
        return norm(a) == norm(b);
    }
    let names = [Some(plan.course.as_str()), plan.code.as_deref()];
    let marks = [mark.course.as_deref(), mark.code.as_deref()];
    names.iter().flatten().any(|n| {
        let n = norm(n);
        !n.is_empty() && marks.iter().flatten().any(|m| norm(m) == n)
    })
}

/// Whether the timetable describes today: some hour the portal marked (with
/// a course) is a course the timetable plans today. Nothing to compare (no
/// timetable, or the portal gives no courses) counts as fitting.
fn timetable_fits(planned: &[Planned], marked: &[Marked]) -> bool {
    let mut named = marked
        .iter()
        .filter(|m| m.from_portal && (m.course.is_some() || m.code.is_some()))
        .peekable();
    if planned.is_empty() || named.peek().is_none() {
        return true;
    }
    named.any(|m| planned.iter().any(|p| same_course(p, m)))
}

/// Today's tally in hours; course names are listed once each, in period order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DaySummary {
    pub present: u32,
    pub absent_hours: u32,
    pub absent: Vec<String>,
    pub not_updated_hours: u32,
    pub not_updated: Vec<String>,
}

fn push_once(list: &mut Vec<String>, name: &str) {
    if !list.iter().any(|n| n == name) {
        list.push(name.to_owned());
    }
}

/// Tallies today's hours. A planned class with no mark is "not updated"; a
/// mark outside the timetable (extra class, or no timetable cached) still
/// counts. `None` unless the portal marked at least one hour today.
pub fn summarize(planned: &[Planned], marked: &[Marked]) -> Option<DaySummary> {
    if !marked.iter().any(|m| m.from_portal) {
        return None;
    }
    let planned = if timetable_fits(planned, marked) {
        planned
    } else {
        &[]
    };
    let mut periods: Vec<u8> = planned.iter().map(|p| p.period).collect();
    periods.extend(
        marked
            .iter()
            .filter(|m| m.status != HourStatus::NotScheduled)
            .map(|m| m.period),
    );
    periods.sort_unstable();
    periods.dedup();

    let mut summary = DaySummary::default();
    for period in periods {
        let plan = planned.iter().find(|p| p.period == period);
        let mark = marked.iter().find(|m| m.period == period);
        // The portal's own course for a marked hour wins over the timetable.
        let name = mark
            .filter(|m| m.status != HourStatus::NotScheduled)
            .and_then(|m| m.course.as_deref())
            .or_else(|| plan.map(|p| p.course.as_str()))
            .unwrap_or("A class");
        match mark.map(|m| m.status) {
            Some(HourStatus::Present) => summary.present += 1,
            Some(HourStatus::Absent) => {
                summary.absent_hours += 1;
                push_once(&mut summary.absent, name);
            }
            Some(HourStatus::NotScheduled) | None => {
                summary.not_updated_hours += 1;
                push_once(&mut summary.not_updated, name);
            }
        }
    }
    let empty = summary.present == 0 && summary.absent.is_empty() && summary.not_updated.is_empty();
    (!empty).then_some(summary)
}

/// "Today: 4 present · 1 absent · 2 not updated" (hours) + the course names.
pub fn notice(summary: &DaySummary) -> Notice {
    let mut parts = vec![format!("{} present", summary.present)];
    if summary.absent_hours > 0 {
        parts.push(format!("{} absent", summary.absent_hours));
    }
    if summary.not_updated_hours > 0 {
        parts.push(format!("{} not updated", summary.not_updated_hours));
    }
    let mut body = Vec::new();
    if !summary.absent.is_empty() {
        body.push(format!("Absent: {}", summary.absent.join(", ")));
    }
    if !summary.not_updated.is_empty() {
        body.push(format!(
            "Not updated yet: {}",
            summary.not_updated.join(", ")
        ));
    }
    if body.is_empty() {
        body.push("Present in every class today.".to_owned());
    }
    Notice {
        id: DAILY_ID,
        channel: Channel::Attendance,
        title: format!("Today: {}", parts.join(" · ")),
        body: body.join("\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(period: u8, course: &str) -> Planned {
        Planned {
            period,
            course: course.into(),
            code: None,
        }
    }

    fn mark(period: u8, status: HourStatus) -> Marked {
        Marked {
            period,
            status,
            from_portal: status != HourStatus::NotScheduled,
            course: None,
            code: None,
        }
    }

    #[test]
    fn present_absent_and_not_updated() {
        let planned = [
            plan(1, "DBMS"),
            plan(2, "OS"),
            plan(3, "OS"),
            plan(5, "Networks"),
        ];
        let marked = [
            mark(1, HourStatus::Present),
            mark(2, HourStatus::Absent),
            mark(3, HourStatus::Absent),
        ];
        let s = summarize(&planned, &marked).unwrap();
        assert_eq!(s.present, 1);
        assert_eq!(s.absent, vec!["OS"]);
        assert_eq!(s.not_updated, vec!["Networks"]);
        let n = notice(&s);
        assert_eq!(n.title, "Today: 1 present · 2 absent · 1 not updated");
        assert_eq!(n.body, "Absent: OS\nNot updated yet: Networks");
    }

    #[test]
    fn nothing_today_is_silent() {
        assert_eq!(summarize(&[], &[]), None);
        assert_eq!(summarize(&[], &[mark(1, HourStatus::NotScheduled)]), None);
        // Timetable says classes, portal marked nothing: not worth a notification.
        assert_eq!(summarize(&[plan(1, "DBMS"), plan(2, "OS")], &[]), None);
        // Only your own manual absent, nothing from the portal yet: silent too.
        let manual = Marked {
            period: 1,
            status: HourStatus::Absent,
            from_portal: false,
            course: None,
            code: None,
        };
        assert_eq!(summarize(&[plan(1, "DBMS")], &[manual]), None);
    }

    #[test]
    fn od_counts_as_present_and_portal_course_wins() {
        let planned = [plan(1, "DBMS"), plan(2, "OS")];
        let marked = [
            // Portal absent, you marked OD: the screen shows present.
            Marked {
                period: 1,
                status: HourStatus::Present,
                from_portal: true,
                course: Some("DBMS".into()),
                code: None,
            },
            // Portal says this hour was Maths (substitution), not the timetable's OS.
            Marked {
                period: 2,
                status: HourStatus::Absent,
                from_portal: true,
                course: Some("Maths".into()),
                code: None,
            },
        ];
        let s = summarize(&planned, &marked).unwrap();
        assert_eq!(s.present, 1);
        assert_eq!(s.absent, vec!["Maths"]);
    }

    #[test]
    fn marks_without_timetable_still_count() {
        let marked = [Marked {
            period: 2,
            status: HourStatus::Absent,
            from_portal: true,
            course: Some("Maths".into()),
            code: None,
        }];
        let s = summarize(&[], &marked).unwrap();
        assert_eq!(s.absent, vec!["Maths"]);
        assert_eq!(
            notice(&DaySummary {
                present: 3,
                ..Default::default()
            })
            .body,
            "Present in every class today."
        );
    }

    fn portal(period: u8, status: HourStatus, name: &str, code: &str) -> Marked {
        Marked {
            period,
            status,
            from_portal: true,
            course: Some(name.into()),
            code: Some(code.into()),
        }
    }

    fn planned_code(period: u8, name: &str, code: &str) -> Planned {
        Planned {
            period,
            course: name.into(),
            code: Some(code.into()),
        }
    }

    #[test]
    fn last_semesters_timetable_is_ignored() {
        // Saved timetable: last semester. Portal: this semester's courses.
        let planned = [
            planned_code(1, "Old Course A", "CSE201"),
            planned_code(2, "Old Course B", "CSE202"),
            planned_code(3, "Old Course C", "CSE203"),
        ];
        let marked = [
            portal(1, HourStatus::Present, "Compilers", "CSE301"),
            portal(2, HourStatus::Absent, "Networks", "CSE302"),
        ];
        let s = summarize(&planned, &marked).unwrap();
        assert_eq!((s.present, s.absent_hours), (1, 1));
        assert_eq!(s.absent, vec!["Networks"]);
        // No "not updated: Old Course C".
        assert_eq!(s.not_updated, Vec::<String>::new());
    }

    #[test]
    fn current_timetable_still_lists_not_updated() {
        // Codes match even when the two pages spell the name differently.
        let planned = [
            planned_code(1, "COMPILER DESIGN", "CSE 301"),
            planned_code(2, "Networks", "CSE302"),
        ];
        let marked = [portal(1, HourStatus::Present, "Compiler Design", "CSE301")];
        let s = summarize(&planned, &marked).unwrap();
        assert_eq!(s.not_updated, vec!["Networks"]);
    }

    #[test]
    fn holiday_and_cancelled_day_are_silent() {
        // Semester holiday: the old timetable still plans classes by
        // weekday, the portal marks nothing.
        let planned = [planned_code(1, "Compilers", "CSE301")];
        assert_eq!(summarize(&planned, &[]), None);
        // Working day cancelled at short notice: the portal shows the
        // hours, none marked.
        let unmarked = [
            mark(1, HourStatus::NotScheduled),
            mark(2, HourStatus::NotScheduled),
        ];
        assert_eq!(summarize(&planned, &unmarked), None);
    }
}
