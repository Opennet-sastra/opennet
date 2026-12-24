//! The app's pop-ups and the screens around them, with made-up data. Pop-ups
//! are laid out in the page here (see `EXTRA_CSS`) instead of over it.

use dioxus::prelude::*;

use super::{grades_fixture, Specimen};
use crate::background::class_alerts::{ClassAlert, CourseChoice};
use crate::features::academic_calendar::model as cal;
use crate::features::academic_calendar::ui as cal_ui;
use crate::features::attendance::bunk_planner::model as bunk;
use crate::features::attendance::model as att;
use crate::features::attendance::overrides::model::{AbsenceReason, HourKey};
use crate::features::attendance::ui as att_ui;
use crate::features::mess::model as mess;
use crate::features::timetable::logic::SplitChoice;
use crate::features::timetable::model::{
    ClockTime, Course, DayOrder, LocalDate, PeriodNo, Weekday,
};
use crate::features::timetable::ui as tt_ui;

/// A pop-up takes its place in the page, without its scrim or entrance.
pub(super) const EXTRA_CSS: &str = ".gal .ui-sheet__scrim{position:static;display:block;background:none;animation:none}.gal .ui-sheet{animation:none;margin:0 auto;max-height:none}.gal .ui-sheet__body{overflow:visible}.gal .mw-head{position:static}.gal .ui-sheet--bottom::after{display:none}";

const LONG: &str = "Engineering Thermodynamics and Heat Transfer Laboratory";

fn day(d: u8) -> LocalDate {
    LocalDate {
        year: 2026,
        month: 12,
        day: d,
    }
}

fn course(code: &str, name: &str) -> Course {
    Course {
        code: code.into(),
        name: name.into(),
        ..Course::default()
    }
}

fn courses() -> Vec<Course> {
    vec![
        course("CSE301", "Design and Analysis of Algorithms"),
        course("MEC204L", LONG),
        course("ENG101", "English"),
    ]
}

fn choices() -> Vec<CourseChoice> {
    courses()
        .into_iter()
        .map(|c| CourseChoice {
            code: c.code,
            name: c.name,
            meets: vec![
                (Weekday::Mon, ClockTime(525)),
                (Weekday::Wed, ClockTime(660)),
                (Weekday::Fri, ClockTime(780)),
            ],
        })
        .collect()
}

fn alert(id: u32, name: &str, message: &str, on: bool) -> ClassAlert {
    ClassAlert {
        id,
        code: if id == 1 { "CSE301" } else { "MEC204L" }.into(),
        name: name.into(),
        days: vec![0, 2],
        lead_min: 10,
        message: message.into(),
        on,
    }
}

#[component]
pub(super) fn TimetablePopups() -> Element {
    let alerts = vec![
        alert(
            1,
            "Design and Analysis of Algorithms",
            "Attendance is at 72%, don't skip",
            true,
        ),
        alert(2, LONG, "", false),
    ];
    rsx! {
        Specimen { name: "pop-alerts",
            tt_ui::alerts_sheet::ClassAlertsSheet { alerts: alerts.clone(), courses: choices(), on_save: |_| {}, on_close: |()| {} }
        }
        Specimen { name: "pop-alerts-empty",
            tt_ui::alerts_sheet::ClassAlertsSheet { alerts: Vec::new(), courses: choices(), on_save: |_| {}, on_close: |()| {} }
        }
        Specimen { name: "pop-alert-editor",
            tt_ui::alerts_sheet::AlertEditor {
                draft: tt_ui::alerts_sheet::Draft::from(&alerts[0]),
                courses: choices(),
                on_change: |_| {},
            }
        }
        Specimen { name: "pop-batch",
            tt_ui::batch_sheet::BatchSheet {
                groups: vec![SplitChoice {
                    courses: vec![course("CHEL", "Chemistry Laboratory"), course("PHYL", "Physics Laboratory")],
                    days: vec![Weekday::Tue, Weekday::Thu],
                    periods: vec![PeriodNo(5), PeriodNo(6)],
                    picked_first_day: Some("PHYL".into()),
                }],
                on_pick: |_| {},
                on_close: |()| {},
            }
        }
        Specimen { name: "pop-class-note",
            tt_ui::course_note_sheet::CourseNoteSheet {
                course_code: "MEC204L",
                course_name: LONG,
                slot_label: "Every Wednesday · 10:00–10:50",
                initial: "Cabin 204, bring the record",
                on_save: |_| {},
                on_change_slot: |()| {},
                on_close: |()| {},
            }
        }
        Specimen { name: "pop-day-order",
            tt_ui::day_order_sheet::DayOrderSheet {
                date: day(23),
                current: DayOrder::Follows(Weekday::Wed),
                edited: true,
                on_save: |_| {},
                on_close: |()| {},
            }
        }
        Specimen { name: "pop-slot-editor",
            tt_ui::slot_editor_sheet::SlotEditorSheet {
                slot_label: "Every Wednesday · 10:00–10:50",
                courses: courses(),
                showing: Some("CSE301".to_string()),
                current: Some(crate::features::timetable::model::SlotOverrideKind::Free),
                on_save: |_| {},
                on_close: |()| {},
            }
        }
    }
}

