//! UI gallery for layout checks: renders real components with worst-case data
//! (₹ crores, long names, many badges) to `target/ui-gallery/index.html`.
//!
//! `cargo test ui_gallery -- --ignored` writes it; `tools/ui-check` loads it in
//! Chromium at phone widths and font scales and reports anything that spills
//! out of its box.

use dioxus::prelude::*;

mod popups;

use crate::features::cgpa::logic::attempts::test_util::att;
use crate::features::cgpa::logic::gpa::semesters;
use crate::features::cgpa::ui::semester_timeline::SemesterTimeline;
use crate::ui::primitives::{
    Align, Axis, Badge, Banner, Button, ButtonVariant, Card, CardVariant, CountBadge, Grid,
    IconName, ListRow, ProgressBar, Stack, StatTile, Text, TextVariant,
};
use crate::ui::theme::{Space, Tone};
use crate::ui::{LinkGrid, LinkTile};

/// One labelled specimen: a phone-content column the check script measures.
#[component]
fn Specimen(name: String, children: Element) -> Element {
    rsx! {
        section { class: "gal-spec", "data-spec": "{name}",
            h2 { class: "gal-name", "{name}" }
            div { class: "ui-screen__content ui-screen__content--padded", {children} }
        }
    }
}

fn grades_fixture() -> Vec<crate::features::cgpa::model::SemesterResult> {
    semesters(&grades_attempts(), &[])
}

fn grades_attempts() -> Vec<crate::features::cgpa::model::CourseAttempt> {
    let mut rows = Vec::new();
    // Four semesters with four grade kinds each (the screenshot's case).
    #[allow(clippy::type_complexity)]
    let plan: [(u32, &str, &[(&str, u32)]); 4] = [
        (1, "NOV 2024", &[("A", 3), ("B", 3), ("C", 1), ("F", 1)]),
        (2, "MAY 2025", &[("A+", 1), ("A", 2), ("B", 1), ("C", 3)]),
        (3, "MAY 2026", &[("A+", 1), ("A", 2), ("B", 2), ("C", 1)]),
        (4, "MAY 2026", &[("S", 1), ("B", 3), ("C", 2), ("D", 1)]),
    ];
    for (sem, exam, grades) in plan {
        let mut i = 0;
        for (g, n) in grades {
            for _ in 0..*n {
                i += 1;
                rows.push(att(&format!("C{sem}{i:02}"), sem, exam, 3, g));
            }
        }
    }
    rows
}

fn attendance_record(
    code: &str,
    title: &str,
    present: u32,
    absent: u32,
) -> crate::features::attendance::model::AttendanceRecord {
    crate::features::attendance::model::AttendanceRecord {
        course_code: code.into(),
        base_code: code.into(),
        course_title: Some(title.into()),
        semester_no: None,
        total_hours: present + absent,
        present_hours: present,
        absent_hours: absent,
        portal_percentage: None,
    }
}

fn course_view(
    code: &str,
    title: &str,
    present: u32,
    absent: u32,
) -> crate::features::attendance::model::CourseView {
    let total = present + absent;
    crate::features::attendance::model::CourseView {
        record: attendance_record(code, title, present, absent),
        present,
        absent,
        total,
        #[allow(clippy::cast_precision_loss)]
        percent: (total > 0).then(|| present as f32 * 100.0 / total as f32),
        od: 3,
    }
}

fn marks_fixture() -> crate::features::internal_marks::model::CourseMarks {
    use crate::features::internal_marks::model::{
        Component, ComponentKind, CourseKind, CourseMarks, InternalTotal, MarkValue,
    };
    let c = |label: &str, kind, value, max| Component {
        id: format!("CSE300::{label}"),
        label: label.into(),
        kind,
        value,
        max,
    };
    CourseMarks {
        code: "CSE300R01".into(),
        name: "Design and Analysis of Algorithms with Advanced Data Structures Laboratory".into(),
        kind: CourseKind::Theory,
        components: vec![
            c(
                "CIA 1",
                ComponentKind::MidTerm { n: Some(1) },
                MarkValue::Scored(48.5),
                50.0,
            ),
            c(
                "CIA 2",
                ComponentKind::MidTerm { n: Some(2) },
                MarkValue::Absent,
                50.0,
            ),
            c(
                "Assignment / Seminar / Quiz (combined)",
                ComponentKind::Assignment,
                MarkValue::NotEntered,
                10.0,
            ),
        ],
        total: InternalTotal {
            scored: 38.25,
            max: 50.0,
            complete: false,
        },
    }
}

/// Marks cards read their calculators' state from context.
#[component]
fn MarksSpecimen() -> Element {
    use crate::features::internal_marks::state::MarksState;
    use crate::features::internal_marks::ui::course_card::CourseCard;
    let state = MarksState {
        courses: use_memo(Vec::new),
        expanded: use_signal(|| None),
        what_if: use_signal(std::collections::HashMap::new),
        cia_target: use_signal(std::collections::HashMap::new),
        unseen: use_signal(std::collections::HashSet::new),
        version: use_signal(|| 0),
    };
    use_context_provider(|| state);
    rsx! {
        CourseCard { course: marks_fixture(), is_new: true, expanded: true, on_toggle: |_| {} }
        CourseCard { course: marks_fixture(), is_new: true, expanded: false, on_toggle: |_| {} }
    }
}

fn class_slot(
    no: u8,
    start: u16,
    name: &str,
    room: Option<&str>,
) -> crate::features::timetable::model::ResolvedSlot {
    use crate::features::timetable::model::{
        ClassInfo, ClockTime, Course, PeriodNo, PeriodSlot, ResolvedSlot, SlotKind, SlotSource,
    };
    ResolvedSlot {
        period: PeriodSlot {
            no: PeriodNo(no),
            start: ClockTime(start),
            end: ClockTime(start + 50),
        },
        kind: SlotKind::Class(ClassInfo {
            course: Course {
                code: name.into(),
                name: name.into(),
                ..Course::default()
            },
            room: room.map(Into::into),
            faculty: room.map(|_| "Dr. Faculty Member With A Long Name".into()),
            is_lab: name.ends_with("Laboratory"),
            note: None,
            color_index: 0,
            source: SlotSource::Portal,
        }),
    }
}

