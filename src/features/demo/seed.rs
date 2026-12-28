//! The demo's made-up student and friends, written through the same storage
//! the app reads. Nobody here exists: names, register numbers, marks, fees
//! and phone-book entries are invented. Dates are worked out from today, so
//! the demo always looks like the middle of a semester.

use std::collections::BTreeMap;

use chrono::{Datelike, Days, Local, NaiveDate, NaiveDateTime, NaiveTime};
use sastrakit::{
    AnnouncementRow, AttendanceLogRow, AttendanceMonthlyRow, AttendanceSummaryRow, CourseRow,
    ExamRow, FeeDueRow, GradeRow, HostelLogRow, HostelRow, InternalMarkRow, ReceiptRow, Residence,
    Resource, SemesterResultRow, Store, StudentId, StudentRecord, TimetableSlotRow,
};
use serde_json::json;

use crate::features::academic_calendar::service::{cache, dto};
use crate::features::account::model::{GoogleUser, Session};
use crate::features::auth::accounts::{self, AccountEntry, Registry};
use crate::features::faculty::service::Faculty;
use crate::features::friends::identity::{Identity, PortalDob};
use crate::features::friends::model::{Friend, FriendCourse, FriendSlot, FriendTimetable};
use crate::features::student_details::model::{DetailsInput, Gender};
use crate::ui::theme::prefs::data_dir;

/// The demo's account slot.
pub const SLOT: &str = "demo";
const SEMESTER: u8 = 5;
/// sastrakit keeps a page's hash to spot changes; the demo's never change.
const HASH: &str = "demo";

pub struct Me {
    pub reg: &'static str,
    pub name: &'static str,
}

/// Register numbers are ones no student has.
pub const ME: Me = Me {
    reg: "000000001",
    name: "Demo Student",
};
const MY_DOB: (i32, u32, u32) = (2006, 1, 1);

/// `(lat, lon)` where the demo student stands on the map (the library).
pub const MY_SPOT: (f64, f64) = (10.728_285, 79.020_022);

pub struct DemoFriend {
    /// Account id on the friends service.
    pub id: &'static str,
    pub reg: &'static str,
    pub name: &'static str,
    /// `(lat, lon)` of where they are on the map.
    pub at: (f64, f64),
    pub minutes_ago: i64,
    slots: &'static [Slot],
}

pub const FRIENDS: [DemoFriend; 2] = [
    DemoFriend {
        id: "demo-friend-1",
        reg: "000000002",
        name: "Asha (demo)",
        at: (10.728_797, 79.020_261),
        minutes_ago: 2,
        slots: &[
            (1, 1, 0),
            (1, 2, 1),
            (1, 5, 2),
            (1, 6, 4),
            (2, 1, 3),
            (2, 3, 5),
            (2, 4, 5),
            (2, 6, 1),
            (3, 2, 2),
            (3, 3, 0),
            (3, 6, 4),
            (4, 1, 1),
            (4, 3, 3),
            (4, 5, 6),
            (4, 6, 6),
            (5, 2, 4),
            (5, 3, 2),
            (5, 5, 0),
        ],
    },
    DemoFriend {
        id: "demo-friend-2",
        reg: "000000003",
        name: "Kiran (demo)",
        at: (10.728_285, 79.018_104),
        minutes_ago: 9,
        slots: &[
            (1, 2, 3),
            (1, 3, 1),
            (1, 7, 2),
            (2, 2, 0),
            (2, 3, 4),
            (2, 5, 6),
            (2, 6, 6),
            (3, 1, 1),
            (3, 2, 3),
            (3, 5, 0),
            (4, 2, 2),
            (4, 3, 5),
            (4, 4, 5),
            (4, 7, 4),
            (5, 1, 3),
            (5, 2, 0),
            (5, 6, 1),
        ],
    },
];

struct Course {
    code: &'static str,
    title: &'static str,
    credits: u32,
    lab: bool,
    faculty: &'static str,
    venue: &'static str,
    /// Of every 12 classes in a row, the ones missed (0-based).
    missed: &'static [usize],
    /// First mid-term out of 20, assignment out of 10.
    marks: Option<(f64, f64)>,
}