fn hour(no: u8, raw: att::HourStatus, kind: att::HourOverride) -> att::HourCell {
    att::HourCell {
        portal_od: false,
        period: PeriodNo(no),
        raw,
        effective: if kind == att::HourOverride::Od {
            att::HourStatus::Present
        } else {
            raw
        },
        override_kind: kind,
        course_code: Some("CSE301".into()),
        course_name: None,
        time_label: Some("10:00 – 10:50".into()),
        planned: att::PlannedSlot::Unknown,
    }
}

#[component]
pub(super) fn AttendancePopups() -> Element {
    let absent = att::HourStatus::Absent;
    let days = vec![
        att::DayRecord {
            date: day(21),
            follows: None,
            hours: vec![
                hour(1, absent, att::HourOverride::None),
                hour(3, absent, att::HourOverride::Od),
            ],
        },
        att::DayRecord {
            date: day(22),
            follows: None,
            hours: vec![hour(3, absent, att::HourOverride::ManualAbsent)],
        },
    ];
    let five = |n| att::PerWeekday {
        mon: n,
        tue: n,
        wed: n + 1,
        thu: n,
        fri: n,
    };
    let fix = att::PerWeekday {
        tue: -2,
        fri: 1,
        ..Default::default()
    };
    rsx! {
        Specimen { name: "pop-absence-reason",
            att_ui::absence_reason_sheet::AbsenceReasonSheet {
                title: "Mon, 21 Dec · Hour 3",
                tags: ["Sick", "Overslept", "Club work", "Travel", "Family function"].map(String::from).to_vec(),
                current: Some(AbsenceReason::Tag("Sick".into())),
                on_save: |_| {},
                on_close: |()| {},
            }
        }
        Specimen { name: "pop-absent-dates",
            att_ui::absent_dates_sheet::AbsentDatesSheet {
                course_code: "CSE301",
                course_name: "Design and Analysis of Algorithms",
                days,
                reasons: vec![(HourKey { date: day(21), period: PeriodNo(1) }, AbsenceReason::Tag("Sick".into()))],
                on_od: |_| {},
                on_reason: |_| {},
                on_close: |()| {},
            }
        }
        Specimen { name: "pop-course-detail",
            att_ui::course_detail::CourseDetailSheet {
                course_name: LONG,
                present: 30,
                absent: 4,
                od: 2,
                left: Some(18),
                on_close: |()| {},
                on_absent_dates: |()| {},
            }
        }
        Specimen { name: "pop-daily-hours",
            att_ui::daily_hours_sheet::DailyHoursSheet { hours: five(6), timetable: five(5), on_save: |_| {}, on_close: |()| {} }
        }
        Specimen { name: "pop-lab-day",
            att_ui::lab_day_picker::LabDayPicker {
                course_code: "MEC204L",
                course_name: LONG,
                options: vec![Weekday::Tue, Weekday::Wed, Weekday::Thu],
                selected: Some(Weekday::Wed),
                on_save: |_| {},
                on_close: |()| {},
            }
        }
        Specimen { name: "pop-recalibrate",
            att_ui::recalibrate_sheet::RecalibrateSheet {
                working: bunk::WorkingDays { weekdays: five(14), saturdays_following: five(1) },
                correction: fix,
                summary: "Semester: 412 hours · 103 can be missed",
                on_change: |_| {},
                on_close: |()| {},
            }
        }
    }
}

fn track(id: &str, campus: cal::Campus, label: &str, audience: &str) -> cal::CalendarTrack {
    cal::CalendarTrack {
        id: cal::TrackId(id.into()),
        campus,
        label: label.into(),
        audience: audience.into(),
        first_year: false,
        sort_order: 1,
    }
}

fn event(
    id: i64,
    title: &str,
    category: cal::EventCategory,
    from: u8,
    to: u8,
) -> cal::CalendarEvent {
    cal::CalendarEvent {
        id: cal::EventId(id),
        title: title.into(),
        category,
        starts_on: day(from),
        ends_on: day(to),
        note: None,
    }
}