fn now_fixture() -> crate::features::timetable::model::LocalDateTime {
    crate::features::timetable::model::LocalDateTime {
        date: day_fixture().date,
        time: crate::features::timetable::model::ClockTime(553),
    }
}

/// A Thursday with a long name, a lab, a free hour and lunch.
fn day_fixture() -> crate::features::timetable::model::DaySchedule {
    use crate::features::timetable::model::{
        DayOrder, DaySchedule, LocalDate, ResolvedSlot, SlotKind, Weekday,
    };
    let empty = |no, start, kind| ResolvedSlot {
        kind,
        ..class_slot(no, start, "", None)
    };
    DaySchedule {
        weekday: Weekday::Thu,
        date: LocalDate {
            year: 2026,
            month: 9,
            day: 3,
        },
        order: DayOrder::Follows(Weekday::Thu),
        slots: vec![
            class_slot(1, 525, "Design and Analysis of Algorithms", Some("LTC-204")),
            class_slot(
                2,
                585,
                "Engineering Thermodynamics and Heat Transfer",
                Some("VKJ Block, Room 304"),
            ),
            empty(3, 660, SlotKind::Free),
            empty(4, 710, SlotKind::Lunch),
            class_slot(5, 780, "Digital Electronics Laboratory", None),
        ],
    }
}

/// A full week: revision suffixes, a two-hour lab, lunch at different hours,
/// long room names, a long course name and a working Saturday.
fn week_fixture() -> Vec<crate::features::timetable::ui::week_table::DaySlots> {
    use crate::features::timetable::model::{ResolvedSlot, SlotKind, TEACHING_DAYS};
    const STARTS: [u16; 8] = [525, 585, 660, 720, 780, 840, 915, 975];
    const COURSES: [(&str, &str, &str); 5] = [
        ("CSE301R01", "Design and Analysis of Algorithms", "LTC-204"),
        (
            "MAT302",
            "Probability, Statistics and Queueing Theory",
            "VKJ 304",
        ),
        ("ECE305R02", "Microprocessors", "Chanakya 112"),
        ("INT428", "Artificial Intelligence", "VKJ Block, Room 304"),
        ("CSE311", "Compiler Design Laboratory", "Lab 5"),
    ];
    let slot = |no: usize, course: usize| {
        let (code, name, room) = COURSES[course];
        let mut slot = class_slot(
            u8::try_from(no).unwrap_or(1),
            STARTS[no - 1],
            name,
            Some(room),
        );
        if let SlotKind::Class(c) = &mut slot.kind {
            c.course.code = code.into();
        }
        slot
    };
    let rest = |no: usize, kind| ResolvedSlot {
        kind,
        ..slot(no, 0)
    };
    TEACHING_DAYS
        .iter()
        .enumerate()
        .map(|(d, day)| {
            let mut slots: Vec<ResolvedSlot> = (1..=8).map(|no| slot(no, (no + d) % 4)).collect();
            slots[4 - d % 2] = rest(5 - d % 2, SlotKind::Lunch);
            slots[1] = rest(2, SlotKind::Free);
            if d % 2 == 0 {
                slots[6] = slot(7, 4);
                slots[7] = slot(8, 4);
            }
            (*day, slots)
        })
        .collect()
}

/// Home's first card in its main states.
fn now_texts() -> Vec<crate::features::timetable::ui::now_banner::NowText> {
    use crate::features::home::logic::now_card;
    use crate::features::timetable::model::{DayOrder, NoClassReason, NowStatus, Weekday};
    let thu = DayOrder::Follows(Weekday::Thu);
    let next = NowStatus::Break {
        next: class_slot(
            2,
            585,
            "Engineering Thermodynamics and Heat Transfer",
            Some("VKJ Block, Room 304"),
        ),
        starts_in_min: 25,
    };
    let later = || Some("Tomorrow: Design and Analysis of Algorithms at 8:45".to_string());
    let holiday = DayOrder::NoClasses(NoClassReason::Holiday("Vinayagar Chathurthi".into()));
    vec![
        now_card(Some(&next), &thu, Weekday::Sat, Some(5), None),
        now_card(
            Some(&NowStatus::DoneForDay),
            &thu,
            Weekday::Thu,
            Some(5),
            later(),
        ),
        now_card(None, &holiday, Weekday::Thu, Some(0), later()),
    ]
}

