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
use crate::ui::primitives::{Button, ButtonVariant, Card, EmptyState, IconName, ListRow, Section};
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
        TabRoot {
            title: "Home",
            icon: IconName::Home,
            blurb: "Today's classes, attendance and quick links will live here.",
            actions: rsx! {
                Button {
                    icon: IconName::Bell,
                    aria_label: "Updates",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| { navigator().push(Route::Updates {}); },
                }
                Button {
                    icon: IconName::User,
                    aria_label: "Profile",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| { navigator().push(Route::Profile {}); },
                }
            },
        }
    }
}

#[component]
pub fn Timetable() -> Element {
    rsx! {
        TabRoot { title: "Timetable", icon: IconName::Clock, blurb: "Your weekly class schedule, day by day." }
    }
}

#[component]
pub fn Attendance() -> Element {
    rsx! {
        TabRoot {
            title: "Attendance",
            icon: IconName::Chart,
            blurb: "Course-wise attendance, bunk planner and hostel logs.",
        }
    }
}

#[component]
pub fn CampusMap() -> Element {
    let mut open = use_signal(|| false);
    if open() {
        return rsx! {
            campus_map::CampusMap { on_close: move |()| open.set(false) }
        };
    }
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Campus map" } },
            EmptyState {
                icon: IconName::Map,
                title: "Find your way around campus",
                message: "Offline map with live building detection.",
                action_label: "Open map",
                on_action: move |()| open.set(true),
            }
        }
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

detail_screens! {
    Marks => "Internal marks", FileText, "CIA, assignment and lab marks per course.";
    Grades => "Grades & CGPA", Award, "Semester grades, CGPA trend and planner.";
    Exams => "Exam schedule", Clipboard, "Dates, sessions and venues for your exams.";
    Hostel => "Hostel", Building, "Room details and in/out attendance.";
    Courses => "Courses", Book, "Courses you're registered for this semester.";
    Profile => "Profile", User, "Your student record from the portal.";
    Updates => "Updates", Bell, "Latest news and circulars from SASTRA.";
    Curriculum => "Curriculum", Book, "Programme structure and syllabus.";
    Faculty => "Faculty", Users, "Search the faculty directory.";
    Calendar => "Academic calendar", Calendar, "Holidays, CIA weeks and events.";
    Friends => "Friends", Users, "See when your friends are free.";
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