const COURSES: [Course; 7] = [
    Course {
        code: "CSE301",
        title: "Operating Systems",
        credits: 4,
        lab: false,
        faculty: "Dr. Meera Sample",
        venue: "SOC 201",
        missed: &[5],
        marks: Some((16.5, 9.0)),
    },
    Course {
        code: "CSE302",
        title: "Computer Networks",
        credits: 4,
        lab: false,
        faculty: "Dr. Arvind Sample",
        venue: "SOC 201",
        missed: &[],
        marks: Some((18.0, 9.5)),
    },
    Course {
        code: "CSE303",
        title: "Machine Learning",
        credits: 3,
        lab: false,
        faculty: "Dr. Leela Sample",
        venue: "SOC 204",
        missed: &[3, 9],
        marks: Some((14.0, 8.0)),
    },
    // The one below 75%, so the "attend N more" advice has something to say.
    Course {
        code: "MAT301",
        title: "Probability and Statistics",
        credits: 4,
        lab: false,
        faculty: "Dr. Naveen Sample",
        venue: "LTC 105",
        missed: &[1, 4, 7, 10],
        marks: Some((11.5, 7.5)),
    },
    Course {
        code: "CSE304",
        title: "Software Engineering",
        credits: 3,
        lab: false,
        faculty: "Ms. Divya Sample",
        venue: "SOC 204",
        missed: &[6],
        marks: Some((17.0, 9.0)),
    },
    Course {
        code: "CSE351",
        title: "Operating Systems Laboratory",
        credits: 2,
        lab: true,
        faculty: "Dr. Meera Sample",
        venue: "SOC Lab 2",
        missed: &[],
        marks: None,
    },
    Course {
        code: "CSE352",
        title: "Networks Laboratory",
        credits: 2,
        lab: true,
        faculty: "Dr. Arvind Sample",
        venue: "SOC Lab 4",
        missed: &[],
        marks: None,
    },
];

/// `(day 1 = Monday, period, index in COURSES)`.
type Slot = (u8, u8, usize);

const WEEK: [Slot; 26] = [
    (1, 1, 0),
    (1, 2, 1),
    (1, 3, 3),
    (1, 5, 2),
    (1, 6, 4),
    (2, 1, 1),
    (2, 2, 2),
    (2, 3, 5),
    (2, 4, 5),
    (2, 6, 3),
    (3, 1, 3),
    (3, 2, 0),
    (3, 3, 4),
    (3, 5, 1),
    (3, 6, 2),
    (4, 1, 2),
    (4, 2, 4),
    (4, 3, 0),
    (4, 5, 6),
    (4, 6, 6),
    (5, 1, 0),
    (5, 2, 3),
    (5, 3, 1),
    (5, 5, 4),
    (5, 6, 2),
    (5, 7, 0),
];

/// Finished semesters: `(semester, code, title, credits, grade)`.
const GRADES: [(u8, &str, &str, u32, &str); 20] = [
    (1, "MAT101", "Calculus and Matrices", 4, "A+"),
    (1, "PHY101", "Engineering Physics", 4, "A"),
    (1, "CSE101", "Problem Solving with C", 4, "S"),
    (1, "ENG101", "Technical Communication", 3, "A+"),
    (1, "CSE151", "Programming Laboratory", 2, "S"),
    (2, "MAT102", "Differential Equations", 4, "B"),
    (2, "CHY101", "Engineering Chemistry", 4, "A"),
    (2, "CSE102", "Data Structures", 4, "A+"),
    (2, "EEE101", "Basic Electronics", 3, "A"),
    (2, "CSE152", "Data Structures Laboratory", 2, "S"),
    (3, "MAT201", "Discrete Mathematics", 4, "A"),
    (3, "CSE201", "Object Oriented Programming", 4, "S"),
    (3, "CSE202", "Digital Design", 3, "A+"),
    (3, "CSE203", "Computer Organisation", 4, "A"),
    (3, "CSE251", "Java Laboratory", 2, "S"),
    (4, "CSE204", "Design of Algorithms", 4, "A+"),
    (4, "CSE205", "Database Systems", 4, "S"),
    (4, "CSE206", "Theory of Computation", 4, "A"),
    (4, "MAT202", "Linear Algebra", 3, "A+"),
    (4, "CSE252", "Database Laboratory", 2, "S"),
];