#[component]
fn Gallery() -> Element {
    use_context_provider(crate::ui::layout::ToastHandle::new);
    let tiles = vec![
        LinkTile {
            key: "calendar",
            label: "Academic calendar".into(),
            icon: IconName::Calendar,
            count: None,
        },
        LinkTile {
            key: "hostel",
            label: "Hostel".into(),
            icon: IconName::Building,
            count: Some(3),
        },
        LinkTile {
            key: "courses",
            label: "Courses".into(),
            icon: IconName::Book,
            count: None,
        },
        LinkTile {
            key: "marks",
            label: "Internal marks".into(),
            icon: IconName::FileText,
            count: Some(12),
        },
    ];
    rsx! {
        Specimen { name: "home-stats",
            Grid { columns: 2, min_col_em: 8.0,
                StatTile { value: "8.42", label: "CGPA", onclick: |_| {} }
                StatTile { value: crate::features::home::logic::compact_inr(123_456), label: "Fee due", onclick: |_| {} }
            }
            Grid { columns: 2, min_col_em: 8.0,
                StatTile { value: "10.00", label: "CGPA" }
                StatTile { value: crate::features::home::logic::compact_inr(99_999), label: "Fee due" }
            }
        }
        Specimen { name: "home-attendance",
            Card {
                Stack { gap: Space::Sm,
                    Stack { axis: Axis::Horizontal, align: Align::Between,
                        Text { variant: TextVariant::Heading, "Attendance" }
                        Text { variant: TextVariant::Heading, tone: Tone::Danger, "73.02%" }
                    }
                    ProgressBar { value: 73.02, tone: Tone::Danger, label: "Overall attendance" }
                    Text { variant: TextVariant::Body,
                        "{crate::features::attendance::ui::summary_card::advice(1234, 1690, crate::features::attendance::model::Target(75))}"
                    }
                    Text { variant: TextVariant::Caption, "1234 present · 456 absent · 1690 total" }
                    Text { variant: TextVariant::Caption, muted: true, "Updated 5 min ago" }
                }
            }
            crate::ui::primitives::Section { title: "Quick links",
                LinkGrid { tiles, onselect: |_| {} }
            }
        }
        Specimen { name: "grades-timeline",
            SemesterTimeline { semesters: grades_fixture(), on_open: |_| {} }
        }
        Specimen { name: "fees-balance",
            Banner { tone: Tone::Danger, message: "₹12,34,567 of fees is overdue since 12 Aug 2026. Pay before the portal locks your results." }
            Card { variant: CardVariant::Main,
                Stack { gap: Space::Md,
                    Stack { gap: Space::Xs,
                        Text { variant: TextVariant::Caption, "Total due" }
                        Text { variant: TextVariant::Title, "₹12,34,56,789" }
                    }
                    Stack { axis: Axis::Horizontal, gap: Space::Sm, wrap: true,
                        Badge { label: "₹12,34,567 overdue", tone: Tone::Danger, fill: crate::ui::primitives::BadgeFill::Outline }
                        Badge { label: "₹1,23,45,678 processing", tone: Tone::Info, fill: crate::ui::primitives::BadgeFill::Outline }
                    }
                    Text { variant: TextVariant::Caption, "Oldest due date: 12 Aug 2026" }
                    Button { label: "Go to Webstream", variant: ButtonVariant::Primary, full_width: true, onclick: |_| {} }
                }
            }
        }
        Specimen { name: "fees-demands",
            Card { padded: false,
                ListRow {
                    title: "Tuition fee — B.Tech Computer Science and Engineering (Semester 4)",
                    subtitle: "12 Aug 2026 · Overdue by 132 days",
                    trailing: rsx! { Text { variant: TextVariant::Body, "₹1,23,45,678" } },
                    below: rsx! {
                        Badge { label: "Overdue", tone: Tone::Danger, fill: crate::ui::primitives::BadgeFill::Outline }
                        Badge { label: "Updated", tone: Tone::Primary, solid: true, fill: crate::ui::primitives::BadgeFill::Outline }
                    },
                }
                ListRow {
                    title: "Hostel",
                    subtitle: "No due date",
                    trailing: rsx! { Text { variant: TextVariant::Body, "₹98,500" } },
                    below: rsx! { Badge { label: "Processing", tone: Tone::Info, fill: crate::ui::primitives::BadgeFill::Outline } },
                }
            }
        }
        Specimen { name: "attendance",
            crate::ui::layout::TopBar {
                title: "Attendance",
                actions: rsx! {
                    crate::features::attendance::ui::summary_card::TargetButton { target: crate::features::attendance::model::Target(100), on_open: |()| {} }
                },
            }
            crate::features::attendance::ui::summary_card::SummaryCard {
                summary: crate::features::attendance::model::Summary { present: 1234, absent: 456, total: 1690, percent: Some(73.02) },
                target: crate::features::attendance::model::Target(75),
            }
            crate::features::attendance::ui::screen::PlannerRow { open: true, plan: None, on_toggle: |()| {} }
            crate::features::attendance::ui::bunk_card::BunkCard {
                summary: crate::features::attendance::model::Summary { present: 1234, absent: 456, total: 1690, percent: Some(73.02) },
                target: crate::features::attendance::model::Target(75),
                plan: crate::features::attendance::bunk_planner::model::OverallBunkPlan {
                    semester_hours: 1800, max_bunkable: 450, used: 456, remaining: 0, over_by: 6,
                    projected_if_attend_all: Some(74.67), projected_if_use_all: Some(70.12),
                },
                ready: true,
                on_adjust: |()| {},
                on_recalibrate: |()| {},
            }
        }
        Specimen { name: "attendance-screen",
            crate::features::attendance::ui::summary_card::SummaryCard {
                summary: crate::features::attendance::model::Summary { present: 312, absent: 48, total: 360, percent: Some(86.67) },
                target: crate::features::attendance::model::Target(75),
                semester: crate::features::attendance::semester_progress::model::SemesterProgress {
                    fraction: 0.62, hours_done: 360, hours_total: 580, markers: vec![], started: true,
                    start: crate::features::attendance::model::LocalDate { year: 2026, month: 7, day: 6 },
                    end: crate::features::attendance::model::LocalDate { year: 2026, month: 11, day: 20 },
                },
            }
            crate::features::attendance::ui::screen::PlannerRow { open: false, plan: None, on_toggle: |()| {} }
            crate::features::attendance::ui::view_mode_toggle::ViewModeToggle {
                mode: crate::features::attendance::model::ViewMode::Coursewise,
                onchange: |_| {},
            }
            crate::features::attendance::ui::course_list::CourseList {
                courses: vec![
                    course_view("CSE300R01", "Design and Analysis of Algorithms with Advanced Data Structures Laboratory", 123, 45),
                    course_view("MAT101", "Engineering Mathematics III", 40, 2),
                    course_view("EEE201", "Digital Electronics", 20, 12),
                ],
                target: crate::features::attendance::model::Target(75),
                on_select: |_| {},
            }
        }
        Specimen { name: "attendance-from-timetable",
            crate::features::attendance::ui::banners::AttendanceBanners {
                on_retry: |()| {},
                semester_note: Some("This semester's attendance isn't on the portal yet. These courses are from your timetable.".to_string()),
                switch_label: "Last semester",
                on_switch: |()| {},
            }
            crate::features::attendance::ui::summary_card::SummaryCard {
                summary: crate::features::attendance::model::Summary::default(),
                target: crate::features::attendance::model::Target(75),
            }
            crate::features::attendance::ui::course_list::CourseList {
                courses: vec![
                    course_view("CSE300R01", "Design and Analysis of Algorithms with Advanced Data Structures Laboratory", 0, 0),
                    course_view("MAT101", "Engineering Mathematics III", 0, 0),
                ],
                target: crate::features::attendance::model::Target(75),
                on_select: |_| {},
            }
        }
        Specimen { name: "cgpa",
            crate::features::cgpa::ui::hero::CgpaHero {
                snapshot: crate::features::cgpa::logic::gpa::snapshot(grades_attempts(), &[]),
            }
            crate::features::cgpa::ui::sgpa_trend::SgpaTrend { semesters: grades_fixture(), on_select: |_| {} }
            crate::features::cgpa::ui::grade_distribution::GradeDistributionChart {
                distribution: crate::features::cgpa::logic::distribution::distribution(&grades_attempts()),
            }
            crate::features::cgpa::ui::combination_table::CombinationTable {
                combinations: crate::features::cgpa::logic::combinations::combinations(8.5, &[4, 4, 3, 3, 3, 2, 1], 4),
            }
        }
        Specimen { name: "marks",
            MarksSpecimen {}
        }
        Specimen { name: "timetable",
            crate::features::timetable::ui::header::TimetableHeader {
                view: crate::features::timetable::model::ViewMode::Day,
                on_view: |_| {},
            }
            crate::features::timetable::ui::day_tabs::DayTabs {
                selected: crate::features::timetable::model::Weekday::Wed,
                today: Some(crate::features::timetable::model::Weekday::Thu),
                on_select: |_| {},
            }
        }
        Specimen { name: "timetable-screen",
            crate::features::timetable::ui::now_banner::NowBanner {
                status: crate::features::timetable::model::NowStatus::InSlot {
                    current: class_slot(1, 525, "Design and Analysis of Algorithms", Some("LTC-204")),
                    ends_in_min: 22,
                    next: Some(class_slot(2, 585, "Engineering Thermodynamics and Heat Transfer", Some("VKJ Block, Room 304"))),
                },
            }
            crate::features::timetable::ui::day_view::DayView { day: day_fixture(), now: now_fixture(), on_edit: |_| {} }
        }
        Specimen { name: "timetable-week",
            crate::features::timetable::ui::week_table::WeekTable {
                week: week_fixture(),
                today: Some(crate::features::timetable::model::Weekday::Thu),
            }
        }
        Specimen { name: "home-now",
            for text in now_texts() {
                crate::features::timetable::ui::now_banner::NowCard { key: "{text.title}{text.details.len()}", text, onclick: |_| {} }
            }
        }
        Specimen { name: "calendar",
            crate::features::academic_calendar::ui::header::CalendarHeader {
                track_label: Some("B.Tech / B.Tech + M.Tech (Integrated) — III Year Odd Semester".to_string()),
                refreshing: false,
                on_search: |()| {},
                on_menu: |()| {},
            }
            crate::features::academic_calendar::ui::month_nav::MonthNav {
                cursor: crate::features::academic_calendar::model::MonthCursor { year: 2026, month: 9 },
                mode: crate::features::academic_calendar::state::BodyMode::Month,
                on_shift: |_| {},
                on_mode: |_| {},
                on_today: |()| {},
            }
            crate::features::academic_calendar::ui::month_grid::MonthGridView {
                grid: crate::features::academic_calendar::logic::month::month_grid(
                    None,
                    &std::collections::BTreeMap::new(),
                    crate::features::academic_calendar::model::MonthCursor { year: 2026, month: 12 },
                    crate::features::academic_calendar::model::LocalDate { year: 2026, month: 12, day: 22 },
                    crate::features::academic_calendar::model::LocalDate { year: 2026, month: 12, day: 22 },
                ),
                on_select: |_| {},
                on_swipe: |_| {},
            }
        }
        Specimen { name: "count-badge",
            CountBadge { count: 12, Button { icon: IconName::Bell, aria_label: "Updates", variant: ButtonVariant::Ghost, onclick: |_| {} } }
        }
        Specimen { name: "topbar",
            crate::ui::layout::TopBar {
                title: "Hello, Venkatasubramanian",
                subtitle: "123456789012",
                actions: rsx! {
                    CountBadge { count: 0, Button { icon: IconName::Bell, aria_label: "Updates", variant: ButtonVariant::Ghost, onclick: |_| {} } }
                    Button { icon: IconName::User, aria_label: "Account", variant: ButtonVariant::Ghost, onclick: |_| {} }
                },
            }
            crate::ui::layout::TopBar {
                title: "Design and Analysis of Algorithms",
                subtitle: "CSE300R01 · 4 credits · Theory",
                back: true,
                actions: rsx! {
                    Button { icon: IconName::Search, aria_label: "Search", variant: ButtonVariant::Ghost, onclick: |_| {} }
                    Button { icon: IconName::Calendar, aria_label: "Today", variant: ButtonVariant::Ghost, onclick: |_| {} }
                    Button { icon: IconName::Info, aria_label: "Legend", variant: ButtonVariant::Ghost, onclick: |_| {} }
                },
            }
            crate::ui::layout::tab_bar::TabBar {
                tabs: crate::ui::layout::app_tab::TabVisibility { has_attendance: true }.visible_tabs(),
                active: Some(crate::ui::layout::app_tab::AppTab::Attendance),
                onselect: |_| {},
            }
        }
        Specimen { name: "sections",
            crate::ui::primitives::Section { title: "Payments", caption: "3 receipts",
                Card { Text { variant: TextVariant::Body, "First section on the screen" } }
                Card { Text { variant: TextVariant::Body, "Second card in the same section" } }
            }
            crate::ui::primitives::Section { title: "Events (dot colours)",
                Card { Text { variant: TextVariant::Label, "Total due" } Text { variant: TextVariant::Body, "A labelled value" } }
            }
        }
        Specimen { name: "exams",
            div { class: "ex-hero",
                div { class: "ex-hero__count",
                    span { class: "ex-hero__figure", "128" }
                    span { class: "ex-hero__unit", "days" }
                }
                div { class: "ex-hero__body",
                    span { class: "ex-hero__eyebrow", "Next exam" }
                    div { class: "ex-hero__exam",
                        span { class: "ex-hero__title", "Engineering Thermodynamics and Heat Transfer Laboratory" }
                        span { class: "ex-hero__meta", "Wed 12 Aug · 9:30 AM – 12:30 PM · VKJ Block 304" }
                    }
                }
            }
            div { class: "ex-timeline",
                div { class: "ex-day ex-day--next",
                    div { class: "ex-day__date",
                        span { class: "ex-day__wd", "Wed" }
                        span { class: "ex-day__num", "12" }
                        span { class: "ex-day__mon", "Aug" }
                    }
                    div { class: "ex-day__list",
                        div { class: "ex-item",
                            div { class: "ex-item__head", span { class: "ex-item__title", "Engineering Thermodynamics and Heat Transfer Laboratory" } }
                            div { class: "ex-item__tags",
                                span { class: "ex-item__code", "MEC301R01 · End semester" }
                                span { class: "ex-item__own",
                                    crate::ui::primitives::Icon { name: IconName::Pencil, size: 14 }
                                    "Date set by you"
                                }
                            }
                            div { class: "ex-item__line", crate::ui::primitives::Icon { name: IconName::Clock, size: 16 } span { "9:30 AM – 12:30 PM (3 hours)" } }
                            div { class: "ex-item__line", crate::ui::primitives::Icon { name: IconName::Map, size: 16 } span { "Vasishta-Kalpana-Jayanthi Block, Second Floor, Room 304B" } }
                        }
                    }
                }
            }
        }
        Specimen { name: "sheet",
            div { class: "ui-sheet ui-sheet--bottom", style: "animation:none",
                div { class: "ui-sheet__handle" }
                div { class: "ui-sheet__header",
                    div { class: "ui-sheet__titles",
                        span { class: "ui-sheet__title", "Absent dates" }
                        span { class: "ui-sheet__subtitle", "Design and Analysis of Algorithms with Advanced Data Structures Laboratory" }
                    }
                    Button { icon: IconName::Close, aria_label: "Close", variant: ButtonVariant::Ghost, onclick: |_| {} }
                }
                div { class: "ui-sheet__body",
                    Text { variant: TextVariant::Body, "Mark the hours you were on duty. They count as present here only." }
                }
                div { class: "ui-sheet__footer",
                    Button { label: "Cancel", variant: ButtonVariant::Ghost, onclick: |_| {} }
                    Button { label: "Save on-duty marks", variant: ButtonVariant::Primary, onclick: |_| {} }
                }
            }
        }
        Specimen { name: "themes",
            crate::features::settings::ui::themes_screen::ThemeBrowser { selected: "midas-dark", onpick: |_| {}, onoptions: |()| {} }
        }
        Specimen { name: "themes-light",
            crate::features::settings::ui::themes_screen::ThemeBrowser { selected: "swiss-light", onpick: |_| {}, onoptions: |()| {} }
        }
        Specimen { name: "themes-special",
            crate::features::settings::ui::themes_screen::ThemeBrowser { selected: "webline-dark", onpick: |_| {}, onoptions: |()| {} }
        }
        Specimen { name: "theme-options",
            crate::features::settings::ui::themes_screen::ThemeOptions {
                saved: crate::ui::theme::Appearance {
                    dark: "midnight-club-dark",
                    light: "grand-voyage-light",
                    ..Default::default()
                },
                icon_switch: true,
                onfollow: |_| {},
                onchange: |_| {},
            }
        }
        Specimen { name: "first-theme",
            crate::features::settings::ui::first_theme::FirstThemeBody {
                selected: "carbon-coral-dark",
                default_id: "carbon-coral-dark",
                all: false,
                onall: |()| {},
                onpick: |_| {},
            }
        }
        Specimen { name: "sheet-sections",
            div { class: "ui-sheet ui-sheet--bottom", style: "animation:none",
                div { class: "ui-sheet__body",
                    crate::ui::primitives::Section { title: "Events (dot colours)",
                        Card { Text { variant: TextVariant::Body, "First" } }
                    }
                    crate::ui::primitives::Section { title: "Day numbers",
                        Card { Text { variant: TextVariant::Body, "Second" } }
                    }
                }
            }
        }
        ComponentSpecimens {}
        ScreenRowSpecimens {}
        PeopleSpecimens {}
        HostelSpecimens {}
        SettingsSpecimens {}
        MapSpecimens {}
        popups::MessPopups {}
        popups::TimetablePopups {}
        popups::AttendancePopups {}
        popups::CalendarPopups {}
        popups::OtherPopups {}
        Specimen { name: "rows",
            Card { padded: false,
                ListRow { title: "Register number", value: "1234567890123", leading: IconName::User }
                ListRow { title: "Email", value: "a.very.long.student.email.address@sastra.ac.in", leading: IconName::User }
                ListRow { title: "Notifications for class reminders and attendance drops", subtitle: "Every weekday 15 minutes before each class starts", chevron: true, onclick: |_| {} }
            }
        }
    }
}

