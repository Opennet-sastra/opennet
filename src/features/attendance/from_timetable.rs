//! Courses for the first weeks of a semester: the timetable is out, but the
//! portal has posted no attendance yet (or still shows last semester's).
//! The courses then come from the timetable, with no hours marked. Pure rules:
//! `service::current` gathers the inputs.

use std::collections::HashSet;

use super::logic::normalize_course_code;
use super::model::AttendanceRecord;
use crate::features::timetable::logic::is_placeholder_subject;
use crate::features::timetable::model::Course;

/// Hours in the busiest course up to which the semester counts as just
/// started: only then are courses the portal hasn't listed yet added.
const EARLY_HOURS: u32 = 12;

/// Where the course rows come from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Source {
    /// The portal's own rows, with courses still missing from it added in the
    /// first weeks.
    #[default]
    Portal,
    /// The portal has no attendance at all.
    Timetable,
    /// The portal still has a finished semester's attendance.
    NewSemester,
}

/// What the attendance views show.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Current {
    pub rows: Vec<AttendanceRecord>,
    pub source: Source,
}

/// What [`current`] knows besides the portal's rows.
#[derive(Clone, Copy, Debug, Default)]
pub struct Context<'a> {
    /// Courses of the saved timetable (empty: none saved).
    pub timetable: &'a [Course],
    /// The timetable is still the finished semester's.
    pub timetable_old: bool,
    /// The portal's rows belong to a finished semester.
    pub rows_finished: bool,
    /// Codes of courses registered in a later semester than the rows.
    pub newer_codes: &'a [String],
}

/// Decides which rows to show. Without a usable timetable the portal's rows
/// are returned untouched, and real attendance is only ever replaced when the
/// timetable is clearly another semester's.
pub fn current(rows: Vec<AttendanceRecord>, ctx: &Context) -> Current {
    let portal = |rows| Current {
        rows,
        source: Source::Portal,
    };
    let planned = timetable_rows(ctx.timetable);
    if planned.is_empty() || ctx.timetable_old {
        return portal(rows);
    }
    if rows.is_empty() {
        return Current {
            rows: planned,
            source: Source::Timetable,
        };
    }
    let known: HashSet<String> = rows
        .iter()
        .flat_map(|r| [&r.course_code, &r.base_code])
        .map(|c| normalize_course_code(c))
        .collect();
    let shared = planned.iter().filter(|p| known.contains(&p.base_code));
    let shared = shared.count();

    let newer: HashSet<String> = ctx
        .newer_codes
        .iter()
        .map(|c| normalize_course_code(c))
        .collect();
    let registered_later = planned.iter().any(|p| newer.contains(&p.base_code));
    // A repeated course can be in both semesters, so not "nothing shared".
    if shared * 2 < planned.len() && (ctx.rows_finished || registered_later) {
        return Current {
            rows: planned,
            source: Source::NewSemester,
        };
    }

    // The portal lists a course once its first hour is posted. Nothing shared
    // means the two use different codes: adding would list courses twice.
    let early = rows.iter().all(|r| r.total_hours <= EARLY_HOURS);
    if ctx.rows_finished || !early || shared == 0 {
        return portal(rows);
    }
    let titles: HashSet<String> = rows
        .iter()
        .filter_map(|r| r.course_title.as_deref().map(title_key))
        .collect();
    let missing = planned.into_iter().filter(|p| {
        !known.contains(&p.base_code)
            && !p
                .course_title
                .as_deref()
                .is_some_and(|t| titles.contains(&title_key(t)))
    });
    let missing: Vec<AttendanceRecord> = missing.collect();
    portal(rows.into_iter().chain(missing).collect())
}