/// Writes the whole demo into the data folder now in force (the demo's).
pub fn fill(now: NaiveDateTime) -> Result<(), String> {
    let base = data_dir().ok_or("no folder for the demo")?;
    let kit_dir = accounts::slot_dirs(&base, SLOT).1;
    let kit = super::open_kit(&kit_dir)?;
    let plan = Plan::around(now.date());
    let student = write_portal(kit.store(), &plan, now).map_err(|e| e.to_string())?;
    debug_assert!(kit.store().student(ME.reg).is_ok_and(|s| s.is_some()));
    drop(kit);

    // Opened again, now that a student is stored: signed in.
    let kit = super::open_kit(&kit_dir)?;
    crate::features::student_details::service::save(
        &kit,
        &DetailsInput {
            residence: Residence::Hosteler,
            gender: Gender::Male,
            dob: NaiveDate::from_ymd_opt(MY_DOB.0, MY_DOB.1, MY_DOB.2),
        },
    )?;
    debug_assert_eq!(kit.student_id(), Some(student));
    accounts::save(&Registry {
        active: SLOT.to_owned(),
        accounts: vec![AccountEntry {
            id: SLOT.to_owned(),
            reg_no: ME.reg.to_owned(),
            name: Some(ME.name.to_owned()),
        }],
        return_to: None,
    });

    crate::features::account::service::save_session(&session());
    write_friends()?;
    write_calendar(&plan).map_err(|e| format!("{e:?}"))?;
    write_mess(&base, &plan)?;
    write_faculty(&base)
}

/// The demo's stand-in for a Google sign-in.
pub fn session() -> Session {
    Session {
        access_token: "demo".to_owned(),
        refresh_token: "demo".to_owned(),
        // Never due for a refresh.
        expires_at: i64::from(i32::MAX),
        user: GoogleUser {
            id: "demo-me".to_owned(),
            email: format!("{}@sastra.ac.in", ME.reg),
            name: ME.name.to_owned(),
            avatar_url: None,
        },
    }
}

/// A demo friend's timetable, in place of the parent portal's.
pub fn friend_timetable(reg: &str) -> Option<FriendTimetable> {
    let friend = FRIENDS.iter().find(|f| f.reg == reg.trim())?;
    Some(FriendTimetable {
        slots: friend
            .slots
            .iter()
            .map(|&(day, period, c)| FriendSlot {
                day,
                period,
                code: COURSES[c].code.to_owned(),
            })
            .collect(),
        courses: COURSES
            .iter()
            .map(|c| FriendCourse {
                code: c.code.to_owned(),
                title: Some(c.title.to_owned()),
                faculty: Some(c.faculty.to_owned()),
                venue: Some(c.venue.to_owned()),
            })
            .collect(),
        fetched_at: Local::now().timestamp(),
    })
}

// ── Dates ────────────────────────────────────────────────────────────────────

fn plus(date: NaiveDate, days: u64) -> NaiveDate {
    date.checked_add_days(Days::new(days)).unwrap_or(date)
}

fn minus(date: NaiveDate, days: u64) -> NaiveDate {
    date.checked_sub_days(Days::new(days)).unwrap_or(date)
}

/// The semester around `today`: ten weeks done, seven to go.
struct Plan {
    today: NaiveDate,
    /// Monday of this week.
    monday: NaiveDate,
    start: NaiveDate,
    /// The last class day, a Friday.
    end: NaiveDate,
}