/// Shared pieces no other specimen shows.
/// One day with every hour-chip state: present, absent, OD, absent not posted
/// yet, lunch, free hour, and a timetabled class that isn't marked yet.
fn hour_chips_day() -> crate::features::attendance::model::DayRecord {
    use crate::features::attendance::model::{
        DayRecord, HourCell, HourOverride, HourStatus, LocalDate, PlannedSlot,
    };
    use crate::features::timetable::model::PeriodNo;
    let hour = |n: u8, status, kind, planned| HourCell {
        period: PeriodNo(n),
        raw: status,
        effective: status,
        override_kind: kind,
        portal_od: false,
        course_code: None,
        course_name: None,
        time_label: None,
        planned,
    };
    let none = HourOverride::None;
    let unmarked = HourStatus::NotScheduled;
    DayRecord {
        date: LocalDate {
            year: 2026,
            month: 12,
            day: 22,
        },
        follows: None,
        hours: vec![
            hour(1, HourStatus::Present, none, PlannedSlot::Unknown),
            hour(2, HourStatus::Absent, none, PlannedSlot::Unknown),
            hour(
                3,
                HourStatus::Present,
                HourOverride::Od,
                PlannedSlot::Unknown,
            ),
            hour(4, unmarked, none, PlannedSlot::Lunch),
            hour(5, unmarked, none, PlannedSlot::Free),
            hour(6, unmarked, none, PlannedSlot::Class("OS".into())),
            hour(7, unmarked, none, PlannedSlot::Unknown),
        ],
    }
}