fn title_key(title: &str) -> String {
    title
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// One row per timetable course, no hours, each course once.
fn timetable_rows(courses: &[Course]) -> Vec<AttendanceRecord> {
    let mut seen = HashSet::new();
    courses
        .iter()
        .filter(|c| !is_placeholder_subject(&c.code))
        .filter_map(|c| {
            let base_code = normalize_course_code(&c.code);
            if base_code.is_empty() || !seen.insert(base_code.clone()) {
                return None;
            }
            let name = c.name.trim();
            Some(AttendanceRecord {
                course_code: c.code.trim().to_owned(),
                base_code,
                course_title: (!name.is_empty()).then(|| name.to_owned()),
                semester_no: None,
                total_hours: 0,
                present_hours: 0,
                absent_hours: 0,
                portal_percentage: None,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn course(code: &str, name: &str) -> Course {
        Course {
            code: code.into(),
            name: name.into(),
            ..Course::default()
        }
    }

    fn row(code: &str, total: u32) -> AttendanceRecord {
        AttendanceRecord {
            course_code: code.into(),
            base_code: code.into(),
            course_title: None,
            semester_no: Some(5),
            total_hours: total,
            present_hours: total,
            absent_hours: 0,
            portal_percentage: None,
        }
    }

    fn week() -> Vec<Course> {
        vec![
            course("SYN301", "Networks"),
            course("SYN302", "Compilers"),
            course("SYN303", "Compilers Laboratory"),
        ]
    }

    fn codes(c: &Current) -> Vec<&str> {
        c.rows.iter().map(|r| r.course_code.as_str()).collect()
    }

    #[test]
    fn no_attendance_yet_lists_the_timetable_courses() {
        let tt = week();
        let ctx = Context {
            timetable: &tt,
            ..Context::default()
        };
        let c = current(Vec::new(), &ctx);
        assert_eq!(c.source, Source::Timetable);
        assert_eq!(codes(&c), ["SYN301", "SYN302", "SYN303"]);
        assert_eq!(c.rows[0].course_title.as_deref(), Some("Networks"));
        assert!(c.rows.iter().all(|r| r.total_hours == 0));
    }

    #[test]
    fn placeholders_and_batches_of_one_course_are_not_extra_courses() {
        let tt = [
            course("SYN301-A", "Networks"),
            course("SYN 301-B", "Networks"),
            course("NIL", ""),
            course(" ", ""),
        ];
        let ctx = Context {
            timetable: &tt,
            ..Context::default()
        };
        assert_eq!(codes(&current(Vec::new(), &ctx)), ["SYN301-A"]);
    }

    #[test]
    fn without_a_usable_timetable_nothing_changes() {
        let c = current(vec![row("SYN201", 40)], &Context::default());
        assert_eq!((codes(&c), c.source), (vec!["SYN201"], Source::Portal));
        assert_eq!(current(Vec::new(), &Context::default()), Current::default());
        // Last semester's timetable must not stand in for the new courses.
        let tt = week();
        let old = Context {
            timetable: &tt,
            timetable_old: true,
            ..Context::default()
        };
        assert_eq!(current(Vec::new(), &old), Current::default());
    }

    #[test]
    fn last_semesters_attendance_gives_way_to_the_new_timetable() {
        let tt = week();
        let rows = || vec![row("SYN201", 40), row("SYN301", 38)];
        // One repeated course (SYN301) doesn't make it the same semester.
        let finished = Context {
            timetable: &tt,
            rows_finished: true,
            ..Context::default()
        };
        let c = current(rows(), &finished);
        assert_eq!(c.source, Source::NewSemester);
        assert!(c.rows.iter().all(|r| r.total_hours == 0));

        let newer = ["SYN302".to_owned()];
        let registered = Context {
            timetable: &tt,
            newer_codes: &newer,
            ..Context::default()
        };
        assert_eq!(current(rows(), &registered).source, Source::NewSemester);
    }

    #[test]
    fn real_attendance_is_never_replaced_without_proof() {
        let tt = week();
        // Codes that don't match at all, and nothing says the semester ended.
        let ctx = Context {
            timetable: &tt,
            ..Context::default()
        };
        let c = current(vec![row("XYZ1", 5)], &ctx);
        assert_eq!((codes(&c), c.source), (vec!["XYZ1"], Source::Portal));
        // Finished, and the timetable is the same semester's.
        let finished = Context {
            rows_finished: true,
            ..ctx
        };
        let c = current(vec![row("SYN301", 40), row("SYN302", 40)], &finished);
        assert_eq!(codes(&c), ["SYN301", "SYN302"]);
        assert_eq!(c.source, Source::Portal);
    }

    #[test]
    fn courses_the_portal_has_not_listed_are_added_only_early_on() {
        let tt = week();
        let ctx = Context {
            timetable: &tt,
            ..Context::default()
        };
        let c = current(vec![row("SYN302", 2)], &ctx);
        assert_eq!(codes(&c), ["SYN302", "SYN301", "SYN303"]);
        assert_eq!(c.rows[0].total_hours, 2, "posted hours stay");
        // Mid-semester the portal's list is complete.
        assert_eq!(codes(&current(vec![row("SYN302", 30)], &ctx)), ["SYN302"]);
        // The same course under another code, matched by its title.
        let mut other = row("ABC1", 2);
        other.course_title = Some("NETWORKS".into());
        let c = current(vec![row("SYN302", 2), other], &ctx);
        assert_eq!(codes(&c), ["SYN302", "ABC1", "SYN303"]);
    }
}