#[component]
pub(super) fn CalendarPopups() -> Element {
    let events = vec![
        event(
            1,
            "Last date for payment of even semester tuition fee without fine",
            cal::EventCategory::Deadline,
            20,
            26,
        ),
        event(2, "Christmas", cal::EventCategory::Holiday, 25, 25),
    ];
    let items: Vec<cal::AgendaItem> = events
        .iter()
        .map(|e| cal::AgendaItem {
            event: e.clone(),
            days_away: i32::from(e.starts_on.day) - 23,
            ongoing: e.starts_on.day < 23,
        })
        .collect();
    rsx! {
        Specimen { name: "calendar-day-empty",
            cal_ui::day_detail::DayDetail { date: day(24), entry: None, events: Vec::new(), note: None, on_edit_note: |_| {} }
        }
        Specimen { name: "calendar-day",
            cal_ui::day_detail::DayDetail {
                date: day(25),
                entry: None,
                events: events.clone(),
                note: Some("Train home at 6 PM".to_string()),
                on_edit_note: |_| {},
            }
        }
        Specimen { name: "calendar-agenda",
            cal_ui::agenda_list::AgendaList { items: items.clone(), on_open: |_| {} }
        }
        Specimen { name: "pop-cal-legend",
            cal_ui::legend_sheet::LegendSheet { on_close: |()| {} }
        }
        Specimen { name: "pop-cal-note",
            cal_ui::note_sheet::NoteSheet { date: day(25), initial: Some("Train home at 6 PM".to_string()), on_save: |_| {}, on_close: |()| {} }
        }
        Specimen { name: "pop-cal-search",
            cal_ui::search_sheet::SearchSheet { query: "fee", results: items, on_query: |_| {}, on_pick: |_| {}, on_close: |()| {} }
        }
        Specimen { name: "pop-cal-programme",
            cal_ui::track_sheet::TrackSheet {
                tracks: vec![
                    track("btech", cal::Campus::Thanjavur, "B.Tech / B.Tech + M.Tech (Integrated) — III Year", "Engineering"),
                    track("law", cal::Campus::Thanjavur, "B.A. LL.B. (Hons.)", "Law"),
                    track("kmb", cal::Campus::Kumbakonam, "B.Sc. Computer Science", "Science"),
                ],
                selected: Some(cal::TrackId("btech".into())),
                on_retry: |()| {},
                on_pick: |_| {},
                on_close: |()| {},
            }
        }
        for failed in [false, true] {
            Specimen { key: "{failed}", name: if failed { "pop-cal-programme-failed" } else { "pop-cal-programme-loading" },
                cal_ui::track_sheet::TrackSheet { tracks: Vec::new(), selected: None, failed, on_retry: |()| {}, on_pick: |_| {}, on_close: |()| {} }
            }
        }
    }
}

fn dishes(kind: mess::MealKind) -> Vec<mess::MenuItem> {
    use mess::MealKind::{Breakfast, Dinner, Lunch, Snacks};
    let names: &[&str] = match kind {
        Breakfast => &[
            "Mix veg uthapam",
            "Small onion sambar",
            "Coconut chutney",
            "Bread, butter and jam",
            "Coffee",
        ],
        Lunch => &[
            "Pulkha",
            "Mix veg kuruma",
            "White rice",
            "Drumstick sambar",
            "Tomato rasam",
            "Cabbage and green peas poriyal",
            "Appalam",
            "Curd",
        ],
        Snacks => &[],
        Dinner => &[
            "Chapati",
            "Paneer butter masala",
            "Veg pulao",
            "Onion raita",
            "Milk",
            "Banana",
        ],
    };
    names
        .iter()
        .map(|name| mess::MenuItem {
            name: (*name).into(),
            diet: mess::Diet::Veg,
        })
        .collect()
}