#[component]
fn ComponentSpecimens() -> Element {
    use crate::ui::primitives::{EmptyState, SkeletonRows};
    rsx! {
        Specimen { name: "hour-chips",
            crate::features::attendance::ui::day_card::DayCard { day: hour_chips_day(), on_tap: None }
        }
        Specimen { name: "main-card",
            Card { variant: CardVariant::Main,
                Stack { gap: Space::Sm,
                    Text { variant: TextVariant::Caption, "Next class · in 25 min" }
                    Text { variant: TextVariant::Title, "Engineering Thermodynamics" }
                    Text { variant: TextVariant::Body, "11:00 AM · VKJ Block, Room 304" }
                }
            }
            Card { Text { variant: TextVariant::Body, "An ordinary card beside it" } }
        }
        Specimen { name: "plain-rows",
            Card { padded: false,
                ListRow { title: "Internal marks", leading: IconName::FileText, plain: true, onclick: |_| {} }
                ListRow { title: "Friends", subtitle: "Scan a QR: map and timetables", leading: IconName::Users, plain: true, onclick: |_| {} }
                ListRow { title: "Settings", leading: IconName::Settings, plain: true, onclick: |_| {} }
            }
        }
        Specimen { name: "more", crate::screens::MoreLinks { day_scholar: false } }
        Specimen { name: "empty",
            EmptyState {
                icon: IconName::Calendar,
                title: "No classes today",
                message: "Enjoy the day off. Your next class is on Monday.",
                action_label: "See the week",
                on_action: |()| {},
            }
        }
        Specimen { name: "loading",
            Card { padded: false, SkeletonRows { count: 3 } }
        }
    }
}