enum Day {
    Classes,
    Holiday(&'static str),
    Cia(&'static str),
    Weekend,
}

impl Plan {
    fn around(today: NaiveDate) -> Self {
        let monday = minus(today, u64::from(today.weekday().num_days_from_monday()));
        let start = minus(monday, 70);
        Self {
            today,
            monday,
            start,
            end: plus(start, 16 * 7 + 4),
        }
    }

    /// The holiday already past, and the one coming up.
    fn holidays(&self) -> [(NaiveDate, &'static str); 2] {
        [
            (plus(self.start, 18), "Sample Festival"),
            (plus(self.monday, 9), "Sample Holiday"),
        ]
    }

    /// First day of the two test weeks; each runs Monday to Friday.
    fn cias(&self) -> [(NaiveDate, &'static str); 2] {
        [
            (plus(self.start, 28), "CIA I"),
            (plus(self.monday, 14), "CIA II"),
        ]
    }

    fn day(&self, date: NaiveDate) -> Day {
        if date.weekday().num_days_from_monday() > 4 {
            return Day::Weekend;
        }
        if let Some((_, name)) = self.holidays().into_iter().find(|(d, _)| *d == date) {
            return Day::Holiday(name);
        }
        for (first, name) in self.cias() {
            if date >= first && date <= plus(first, 4) {
                return Day::Cia(name);
            }
        }
        Day::Classes
    }
}

fn ymd(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

fn at(hour: u32, minute: u32) -> Option<NaiveTime> {
    NaiveTime::from_hms_opt(hour, minute, 0)
}

// ── Portal data ──────────────────────────────────────────────────────────────

type Stored<T> = Result<T, sastrakit::StorageError>;

fn write_portal(store: &Store, plan: &Plan, now: NaiveDateTime) -> Stored<StudentId> {
    let record = StudentRecord {
        reg_number: ME.reg.to_owned(),
        name: Some(ME.name.to_owned()),
        program: Some("B.Tech. Computer Science & Engineering".to_owned()),
        school: Some("School of Computing".to_owned()),
        department: Some("Computer Science and Engineering".to_owned()),
        current_semester: Some(SEMESTER),
        residence: Some(Residence::Hosteler),
    };
    let me = store.upsert_student(&record)?;
    store.replace_profile(me, &record, HASH)?;
    write_academics(store, me)?;
    write_attendance(store, me, plan, now)?;
    write_exams(store, me, plan)?;
    write_hostel_and_fees(store, me, plan)?;
    write_news(store, plan)?;
    Ok(me)
}

fn write_academics(store: &Store, me: StudentId) -> Stored<()> {
    let semester = Some(SEMESTER);
    let courses: Vec<CourseRow> = COURSES
        .iter()
        .map(|c| CourseRow {
            course_code: c.code.to_owned(),
            course_title: Some(c.title.to_owned()),
            credits: Some(c.credits),
            category: Some("core".to_owned()),
            section: Some("A".to_owned()),
            faculty_name: Some(c.faculty.to_owned()),
            ..CourseRow::default()
        })
        .collect();
    store.replace_courses(me, semester, &courses, HASH)?;

    let slots: Vec<TimetableSlotRow> = WEEK
        .iter()
        .map(|&(day_of_week, period_no, c)| TimetableSlotRow {
            course_code: COURSES[c].code.to_owned(),
            course_title: Some(COURSES[c].title.to_owned()),
            day_of_week,
            period_no,
            venue: Some(COURSES[c].venue.to_owned()),
            faculty_name: Some(COURSES[c].faculty.to_owned()),
        })
        .collect();
    store.replace_timetable(me, semester, &slots, HASH)?;

    let mut marks = Vec::new();
    for c in &COURSES {
        let Some((mid, assignment)) = c.marks else {
            continue;
        };
        for (component, got, max) in [
            ("1st MID-TERM TEST", Some(mid), 20.0),
            ("2nd MID-TERM TEST", None, 20.0),
            ("3rd MID-TERM TEST", None, 20.0),
            ("ASSIGNMENT/SEMINAR/QUIZ", Some(assignment), 10.0),
        ] {
            marks.push(InternalMarkRow {
                course_code: c.code.to_owned(),
                course_title: Some(c.title.to_owned()),
                component: component.to_owned(),
                raw_text: got.map_or_default(|m| format!("{m:.2}")),
                marks_obtained: got,
                max_marks: Some(max),
            });
        }
    }
    store.replace_internal_marks(me, semester, &marks, HASH)?;

    let grades: Vec<GradeRow> = GRADES
        .iter()
        .map(|&(semester_no, code, title, credits, grade)| GradeRow {
            course_code: code.to_owned(),
            course_title: Some(title.to_owned()),
            semester_no,
            exam_session: String::new(),
            grade: grade.to_owned(),
            credits: Some(credits),
            cia_marks: None,
        })
        .collect();
    store.replace_grades(me, &grades, HASH)?;
    store.replace_semester_results(me, &results(), HASH)?;
    Ok(())
}

/// SGPA of each finished semester and the CGPA so far, from [`GRADES`].
fn results() -> Vec<SemesterResultRow> {
    let points = |grade: &str| match grade {
        "S" => 10,
        "A+" => 9,
        "A" => 8,
        _ => 7,
    };
    // (credits, credits × points)
    let sum = |keep: &dyn Fn(u8) -> bool| {
        GRADES
            .iter()
            .filter(|g| keep(g.0))
            .fold((0u32, 0u32), |(c, p), g| (c + g.3, p + g.3 * points(g.4)))
    };
    let average = |(credits, total): (u32, u32)| {
        (f64::from(total) / f64::from(credits) * 100.0).round() / 100.0
    };
    (1..SEMESTER)
        .map(|n| SemesterResultRow {
            semester_no: n,
            sgpa: Some(average(sum(&|s| s == n))),
            cgpa: Some(average(sum(&|s| s <= n))),
        })
        .collect()
}

/// Every class so far, and the totals that follow from them.
fn write_attendance(store: &Store, me: StudentId, plan: &Plan, now: NaiveDateTime) -> Stored<()> {
    let mut held = [0usize; COURSES.len()];
    let mut missed = [0u32; COURSES.len()];
    let mut logs = Vec::new();
    // Today's classes show up once the day is over.
    let until = if now.time() >= at(18, 0).unwrap_or_default() {
        plus(plan.today, 1)
    } else {
        plan.today
    };
    for date in plan.start.iter_days().take_while(|d| *d < until) {
        if !matches!(plan.day(date), Day::Classes) {
            continue;
        }
        let weekday = date.weekday().number_from_monday();
        for &(_, period_no, c) in WEEK.iter().filter(|s| u32::from(s.0) == weekday) {
            let absent = COURSES[c].missed.contains(&(held[c] % 12));
            held[c] += 1;
            missed[c] += u32::from(absent);
            logs.push(AttendanceLogRow {
                log_date: date,
                period_no,
                course_code: Some(COURSES[c].code.to_owned()),
                status: if absent { "A" } else { "P" }.to_owned(),
            });
        }
    }
    let summary: Vec<AttendanceSummaryRow> = COURSES
        .iter()
        .zip(held.iter().zip(missed))
        .map(|(c, (&total, absent))| {
            let total = u32::try_from(total).unwrap_or(0);
            let present = total - absent;
            AttendanceSummaryRow {
                course_code: c.code.to_owned(),
                course_title: Some(c.title.to_owned()),
                total_hours: total,
                present_hours: present,
                absent_hours: absent,
                portal_percentage: (total > 0)
                    .then(|| (f64::from(present) / f64::from(total) * 100.0).round()),
            }
        })
        .collect();
    let mut months: Vec<AttendanceMonthlyRow> = Vec::new();
    for log in &logs {
        let month = log.log_date.format("%Y-%m").to_string();
        if months.last().is_none_or(|m| m.month != month) {
            months.push(AttendanceMonthlyRow {
                month,
                ..AttendanceMonthlyRow::default()
            });
        }
        if let Some(m) = months.last_mut() {
            if log.status == "A" {
                m.absent_hours += 1;
            } else {
                m.present_hours += 1;
            }
        }
    }
    store.replace_attendance_summary(me, Some(SEMESTER), &summary, HASH)?;
    store.replace_attendance_logs(me, &logs, HASH)?;
    store.replace_attendance_monthly(me, &months, HASH)?;
    Ok(())
}

fn write_exams(store: &Store, me: StudentId, plan: &Plan) -> Stored<()> {
    let cia = plan.cias()[1].0;
    let finals = plus(plan.end, 10);
    let mut rows = Vec::new();
    for (i, c) in (0u64..).zip(COURSES.iter().filter(|c| !c.lab)) {
        let row = |exam_type: &str, date, from: (u32, u32), to: (u32, u32), venue: &str| ExamRow {
            course_code: c.code.to_owned(),
            course_title: Some(c.title.to_owned()),
            exam_type: exam_type.to_owned(),
            exam_date: Some(date),
            start_time: at(from.0, from.1),
            end_time: at(to.0, to.1),
            session_label: Some("FN".to_owned()),
            venue: Some(venue.to_owned()),
            seat: None,
            status_note: None,
        };
        rows.push(row("CIA II", plus(cia, i), (9, 0), (10, 30), c.venue));
        // Every other day, from a Monday; the weekend falls after the third.
        let gap = i * 2 + u64::from(i > 2);
        rows.push(row(
            "End Semester",
            plus(finals, gap),
            (10, 0),
            (13, 0),
            "Exam Hall 1",
        ));
    }
    store.replace_exam_schedule(me, Some(SEMESTER), &rows, HASH)?;
    Ok(())
}

fn write_hostel_and_fees(store: &Store, me: StudentId, plan: &Plan) -> Stored<()> {
    store.replace_hostel(
        me,
        Some(&HostelRow {
            hostel_name: Some("Vinaya Hostel".to_owned()),
            room_no: Some("214".to_owned()),
            mess_name: Some("Boys Mess".to_owned()),
            allocated_on: Some(plan.start),
        }),
        HASH,
    )?;
    let nights: Vec<HostelLogRow> = plan
        .start
        .iter_days()
        .take_while(|d| *d < plan.today)
        .zip(1u32..)
        .map(|(log_date, n)| HostelLogRow {
            log_date,
            log_time: at(21, n % 20),
            direction: if n % 23 == 0 { "Absent" } else { "Present" }.to_owned(),
        })
        .collect();
    store.replace_hostel_logs(me, &nights, HASH)?;

    let due = |key: &str, source: &str, category: &str, title: &str, rupees: i64, days| FeeDueRow {
        demand_key: format!("demo:{key}"),
        source: Some(source.to_owned()),
        category: Some(category.to_owned()),
        fee_type: title.to_owned(),
        academic_year: None,
        amount_paise: rupees * 100,
        paid_paise: None,
        due_date: Some(plus(plan.today, days)),
        status: Some("pending".to_owned()),
        semester: Some(i64::from(SEMESTER)),
    };
    store.replace_fee_dues(
        me,
        Resource::FeeDuesSastra,
        &[due("exam", "sastra", "exam", "Examination Fees", 1_850, 6)],
        HASH,
    )?;
    store.replace_fee_dues(
        me,
        Resource::FeeDuesHostel,
        &[due("mess", "hostel", "mess", "Mess Fee", 12_500, 15)],
        HASH,
    )?;
    let receipt =
        |no: &str, source: &str, category: &str, title: &str, rupees: i64, ago| ReceiptRow {
            receipt_no: no.to_owned(),
            paid_on: Some(minus(plan.today, ago)),
            fee_type: Some(title.to_owned()),
            mode: Some("Online".to_owned()),
            amount_paise: rupees * 100,
            source: Some(source.to_owned()),
            category: Some(category.to_owned()),
            semester: Some(i64::from(SEMESTER)),
        };
    store.replace_payment_receipts(
        me,
        &[
            receipt("DEMO-0003", "hostel", "mess", "Mess Fee", 12_500, 34),
            receipt("DEMO-0002", "hostel", "hostel", "Lodging", 22_000, 68),
            receipt("DEMO-0001", "sastra", "tuition", "Tuition Fees", 60_000, 75),
        ],
        HASH,
    )?;
    Ok(())
}

fn write_news(store: &Store, plan: &Plan) -> Stored<()> {
    let item = |n: u32, kind: &str, title: &str, ago| AnnouncementRow {
        // A link is the item's id, so each needs its own.
        url: format!("https://www.sastra.edu/#demo-{n}"),
        kind: kind.to_owned(),
        title: title.to_owned(),
        published_on: Some(minus(plan.today, ago)),
    };
    let academic = crate::features::updates::service::KIND_ACADEMIC;
    store.replace_announcements(
        &[
            item(1, academic, "Sample: CIA II timetable published", 2),
            item(2, academic, "Sample: Registration for electives opens", 9),
            item(3, "news", "Sample: Inter-college coding contest", 4),
            item(4, "news", "Sample: Library open late during tests", 12),
        ],
        HASH,
    )?;
    Ok(())
}

// ── The app's own files ──────────────────────────────────────────────────────

fn write_friends() -> Result<(), String> {
    let friends: Vec<Friend> = FRIENDS
        .iter()
        .map(|f| Friend {
            reg_no: f.reg.to_owned(),
            nickname: f.name.to_owned(),
            dob: "2006-01-01".to_owned(),
            timetable: friend_timetable(f.reg).unwrap_or_default(),
            account_id: Some(f.id.to_owned()),
        })
        .collect();
    crate::features::friends::store::save(&friends)?;
    crate::features::friends::identity::save(&Identity {
        default_reg: Some(ME.reg.to_owned()),
        dobs: vec![PortalDob {
            reg_no: ME.reg.to_owned(),
            dob: format!("{}-{:02}-{:02}", MY_DOB.0, MY_DOB.1, MY_DOB.2),
            checked: true,
        }],
    })
}

fn write_calendar(
    plan: &Plan,
) -> Result<(), crate::features::academic_calendar::service::CalendarError> {
    let track = dto::TrackDto {
        id: "btech".to_owned(),
        campus: "thanjavur".to_owned(),
        label: "B.Tech (sample)".to_owned(),
        audience: "Engineering & Technology".to_owned(),
        first_year: false,
        sort_order: 10,
    };
    let mut taught = 0;
    let days = plan
        .start
        .iter_days()
        .take_while(|d| *d <= plan.end)
        .map(|date| {
            let (kind, label) = match plan.day(date) {
                Day::Classes => ("instructional", None),
                Day::Holiday(name) => ("holiday", Some(name)),
                Day::Cia(name) => ("no_classes", Some(name)),
                Day::Weekend => ("no_classes", None),
            };
            let class_day = kind == "instructional";
            taught += i16::from(class_day);
            dto::DayDto {
                date: ymd(date),
                kind: kind.to_owned(),
                follows_weekday: None,
                instructional_day_no: class_day.then_some(taught),
                label: label.map(str::to_owned),
            }
        })
        .collect();
    let mut events = Vec::new();
    let mut event = |title: &str, category: &str, from: NaiveDate, to: NaiveDate| {
        events.push(dto::EventDto {
            id: i64::try_from(events.len()).unwrap_or(0) + 1,
            title: title.to_owned(),
            category: category.to_owned(),
            starts_on: ymd(from),
            ends_on: ymd(to),
            note: None,
        });
    };
    event("Classes begin", "academic", plan.start, plan.start);
    for (date, name) in plan.holidays() {
        event(name, "holiday", date, date);
    }
    for (first, name) in plan.cias() {
        event(name, "academic", first, plus(first, 4));
    }
    let fest = plus(plan.monday, 25);
    event("Sample Tech Fest", "fest", fest, plus(fest, 1));
    event("Last day of classes", "academic", plan.end, plan.end);
    // July to December is the odd semester, January to June the even one.
    let odd = plan.start.month() >= 6;
    let year = plan.start.year() - i32::from(!odd);
    let entry = cache::CachedBundle {
        fetched_at: Local::now().timestamp(),
        track: track.clone(),
        bundle: dto::BundleDto {
            revision: "demo".to_owned(),
            days,
            events,
            semesters: vec![dto::SemesterDto {
                academic_year: format!("{year}-{:02}", (year + 1) % 100),
                term: if odd { "odd" } else { "even" }.to_owned(),
                starts_on: ymd(plan.start),
                ends_on: ymd(plan.end),
            }],
        },
    };
    cache::save_tracks(&[track])?;
    cache::save_bundle(&entry)
}

const BREAKFASTS: [&[&str]; 4] = [
    &["Idli", "Sambar", "Coconut chutney", "Tea / Coffee"],
    &["Dosa", "Tomato chutney", "Sambar", "Tea / Coffee"],
    &["Pongal", "Vada", "Chutney", "Tea / Coffee"],
    &["Poori", "Potato masala", "Bread and jam", "Tea / Coffee"],
];
const LUNCHES: [&[&str]; 3] = [
    &["Rice", "Sambar", "Beans poriyal", "Rasam", "Curd"],
    &["Vegetable biryani", "Onion raita", "Rice", "Rasam", "Curd"],
    &["Rice", "Dal", "Cabbage poriyal", "Rasam", "Buttermilk"],
];
const SNACKS: [&[&str]; 3] = [
    &["Samosa", "Tea / Coffee"],
    &["Sundal", "Tea / Coffee"],
    &["Biscuits", "Tea / Coffee"],
];
const DINNERS: [&[&str]; 4] = [
    &["Chapati", "Vegetable kurma", "Rice", "Curd", "Banana"],
    &["Fried rice", "Gobi manchurian", "Curd rice"],
    &["Parotta", "Chana masala", "Rice", "Curd"],
    &["Lemon rice", "Papad", "Curd rice", "Payasam"],
];

fn write_mess(base: &std::path::Path, plan: &Plan) -> Result<(), String> {
    let dir = base.join("mess");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut menu = Vec::new();
    for (week, parity) in ["odd", "even"].into_iter().enumerate() {
        for weekday in 1..=7usize {
            let n = weekday + week * 2;
            for (meal, choices) in [
                ("breakfast", BREAKFASTS.as_slice()),
                ("lunch", LUNCHES.as_slice()),
                ("snacks", SNACKS.as_slice()),
                ("dinner", DINNERS.as_slice()),
            ] {
                let items: Vec<_> = choices[n % choices.len()]
                    .iter()
                    .map(|name| json!({ "name": name, "diet": "veg" }))
                    .collect();
                menu.push(json!({
                    "parity": parity, "weekday": weekday, "meal": meal, "items": items,
                }));
            }
        }
    }
    let times = json!({
        "breakfast": ["07:15", "08:45"], "lunch": ["11:45", "13:45"],
        "snacks": ["16:45", "17:45"], "dinner": ["19:15", "20:45"],
    });
    let mut directory = Vec::new();
    for (id, name, word) in [
        ("boys_mess", "Boys Mess", "boys"),
        ("girls_mess", "Girls Mess", "girls"),
    ] {
        let bundle = json!({
            "revision": ymd(plan.start),
            "mess": { "id": id },
            "timings": { "regular": times, "holiday": times },
            "anchors": [{ "monday": ymd(plan.monday), "parity": "odd" }],
            "menu": menu,
        });
        std::fs::write(dir.join(format!("{id}.json")), bundle.to_string())
            .map_err(|e| e.to_string())?;
        directory.push(json!({ "id": id, "name": name, "mess_keywords": [word] }));
    }
    std::fs::write(
        dir.join("directory.json"),
        serde_json::Value::from(directory).to_string(),
    )
    .map_err(|e| e.to_string())
}

fn write_faculty(base: &std::path::Path) -> Result<(), String> {
    let mut taught: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for c in COURSES.iter().filter(|c| !c.lab) {
        taught
            .entry(c.faculty)
            .or_default()
            .push(c.title.to_owned());
    }
    let mut members: Vec<Faculty> = taught
        .into_iter()
        .zip(1..)
        .map(|((name, areas), n)| Faculty {
            id: format!("DEMO{n}"),
            name: name.to_owned(),
            designation: if name.starts_with("Dr.") {
                "Associate Professor"
            } else {
                "Assistant Professor"
            }
            .to_owned(),
            department: "Computer Science and Engineering".to_owned(),
            school: "School of Computing".to_owned(),
            email: Some(format!("demo{n}@example.com")),
            photo_url: None,
            qualifications: vec!["Ph.D. (sample)".to_owned()],
            areas_of_interest: areas,
            orcid_url: None,
            source_url: "https://www.sastra.edu/".to_owned(),
        })
        .collect();
    crate::features::faculty::service::sort_by_position(&mut members);
    crate::features::faculty::service::save(&crate::features::faculty::service::Directory {
        members: std::sync::Arc::new(members),
        fetched_at: Local::now().timestamp(),
    })?;
    debug_assert!(base.join("faculty").is_dir());
    Ok(())
}
