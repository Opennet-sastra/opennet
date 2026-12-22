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
            StatTile {
                value: "5 classes",
                label: "Today",
                hint: "Mon's order · Next: Engineering Thermodynamics and Heat Transfer · 11:00 AM",
                icon: IconName::Calendar,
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
            SectionHeader { title: "Quick links", large: true }
            LinkGrid { tiles, onselect: |_| {} }
        }
        Specimen { name: "grades-timeline",
            SemesterTimeline { semesters: grades_fixture(), on_open: |_| {} }
        }
        Specimen { name: "fees-balance",
            Banner { tone: Tone::Danger, message: "₹12,34,567 of fees is overdue since 12 Aug 2026. Pay before the portal locks your results." }
            Card { variant: CardVariant::Elevated,
                Stack { gap: Space::Md,
                    Text { variant: TextVariant::Label, "Total due" }
                    Text { variant: TextVariant::Title, "₹12,34,56,789" }
                    Stack { axis: Axis::Horizontal, gap: Space::Sm, wrap: true,
                        Badge { label: "₹12,34,567 overdue", tone: Tone::Danger }
                        Badge { label: "₹1,23,45,678 processing", tone: Tone::Info }
                    }
                    Text { variant: TextVariant::Caption, "Oldest due date: 12 Aug 2026" }
                    Button { label: "Pay now", variant: ButtonVariant::Primary, full_width: true, onclick: |_| {} }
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
            Card { padded: false,
                crate::features::attendance::ui::course_row::CourseRow {
                    course: course_view("CSE300R01", "Design and Analysis of Algorithms with Advanced Data Structures Laboratory", 123, 45),
                    target: crate::features::attendance::model::Target(75),
                    on_open: |()| {},
                }
                crate::features::attendance::ui::course_row::CourseRow {
                    course: course_view("MAT101", "Maths", 10, 0),
                    target: crate::features::attendance::model::Target(75),
                }
            }
        }
        Specimen { name: "cgpa",
            crate::features::cgpa::ui::hero::CgpaHero {
                snapshot: crate::features::cgpa::logic::gpa::snapshot(grades_attempts(), &[]),
                hidden: false,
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
            crate::features::internal_marks::ui::course_card::CourseCard {
                course: marks_fixture(),
                is_new: true,
                expanded: true,
                on_toggle: |_| {},
            }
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
        Specimen { name: "calendar",
            crate::features::academic_calendar::ui::header::CalendarHeader {
                track_label: Some("B.Tech / B.Tech + M.Tech (Integrated) — III Year Odd Semester".to_string()),
                refreshing: false,
                on_search: |()| {},
                on_today: |()| {},
                on_pick_track: |()| {},
                on_legend: |()| {},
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
            nav { class: "ui-tabbar", role: "tablist",
                for (label, icon, on) in [("Timetable", IconName::Calendar, false), ("Attendance", IconName::Clipboard, true), ("Home", IconName::Building, false), ("Map", IconName::Map, false), ("More", IconName::Settings, false)] {
                    button { key: "{label}", class: if on { "ui-tabbar__item ui-tabbar__item--active" } else { "ui-tabbar__item" },
                        span { class: "ui-tabbar__pill",
                            crate::ui::primitives::Icon { name: icon, size: 22 }
                            span { class: "ui-tabbar__label ui-fit", "{label}" }
                        }
                    }
                }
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
                    h2 { class: "ui-sheet__title", "Absent hours — Design and Analysis of Algorithms" }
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
        Specimen { name: "rows",
            Card { padded: false,
                ListRow { title: "Register number", value: "1234567890123", leading: IconName::User }
                ListRow { title: "Email", value: "a.very.long.student.email.address@sastra.ac.in", leading: IconName::User }
                ListRow { title: "Notifications for class reminders and attendance drops", subtitle: "Every weekday 15 minutes before each class starts", chevron: true, onclick: |_| {} }
            }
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
