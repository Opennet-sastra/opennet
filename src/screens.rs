//! Route screens: one component per `ui::layout::Route` variant.
//!
//! These are placeholders that establish the app's structure (tab roots,
//! pushed detail screens, navigation). Each is replaced by the feature's own
//! screen (`features/<name>/ui/screen.rs`) as that feature is built.

use dioxus::prelude::*;

use crate::features::account::ui::GoogleAccountSection;
use crate::features::auth::ui::SignOutSection;
use crate::features::campus_map;
use crate::features::student_details::ui::DetailsSection;
use crate::ui::layout::{Route, Screen, TopBar};
use crate::ui::primitives::{Card, EmptyState, IconName, ListRow, Section};
use crate::ui::ThemeModePicker;

/// Placeholder body for a screen whose feature is not built yet.
#[component]
fn ComingSoon(icon: IconName, title: String, message: String) -> Element {
    rsx! {
        EmptyState { icon, title, message }
    }
}

/// A tab root: large title, no Back button, tab bar visible.
#[component]
fn TabRoot(title: String, icon: IconName, blurb: String, actions: Option<Element>) -> Element {
    rsx! {
        Screen {
            header: rsx! { TopBar { title: title.clone(), actions } },
            ComingSoon { icon, title: "{title} is on its way", message: blurb }
        }
    }
}

/// A pushed detail screen: Back button, tab bar hidden.
#[component]
fn Detail(title: String, icon: IconName, blurb: String) -> Element {
    rsx! {
        Screen {
            header: rsx! { TopBar { title: title.clone(), back: true } },
            ComingSoon { icon, title: "{title} is on its way", message: blurb }
        }
    }
}

// ── Outside the shell ──────────────────────────────────────────────────────

pub use crate::features::account::Welcome;
pub use crate::features::auth::{Login, SyncStatus};

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    let path = segments.join("/");
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Not found", back: true } },
            EmptyState {
                icon: IconName::Compass,
                title: "Nothing here",
                message: "There's no screen at /{path}.",
                action_label: "Go home",
                on_action: move |()| { navigator().replace(Route::Home {}); },
            }
        }
    }
}

// ── Tab roots ──────────────────────────────────────────────────────────────

#[component]
pub fn Home() -> Element {
    rsx! {
        crate::features::home::HomeScreen {}
    }
}

#[component]
pub fn Timetable() -> Element {
    rsx! {
        crate::features::timetable::TimetableScreen {}
    }
}

#[component]
pub fn Attendance() -> Element {
    rsx! {
        crate::features::attendance::ui::AttendanceScreen {}
    }
}

#[component]
pub fn CampusMap() -> Element {
    rsx! {
        campus_map::CampusMap {}
    }
}

/// One More-menu entry: title, subtitle, icon, destination.
type Link = (&'static str, &'static str, IconName, Route);

#[component]
fn LinkGroup(title: String, links: Vec<Link>) -> Element {
    rsx! {
        Section { title,
            Card { padded: false,
                for (t, sub, icon, route) in links {
                    ListRow {
                        key: "{t}",
                        title: t,
                        subtitle: sub,
                        leading: icon,
                        onclick: move |_| { navigator().push(route.clone()); },
                    }
                }
            }
        }
    }
}