/// The row Faculty styles itself, with a made-up person.
#[component]
fn ScreenRowSpecimens() -> Element {
    let member = crate::features::faculty::service::Faculty {
        id: "T1".into(),
        name: "Dr. Example Name With Several Long Initials A. B. C.".into(),
        designation: "Senior Assistant Professor".into(),
        department: "Electronics and Communication Engineering".into(),
        school: "School of Examples".into(),
        email: None,
        photo_url: None,
        qualifications: Vec::new(),
        areas_of_interest: Vec::new(),
        orcid_url: None,
        source_url: String::new(),
    };
    rsx! {
        Specimen { name: "faculty-rows",
            Card { padded: false,
                crate::features::faculty::ui::screen::FacultyRow { member, onopen: |_| {} }
            }
        }
    }
}

/// Friends, profile and About pieces, with made-up people.
#[component]
fn PeopleSpecimens() -> Element {
    use crate::features::friends::remote::RemoteFriend;
    use crate::features::friends::state::Person;
    use crate::ui::KeyValue;
    let friend = |n: u8, name: &str, ghost: bool| Person {
        key: format!("u:{n}"),
        name: name.into(),
        account: (n < 3).then(|| RemoteFriend {
            id: n.to_string(),
            name: name.into(),
            avatar_url: None,
            reg_no: None,
            zone_id: None,
            updated_at: None,
            ghost,
            i_share_zone: true,
        }),
        timetable: None,
    };
    let people = vec![
        friend(1, "Example Friend", false),
        friend(2, "Venkatasubramanian Example Longname", true),
        friend(3, "Third Friend", false),
    ];
    let item = |label: &str, value: &str| KeyValue {
        label: label.into(),
        value: value.into(),
        tone: Tone::Neutral,
        copyable: false,
    };
    rsx! {
        Specimen { name: "friends",
            crate::features::friends::ui::people::FriendRows { people, now: 0, empty: "", onopen: |_| {} }
        }
        Specimen { name: "limit-card-5",
            crate::features::friends::ui::limit_card::LimitCard { cap: 5 }
        }
        Specimen { name: "limit-card-10",
            crate::features::friends::ui::limit_card::LimitCard { cap: 10 }
        }
        Specimen { name: "friends-none",
            crate::features::friends::ui::people::FriendRows {
                people: Vec::new(),
                now: 0,
                empty: "No friends yet. Scan a friend's QR or type their reg no.",
                onopen: |_| {},
            }
        }
        Specimen { name: "profile",
            crate::features::student_details::profile::ProfileDetails {
                name: "Venkatasubramanian Example Longname",
                details: vec![
                    item("Register number", "1234567890123"),
                    item("Programme", "B.Tech. Electronics and Communication Engineering (Cyber Physical Systems)"),
                    item("School", "School of Electrical and Electronics Engineering"),
                    item("Semester", "5"),
                ],
            }
        }
        Specimen { name: "about",
            crate::features::about::Facts { title: "Our promises", facts: crate::features::about::PROMISES }
        }
    }
}