#[component]
pub(super) fn MessPopups() -> Element {
    use mess::{MealKind, MealPhase};
    let windows = crate::features::mess::logic::default_timings().regular;
    let view = |meal: usize, phase, is_tomorrow| mess::MessCardView {
        mess_name: "Boys mess".into(),
        slot: mess::MealSlot {
            date: day(23),
            window: windows[meal],
            parity: mess::WeekParity::Odd,
            holiday_timing: false,
        },
        phase,
        is_tomorrow,
        items: dishes(windows[meal].kind),
        special: None,
        anchor_source: mess::AnchorSource::Remote,
    };
    let menu = mess::DayMenu {
        weekday: Weekday::Wed,
        meals: [MealKind::Breakfast, MealKind::Lunch, MealKind::Dinner]
            .into_iter()
            .map(|kind| mess::Meal {
                kind,
                items: dishes(kind),
            })
            .collect(),
        special: None,
    };
    let info = |id: &str, name: &str| mess::MessInfo {
        id: mess::MessId(id.into()),
        name: name.into(),
        match_keywords: Vec::new(),
    };
    rsx! {
        Specimen { name: "mess-card",
            crate::features::mess::ui::card::MealCard { view: view(1, MealPhase::Serving { minutes_left: 25 }, false), onopen: |()| {} }
        }
        Specimen { name: "mess-card-plain",
            crate::features::mess::ui::card::MealCard { view: view(0, MealPhase::Upcoming { minutes_until: 600 }, true), onopen: |()| {} }
        }
        for today in [23, 21] {
            Specimen { key: "{today}", name: if today == 23 { "pop-mess-week" } else { "pop-mess-week-other-day" },
                crate::ui::Sheet { open: true, on_close: |()| {}, title: "Mess menu", subtitle: "Boys mess",
                    crate::features::mess::ui::week_sheet::WeekView {
                        date: day(23),
                        today: day(today),
                        parity: mess::WeekParity::Odd,
                        pinned: today != 23,
                        mess_name: "Boys mess",
                        day: (today == 23).then(|| menu.clone()),
                        windows: windows.clone(),
                        highlight: (today == 23).then_some((MealKind::Lunch, MealPhase::Serving { minutes_left: 25 })),
                        on_date: |_| {},
                        on_change_mess: |()| {},
                        on_parity: |_| {},
                    }
                }
            }
        }
        Specimen { name: "pop-mess-picker",
            crate::ui::Sheet { open: true, on_close: |()| {}, title: "Choose your mess",
                crate::features::mess::ui::mess_picker::PickerView {
                    directory: vec![info("b", "Boys mess"), info("g", "Girls mess")],
                    selected: Some(mess::MessId("b".into())),
                    automatic: Some("From your hostel details on the portal"),
                    on_pick: |_| {},
                }
            }
        }
    }
}

#[component]
pub(super) fn OtherPopups() -> Element {
    let member = crate::features::faculty::service::Faculty {
        id: "T1".into(),
        name: "Dr. Example Name With Several Long Initials A. B. C.".into(),
        designation: "Senior Assistant Professor".into(),
        department: "Electronics and Communication Engineering".into(),
        school: "School of Examples".into(),
        email: Some("a.very.long.faculty.address@example.edu".into()),
        photo_url: None,
        qualifications: vec!["Ph.D. in Examples".into(), "M.E. Applied Samples".into()],
        areas_of_interest: vec![
            "Machine learning".into(),
            "Very large scale integration design".into(),
        ],
        orcid_url: Some("https://example.org".into()),
        source_url: "https://example.org".into(),
    };
    rsx! {
        Specimen { name: "pop-faculty",
            crate::features::faculty::ui::screen::FacultySheet { member, on_close: |()| {} }
        }
        Specimen { name: "pop-semester",
            crate::features::cgpa::ui::semester_sheet::SemesterSheet { semester: grades_fixture().into_iter().next(), on_close: |()| {} }
        }
        Specimen { name: "calculator", CalculatorSample {} }
        Specimen { name: "pop-confirm",
            crate::ui::ConfirmDialog {
                open: true,
                title: "Delete this alert?",
                message: "You won't be reminded before Engineering Thermodynamics and Heat Transfer Laboratory any more.",
                confirm_label: "Delete",
                destructive: true,
                on_confirm: |()| {},
                on_cancel: |()| {},
            }
        }
        Specimen { name: "pop-discard",
            div { class: "ui-sheet ui-sheet--bottom",
                div { class: "ui-sheet__body", crate::ui::Text { "A note being typed" } }
                crate::ui::primitives::sheet::DiscardQuestion { on_keep: |()| {}, on_discard: |()| {} }
            }
        }
    }
}

/// The SGPA calculator with every grade picked, so its result shows.
#[component]
fn CalculatorSample() -> Element {
    use crate::features::cgpa::model::{CalcRow, Grade, RowSource};
    use crate::features::cgpa::state::CgpaState;
    let row = |id, name: &str, credits, grade| CalcRow {
        id,
        code: Some(format!("CSE30{id}")),
        name: name.into(),
        credits: Some(credits),
        credits_editable: false,
        grade: Some(grade),
        included: true,
        source: if id == 1 {
            RowSource::Registered
        } else {
            RowSource::Manual
        },
        internal_out_of_50: None,
    };
    let state = CgpaState {
        snapshot: use_memo(|| {
            crate::features::cgpa::logic::gpa::snapshot(super::grades_attempts(), &[])
        }),
        tab: use_signal(Default::default),
        expanded_semester: use_signal(|| None),
        rows: use_signal(|| vec![row(1, LONG, 4, Grade::A), row(2, "English", 2, Grade::S)]),
        planner_mode: use_signal(Default::default),
        planner_target: use_signal(|| None),
        planner_credits: use_signal(|| None),
        required: use_memo(|| None),
        combinations: use_memo(Vec::new),
    };
    rsx! {
        crate::features::cgpa::ui::calculator::SgpaCalculator { state }
    }
}