#[component]
pub fn More() -> Element {
    let groups: [(&str, Vec<Link>); 3] = [
        (
            "Academics",
            vec![
                (
                    "Internal marks",
                    "CIA and assignment scores",
                    IconName::FileText,
                    Route::Marks {},
                ),
                (
                    "Grades & CGPA",
                    "Semester results and calculator",
                    IconName::Award,
                    Route::Grades {},
                ),
                (
                    "Exam schedule",
                    "Upcoming exams and halls",
                    IconName::Clipboard,
                    Route::Exams {},
                ),
                (
                    "Courses",
                    "This semester's registered courses",
                    IconName::Book,
                    Route::Courses {},
                ),
                (
                    "Curriculum",
                    "Programme syllabus by semester",
                    IconName::Book,
                    Route::Curriculum {},
                ),
                (
                    "Academic calendar",
                    "Holidays, CIAs and events",
                    IconName::Calendar,
                    Route::Calendar {},
                ),
            ],
        ),
        (
            "Campus",
            vec![
                (
                    "Updates",
                    "News and circulars",
                    IconName::Bell,
                    Route::Updates {},
                ),
                (
                    "Faculty",
                    "Directory and contacts",
                    IconName::Users,
                    Route::Faculty {},
                ),
                (
                    "Hostel",
                    "Room and in/out logs",
                    IconName::Building,
                    Route::Hostel {},
                ),
                (
                    "Friends",
                    "Compare timetables",
                    IconName::Users,
                    Route::Friends {},
                ),
            ],
        ),
        (
            "You",
            vec![
                (
                    "Profile",
                    "Your student details",
                    IconName::User,
                    Route::Profile {},
                ),
                (
                    "Fees",
                    "Dues, payments and receipts",
                    IconName::FileText,
                    Route::Fees {},
                ),
                (
                    "Settings",
                    "Appearance and preferences",
                    IconName::Settings,
                    Route::Settings {},
                ),
            ],
        ),
    ];
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "More" } },
            for (title, links) in groups {
                LinkGroup {
                    key: "{title}",
                    title,
                    links,
                }
            }
        }
    }
}

// ── Pushed detail screens ──────────────────────────────────────────────────

macro_rules! detail_screens {
    ($($name:ident => $title:literal, $icon:ident, $blurb:literal;)*) => {$(
        #[component]
        pub fn $name() -> Element {
            rsx! { Detail { title: $title, icon: IconName::$icon, blurb: $blurb } }
        }
    )*};
}

#[component]
pub fn Marks() -> Element {
    rsx! {
        crate::features::internal_marks::ui::InternalMarksScreen {}
    }
}

#[component]
pub fn Exams() -> Element {
    rsx! {
        crate::features::exam_schedule::ExamScheduleScreen {}
    }
}

detail_screens! {
    Profile => "Profile", User, "Your student record from the portal.";
    Friends => "Friends", Users, "See when your friends are free.";
}

#[component]
pub fn Grades() -> Element {
    rsx! {
        crate::features::cgpa::ui::CgpaScreen {}
pub fn Calendar() -> Element {
        crate::features::academic_calendar::AcademicCalendarScreen {}
pub fn Hostel() -> Element {
        crate::features::attendance::hostel::ui::HostelAttendanceScreen {}
pub fn Courses() -> Element {
        crate::features::courses::CoursesScreen {}
    }
}

#[component]
pub fn Fees() -> Element {
        crate::features::fees::FeesScreen {}
pub fn Updates() -> Element {
    rsx! {
        crate::features::updates::UpdatesScreen {}
    }
}

#[component]
pub fn Curriculum() -> Element {
        crate::features::syllabus::ui::curriculum::CurriculumScreen {}
pub fn Faculty() -> Element {
        crate::features::faculty::FacultyScreen {}
    }
}

#[component]
pub fn Settings() -> Element {
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Settings", back: true } },
            Section { title: "Appearance",
                Card { ThemeModePicker {} }
            }
            GoogleAccountSection {}
            DetailsSection {}
            SignOutSection {}
            Section { title: "Developer",
                Card { padded: false,
                    ListRow {
                        title: "Sync status",
                        subtitle: "What the last sync stored, per resource.",
                        leading: IconName::Refresh,
                        onclick: move |_| { navigator().push(Route::SyncStatus {}); },
                    }
                }
            }
            Section { title: "About",
                Card { padded: false,
                    ListRow { title: "Version", value: env!("CARGO_PKG_VERSION") }
                    ListRow { title: "Built on", value: "sastrakit" }
                }
            }
        }
    }
}
