//! UI gallery for layout checks: renders real components with worst-case data
//! (₹ crores, long names, many badges) to `target/ui-gallery/index.html`.
//!
//! `cargo test ui_gallery -- --ignored` writes it; `tools/ui-check` loads it in
//! Chromium at phone widths and font scales and reports anything that spills
//! out of its box.

use dioxus::prelude::*;

use crate::features::cgpa::logic::attempts::test_util::att;
use crate::features::cgpa::logic::gpa::semesters;
use crate::features::cgpa::ui::semester_timeline::SemesterTimeline;
use crate::ui::primitives::{
    Align, Axis, Badge, Banner, Button, ButtonVariant, Card, CardVariant, Grid, IconName, ListRow,
    ProgressBar, SectionHeader, Stack, StatTile, Text, TextVariant,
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
        (1, "NOV 2024", &[("A", 3), ("B", 3), ("C", 2)]),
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
                        Text { variant: TextVariant::Heading, tone: Tone::Warning, "74.38%" }
                    }
                    ProgressBar { value: 74.38, tone: Tone::Warning, label: "Overall attendance" }
                    Text { variant: TextVariant::Caption, "1,234 present · 456 absent · 1,690 total" }
                }
            }
            SectionHeader { title: "Quick links" }
            LinkGrid { tiles, onselect: |_| {} }
        }
        Specimen { name: "grades-timeline",
            SemesterTimeline { semesters: grades_fixture(), on_open: |_| {} }
        }
        Specimen { name: "fees-balance",
            Banner { tone: Tone::Danger, message: "₹12,34,567 of fees is overdue since 12 Aug 2026. Pay before the portal locks your results." }
            Card { variant: CardVariant::Main,
                Stack { gap: Space::Md,
                    Text { variant: TextVariant::Label, "Total due" }
                    Text { variant: TextVariant::Title, "₹12,34,56,789" }
                    Stack { axis: Axis::Horizontal, gap: Space::Sm, wrap: true,
                        Badge { label: "₹12,34,567 overdue", tone: Tone::Danger }
                        Badge { label: "₹1,23,45,678 processing", tone: Tone::Info }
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
                        Badge { label: "Overdue", tone: Tone::Danger }
                        Badge { label: "Updated", tone: Tone::Primary, solid: true }
                    },
                }
                ListRow {
                    title: "Hostel",
                    subtitle: "No due date",
                    trailing: rsx! { Text { variant: TextVariant::Body, "₹98,500" } },
                    below: rsx! { Badge { label: "Processing", tone: Tone::Info } },
                }
            }
        }
        Specimen { name: "attendance",
            crate::features::attendance::ui::summary_card::SummaryCard {
                summary: crate::features::attendance::model::Summary { present: 1234, absent: 456, total: 1690, percent: Some(73.02) },
                target: crate::features::attendance::model::Target(75),
                on_target: |_| {},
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
                on_target: |_| {},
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
        Specimen { name: "mess",
            crate::features::mess::ui::meal_items::MealItems {
                items: ["Idli", "Sambar", "Coconut chutney", "Medu vada with extra crispy onion filling", "Tea / Coffee / Milk", "Banana"]
                    .iter()
                    .map(|n| crate::features::mess::model::MenuItem { name: (*n).to_string(), diet: crate::features::mess::model::Diet::Veg })
                    .collect::<Vec<_>>(),
                limit: 4,
            }
        }
        Specimen { name: "topbar",
            crate::ui::layout::TopBar {
                title: "Hello, Venkatasubramanian",
                subtitle: "123456789012",
                actions: rsx! {
                    Button { icon: IconName::Bell, aria_label: "Updates", variant: ButtonVariant::Ghost, onclick: |_| {} }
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
                                span { class: "ex-item__code", "MEC301R01" }
                                Badge { label: "End semester", tone: Tone::Primary }
                                Badge { label: "Date set by you", tone: Tone::Neutral, icon: IconName::Pencil }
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
            div { class: "ui-themes",
                crate::features::settings::ui::themes_screen::ThemeBrowser {
                    scheme: crate::ui::theme::Scheme::Dark,
                    selected: "midas-dark",
                    font: crate::ui::theme::Font::Auto,
                    onpick: |_| {},
                    onkey: |_| {},
                }
                crate::features::settings::ui::theme_preview::ThemePreview {
                    id: "swiss-light",
                    name: "Swiss",
                    font: crate::ui::theme::Font::Auto,
                }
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
        MapSpecimens {}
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
#[component]
fn ComponentSpecimens() -> Element {
    use crate::ui::primitives::{EmptyState, SkeletonRows};
    rsx! {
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

/// Rows that Mess and Faculty style themselves, with made-up people and food.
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
        Specimen { name: "mess-week",
            div { class: "mw-strip",
                for (wd, num) in [("Mon", 21), ("Tue", 22), ("Wed", 23), ("Thu", 24), ("Fri", 25), ("Sat", 26), ("Sun", 27)] {
                    button { key: "{wd}", class: if num == 23 { "mw-day mw-day--on" } else { "mw-day" },
                        span { class: "mw-day__wd ui-fit", "{wd}" }
                        span { class: "mw-day__num ui-fit", "{num}" }
                    }
                }
            }
            div { class: "mw-date",
                span { "Wednesday, 23 December" }
                Badge { label: "Today", tone: Tone::Primary }
            }
            section { class: "mw-meal mw-meal--now",
                div { class: "mw-meal__head",
                    span { class: "mw-meal__name", "Breakfast" }
                    span { class: "mw-meal__time", "7:00 AM – 9:00 AM" }
                    Badge { label: "Now", tone: Tone::Success }
                }
                ul { class: "mw-items",
                    for item in ["Idli", "Medu vada with extra crispy onion filling"] {
                        li { key: "{item}", class: "mw-item",
                            span { class: "mw-dot", style: "background:var(--c-success)" }
                            "{item}"
                        }
                    }
                }
            }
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
         <style>{css}</style><style>{extra_css}</style>\
         </head><body><div data-theme=\"dark\" data-family=\"sage\" class=\"gal\">{body}</div>\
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
        crate::features::exam_schedule::ui::timeline::CSS,
        crate::features::academic_calendar::ui::CSS,
        crate::features::mess::ui::week_sheet::CSS,
        crate::features::settings::ui::theme_preview::CSS,
        crate::features::settings::ui::themes_screen::CSS,
        crate::features::campus_map::ui::map_controls::CSS,
    ]
    .concat();
    let gallery = page(
        &css,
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