/// The hostel screen's leading card in each state, and one month.
#[component]
fn HostelSpecimens() -> Element {
    use crate::features::attendance::hostel::model::{
        HostelDetails, HostelLogEntry, HostelStatus, MonthGroup,
    };
    use crate::features::attendance::hostel::ui::details_header::HostelHeader;
    use crate::features::attendance::hostel::ui::month_section::HostelMonthSection;
    use crate::features::attendance::model::LocalDate;
    let on = |day| LocalDate {
        year: 2026,
        month: 12,
        day,
    };
    let entry = |day, time: &str, status, raw: &str| HostelLogEntry {
        date: on(day),
        log_time: time.into(),
        status,
        raw_status: raw.into(),
    };
    let details = HostelDetails {
        hostel_name: Some("EXAMPLE HOSTEL FOR SENIOR RESIDENTS BLOCK II".into()),
        room_no: Some("B-204".into()),
        mess_name: Some("NORTH MESS".into()),
        allocated_on: chrono::NaiveDate::from_ymd_opt(2026, 7, 12),
    };
    let entries = vec![
        entry(23, "21:42", HostelStatus::Present, "In"),
        entry(22, "", HostelStatus::Absent, "Absent"),
        entry(21, "20:58", HostelStatus::Permission, "Permission"),
        entry(20, "18:05", HostelStatus::Other, "Out"),
    ];
    rsx! {
        Specimen { name: "hostel",
            HostelHeader { details: details.clone(), latest: entries[0].clone(), today: on(23) }
            HostelMonthSection { group: MonthGroup { year: 2026, month: 12, entries: entries.clone() }, today: on(23) }
        }
        Specimen { name: "hostel-states",
            HostelHeader { latest: entries[1].clone(), today: on(23) }
            HostelHeader { latest: entries[2].clone(), today: on(23) }
            HostelHeader { details, today: on(23) }
        }
    }
}

/// Notifications, Account, Support and Sync status pieces.
#[component]
fn SettingsSpecimens() -> Element {
    use crate::background::campus_health::{Action, Check, Level, Report};
    use crate::features::auth::ui::sync_status::{StatusRow, SyncSummary, TimingCard};
    use crate::features::friends::support::{Support, Tier};
    use crate::features::fundraiser::ui::SupportPitch;
    use crate::features::settings::ui::campus_check::ReportRows;
    use crate::features::student_details::ui::Choice;
    use crate::ui::{IconName, ListRow, Switch};
    let check = |title: &str, detail: &str, level, action| Check {
        title: title.into(),
        detail: detail.into(),
        level,
        action,
    };
    let sync = |resource: &str, status: &str| StatusRow {
        resource: resource.into(),
        status: status.into(),
        rows: "12".into(),
    };
    let options = |list: &[&str]| {
        list.iter()
            .map(|o| ((*o).to_string(), (*o).to_string()))
            .collect::<Vec<_>>()
    };
    rsx! {
        Specimen { name: "campus-sharing-off",
            Card { padded: false,
                ListRow {
                    title: "Friends and live map",
                    subtitle: "Off: the app never contacts the map server. The campus map still works offline.",
                    leading: IconName::Users,
                    trailing: rsx! { Switch { checked: false, label: "Friends and live map", onchange: |_| {} } },
                }
            }
        }
        Specimen { name: "campus-sharing-working",
            Card { padded: false,
                ListRow {
                    title: "Friends and live map",
                    subtitle: "Off: the app never contacts the map server. The campus map still works offline.",
                    leading: IconName::Users,
                    trailing: rsx! { Switch { checked: true, label: "Friends and live map", onchange: |_| {} } },
                }
                ListRow {
                    title: "Share my building on campus",
                    subtitle: "Friends see your approximate location, even with the app closed.",
                    leading: IconName::Map,
                    trailing: rsx! { Switch { checked: true, label: "Share my building on campus", onchange: |_| {} } },
                }
                ReportRows {
                    report: Report {
                        level: Level::Ok,
                        summary: "Campus sharing is working.".into(),
                        checks: vec![check("Phone location", "On", Level::Ok, None)],
                    },
                    on_action: |_| {},
                }
            }
        }
        Specimen { name: "campus-sharing-attention",
            Card { padded: false,
                ListRow {
                    title: "Friends and live map",
                    subtitle: "Off: the app never contacts the map server. The campus map still works offline.",
                    leading: IconName::Users,
                    trailing: rsx! { Switch { checked: true, label: "Friends and live map", onchange: |_| {} } },
                }
                ListRow {
                    title: "Share my building on campus",
                    subtitle: "Friends see your approximate location, even with the app closed.",
                    leading: IconName::Map,
                    trailing: rsx! { Switch { checked: true, label: "Share my building on campus", onchange: |_| {} } },
                }
                ReportRows {
                    report: Report {
                        level: Level::Fail,
                        summary: "Fix the items marked below.".into(),
                        checks: vec![
                            check("Location all the time", "Allowed only while the app is open", Level::Fail, Some(Action::AppSettings)),
                            check("Phone location", "On", Level::Ok, None),
                            check("Battery", "Android may delay updates. Set to Unrestricted.", Level::Warn, Some(Action::BatterySettings)),
                            check("Where", "No campus entry seen yet.", Level::Info, None),
                        ],
                    },
                    on_action: |_| {},
                }
            }
        }
        Specimen { name: "friends-off",
            crate::features::friends::ui::off::FriendsOff { on_turn_on: |()| {} }
        }
        Specimen { name: "details-choices",
            Choice {
                label: "Where do you stay?",
                options: options(&["Hostel", "Day scholar"]),
                selected: Some("Hostel".to_string()),
                error: None,
                onchange: |_| {},
            }
            Choice {
                label: "Appearance",
                options: options(&["Light", "Dark", "Auto"]),
                selected: None,
                error: Some("Choose one".to_string()),
                onchange: |_| {},
            }
        }
        Specimen { name: "support",
            SupportPitch { support: Support::default(), on_support: |()| {} }
        }
        Specimen { name: "support-semester",
            SupportPitch {
                support: Support::supporting(Tier::Semester, Some("2027-06-30T00:00:00.000Z")),
                on_support: |()| {},
            }
        }
        Specimen { name: "support-for-good",
            SupportPitch {
                support: Support::supporting(Tier::Patron, None),
                on_support: |()| {},
            }
        }
        Specimen { name: "sync-status",
            SyncSummary { rows: vec![sync("internal_marks", "ok"), sync("fees", "error")] }
            SyncSummary { rows: vec![sync("internal_marks", "ok"), sync("fees", "ok")] }
            TimingCard { report: crate::features::auth::timing::Report::default(), on_reload: |()| {} }
        }
        Specimen { name: "banner-actions",
            Banner { tone: Tone::Danger, message: "Couldn't save the theme: the disk is full. The previous choice is kept.", on_close: |()| {} }
            Banner { tone: Tone::Info, message: "A new version is ready", action_label: "Update", on_action: |()| {}, on_close: |()| {} }
        }
    }
}

/// The campus map's search box, buttons and info card with worst-case text.
#[component]
fn MapSpecimens() -> Element {
    use crate::features::campus_map::search::PlaceIndex;
    use crate::features::campus_map::ui::building_card::CardLines;
    use crate::features::campus_map::ui::map_controls::MapPreview;
    let map = r#"{"features":[
      {"properties":{"id":"a","name":"Chit Vihar - Old School of Computing and Information Technology","kind":"building","zone":true,"class":"academic","aliases":["School of Computing, Artificial Intelligence and Data Science"]},"geometry":{"type":"Polygon","coordinates":[]}},
      {"properties":{"id":"b","name":"School of Education","kind":"building","zone":true,"class":"academic"},"geometry":{"type":"Polygon","coordinates":[]}},
      {"properties":{"id":"c","name":"Tennis Ground","kind":"area","zone":true,"class":"pitch","aliases":["school ground"]},"geometry":{"type":"Polygon","coordinates":[]}}]}"#;
    let hits = PlaceIndex::from_geojson(map).unwrap().search("school");
    let lines = CardLines {
        title: "Chit Vihar - Old School of Computing and Information Technology".into(),
        facts: "Academic building · 4 floors · ~14 m · 12,480 m² footprint".into(),
        distance: "1.5 km · 25 min walk".into(),
        about: Some("Lecture halls, the computing labs and the placement office. Open from 8 AM to 8 PM on working days, and until noon on Saturdays.".into()),
    };
    rsx! {
        Specimen { name: "map-card",
            MapPreview { query: "", hits: Vec::new(), lines: Some(lines), id: "campus-map" }
        }
        Specimen { name: "map-search",
            MapPreview { query: "school", hits, lines: None, id: "map-b" }
        }
        Specimen { name: "map-search-none",
            MapPreview { query: "averyveryverylongsearchthatfindsnothingatallanywhere", hits: Vec::new(), lines: None, id: "map-c" }
        }
    }
}

/// Full-screen sign-in card (`target/ui-gallery/signin.html`): checked at
/// phone heights with the keyboard open (a short window).
#[component]
fn SignIn() -> Element {
    use crate::ui::primitives::{ButtonSize, FieldKind, TextField};
    rsx! {
        div { class: "ui-theme", "data-theme": "dark",
            crate::features::auth::ui::onboarding::Onboarding {
                step: 2,
                title: "Sign in to the portal",
                subtitle: "Use your SASTRA student portal login. It stays on this device.",
                div { class: "ob-item", style: "--d:1",
                    TextField { label: "Register number", value: "", kind: FieldKind::Number, oninput: |_| {} }
                }
                div { class: "ob-item", style: "--d:2",
                    TextField {
                        label: "Password",
                        value: "",
                        kind: FieldKind::Password,
                        oninput: |_| {},
                        trailing: rsx! {
                            Button { label: "Show", variant: ButtonVariant::Ghost, size: ButtonSize::Sm, onclick: |_| {} }
                        },
                    }
                }
                Banner { tone: Tone::Danger, message: "Wrong register number or password. Check both and try again; the portal locks you out after 5 tries." }
                div { class: "ob-item ob__actions", style: "--d:3",
                    Button { label: "Sign in", size: ButtonSize::Lg, full_width: true, onclick: |_| {} }
                }
            }
        }
    }
}

fn page(css: &str, body: &str, extra_css: &str) -> String {
    let fit = crate::ui::stylesheet::FIT_JS;
    let field = crate::ui::stylesheet::FIELD_JS;
    format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <style>{css}</style><style>.gal.ui-theme{{position:static;display:block}}</style>\
         <style>{extra_css}</style>\
         </head><body><div data-theme=\"dark\" data-family=\"sage\" class=\"gal ui-theme\">{body}</div>\
         <script>{fit}{field}</script></body></html>"
    )
}

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
#[ignore = "writes target/ui-gallery/index.html for tools/ui-check"]
fn ui_gallery() {
    // Global styles plus the ones screens inject themselves.
    let css = [
        crate::ui::stylesheet::full_stylesheet().as_str(),
        crate::features::cgpa::ui::combination_table::CSS,
        crate::features::exam_schedule::ui::timeline::CSS,
        crate::features::academic_calendar::ui::CSS,
        crate::features::mess::ui::week_sheet::CSS,
        crate::features::settings::ui::theme_picker::CSS,
        crate::features::settings::ui::themes_screen::CSS,
        crate::features::campus_map::ui::map_controls::CSS,
    ]
    .concat();
    // Every theme's picture, so tools/ui-check can switch to any theme.
    let pictures: String = crate::ui::theme::palette::all()
        .filter_map(|e| crate::ui::theme::picture_css(e.id))
        .collect();
    let gallery = page(
        &[css.as_str(), popups::EXTRA_CSS, &pictures].concat(),
        &render(Gallery),
        "html,body{height:auto;overflow:auto}.gal{background:var(--c-bg);color:var(--c-text)}\
         .gal-spec{border-bottom:4px dashed #f0f;padding-bottom:8px}\
         .gal-name{font:600 12px monospace;color:#f0f;padding:4px 8px}",
    );
    let signin = page(&css, &render(SignIn), "");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/ui-gallery");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("index.html"), gallery).unwrap();
    std::fs::write(dir.join("signin.html"), signin).unwrap();
}
