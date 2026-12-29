//! Route screens: one component per `ui::layout::Route` variant.
//!
//! These are placeholders that establish the app's structure (tab roots,
//! pushed detail screens, navigation). Each is replaced by the feature's own
//! screen (`features/<name>/ui/screen.rs`) as that feature is built.

use dioxus::prelude::*;

use crate::features::campus_map;
use crate::ui::layout::{Route, Screen, TopBar};
use crate::ui::primitives::{
    Align, Avatar, AvatarSize, Axis, Button, ButtonVariant, Card, CardVariant, EmptyState, Icon,
    IconName, ListRow, Section, Stack, Text, TextVariant,
};
use crate::ui::Space;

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

/// One More-menu entry: title, icon, destination, and an optional hint.
type Link = (&'static str, IconName, Route);

/// The hint under a More row (only "Support opennet" has one).
fn hint(title: &str) -> Option<&'static str> {
    (title == SUPPORT_ROW).then_some("Help keep opennet free")
}

/// The title of the More row that opens the Fundraiser.
const SUPPORT_ROW: &str = "Support opennet";

#[component]
fn LinkGroup(title: String, links: Vec<Link>) -> Element {
    rsx! {
        Section { title,
            Card { padded: false,
                for (t, icon, route) in links {
                    ListRow {
                        key: "{t}",
                        title: t,
                        subtitle: hint(t).map(str::to_owned),
                        leading: icon,
                        plain: true,
                        onclick: move |_| { navigator().push(route.clone()); },
                    }
                }
            }
        }
    }
}

/// Top of More: the active account's avatar, name and register number;
/// opens the Account screen.
#[component]
fn AccountCard() -> Element {
    let auth = crate::features::auth::use_auth();
    let active = auth.active_id();
    let entry = auth.accounts().into_iter().find(|a| a.id == active);
    let (name, reg_no) = entry.map_or_else(
        || ("Your account".to_owned(), None),
        |a| (a.label(), a.name.is_some().then(|| a.reg_no.clone())),
    );
    rsx! {
        Card {
            variant: CardVariant::Elevated,
            onclick: move |_| { navigator().push(Route::Account {}); },
            Stack { axis: Axis::Horizontal, gap: Space::Md, align: Align::Center,
                Avatar { name: name.clone(), size: AvatarSize::Md }
                div { style: "flex:1;min-width:0",
                    Text { variant: TextVariant::Heading, truncate: true, "{name}" }
                    Text { variant: TextVariant::Caption,
                        {reg_no.unwrap_or_else(|| "View and manage your account".to_owned())}
                    }
                }
                Icon { name: IconName::ChevronRight, size: 18 }
            }
        }
    }
}

/// The More menu's link groups. Day scholars have no Hostel entry; the
/// developer-tools row exists only on dev builds, and the Microsoft Store
/// build has no Support row.
fn more_groups(day_scholar: bool) -> [(&'static str, Vec<Link>); 3] {
    let mut campus = vec![
        ("Updates", IconName::Bell, Route::Updates {}),
        ("Faculty", IconName::Graduation, Route::Faculty {}),
    ];
    if !day_scholar {
        campus.push(("Hostel", IconName::Building, Route::Hostel {}));
    }
    campus.push(("Friends", IconName::Users, Route::Friends {}));
    let mut app = vec![
        ("Themes", IconName::Sun, Route::Themes {}),
        ("Notifications", IconName::Alert, Route::Notifications {}),
        (SUPPORT_ROW, IconName::Heart, Route::Fundraiser {}),
        ("Report a problem", IconName::Message, Route::Feedback {}),
        ("About opennet", IconName::Info, Route::About {}),
    ];
    if crate::core::channel::STORE {
        app.retain(|l| l.0 != SUPPORT_ROW);
    }
    if crate::core::channel::DEVELOPER_TOOLS {
        app.push(("Developer tools", IconName::Settings, Route::DevTools {}));
    }
    let academics = vec![
        ("Internal marks", IconName::FileText, Route::Marks {}),
        ("Grades & CGPA", IconName::Award, Route::Grades {}),
        ("Exam schedule", IconName::Clipboard, Route::Exams {}),
        ("Courses", IconName::Book, Route::Courses {}),
        ("Academic calendar", IconName::Calendar, Route::Calendar {}),
        ("Fees", IconName::CreditCard, Route::Fees {}),
    ];
    [("Academics", academics), ("Campus", campus), ("App", app)]
}

/// One row of the menu.
#[component]
fn LinkRow(link: Link) -> Element {
    let (title, icon, route) = link;
    rsx! {
        ListRow {
            title,
            subtitle: hint(title).map(str::to_owned),
            leading: icon,
            plain: true,
            onclick: move |_| { navigator().push(route.clone()); },
        }
    }
}

/// Every group of the More menu below the account card. In App, the
/// "Check for updates" row sits after Themes and Notifications.
#[component]
pub(crate) fn MoreLinks(day_scholar: bool) -> Element {
    let [academics, campus, mut app] = more_groups(day_scholar);
    // The demo has no account to support from.
    if crate::features::demo::active() {
        app.1.retain(|l| l.0 != SUPPORT_ROW);
    }
    let (head, tail) = app.1.split_at(2);
    rsx! {
        LinkGroup { title: academics.0, links: academics.1 }
        LinkGroup { title: campus.0, links: campus.1 }
        Section { title: app.0,
            Card { padded: false,
                for link in head.iter().cloned() {
                    LinkRow { key: "{link.0}", link }
                }
                if !crate::core::channel::STORE {
                    crate::features::app_update::CheckForUpdatesRow {}
                }
                for link in tail.iter().cloned() {
                    LinkRow { key: "{link.0}", link }
                }
            }
        }
    }
}

#[component]
pub fn More() -> Element {
    let day_scholar = crate::features::student_details::use_details().is_day_scholar();
    rsx! {
        Screen {
            header: rsx! {
                TopBar {
                    title: "More",
                    actions: rsx! {
                        Button {
                            icon: IconName::Share,
                            aria_label: "Share opennet",
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| { navigator().push(Route::Share {}); },
                        }
                    },
                }
            },
            AccountCard {}
            MoreLinks { day_scholar }
        }
    }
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

/// Friends: one list for the map and timetables, QR add, management.
#[component]
pub fn Friends() -> Element {
    rsx! {
        crate::features::friends::FriendsScreen {}
    }
}

/// The Timetable screen opened on its Friends tab.
#[component]
pub fn TimetableFriends() -> Element {
    rsx! {
        crate::features::timetable::ui::screen::FriendsScreen {}
    }
}

#[component]
pub fn Grades() -> Element {
    rsx! {
        crate::features::cgpa::ui::CgpaScreen {}
    }
}

#[component]
pub fn Calendar() -> Element {
    rsx! {
        crate::features::academic_calendar::AcademicCalendarScreen {}
    }
}

#[component]
pub fn Hostel() -> Element {
    rsx! {
        crate::features::attendance::hostel::ui::HostelAttendanceScreen {}
    }
}

#[component]
pub fn Fees() -> Element {
    rsx! {
        crate::features::fees::FeesScreen {}
    }
}

#[component]
pub fn Courses() -> Element {
    rsx! {
        crate::features::courses::CoursesScreen {}
    }
}

#[component]
pub fn CourseSyllabus(code: String) -> Element {
    rsx! {
        crate::features::syllabus::SyllabusViewerScreen { code }
    }
}

#[component]
pub fn Updates() -> Element {
    rsx! {
        crate::features::updates::UpdatesScreen {}
    }
}

#[component]
pub fn Curriculum() -> Element {
    rsx! {
        crate::features::syllabus::ui::curriculum::CurriculumScreen {}
    }
}

#[component]
pub fn Faculty() -> Element {
    rsx! {
        crate::features::faculty::FacultyScreen {}
    }
}

/// Old `/settings` links: Settings is split into Account, Themes,
/// Notifications and Developer tools, so land on More.
#[component]
pub fn Settings() -> Element {
    use_effect(|| {
        navigator().replace(Route::More {});
    });
    rsx! {}
}

#[component]
pub fn Account() -> Element {
    rsx! {
        crate::features::settings::AccountScreen {}
    }
}

#[component]
pub fn Themes() -> Element {
    rsx! {
        crate::features::settings::ThemesScreen {}
    }
}

#[component]
pub fn Notifications() -> Element {
    rsx! {
        crate::features::settings::NotificationsScreen {}
    }
}

#[component]
pub fn DevTools() -> Element {
    rsx! {
        crate::features::settings::DevToolsScreen {}
    }
}

#[component]
pub fn Share() -> Element {
    rsx! {
        crate::features::share::ShareScreen {}
    }
}

#[component]
pub fn Feedback() -> Element {
    rsx! {
        crate::features::feedback::FeedbackScreen {}
    }
}

#[component]
pub fn Fundraiser() -> Element {
    rsx! {
        crate::features::fundraiser::FundraiserScreen {}
    }
}

#[component]
pub fn About() -> Element {
    rsx! {
        crate::features::about::AboutScreen {}
    }
}

#[component]
pub fn Profile() -> Element {
    rsx! {
        crate::features::student_details::ProfileScreen {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn more_menu_has_every_link_with_its_own_icon() {
        let all: Vec<Link> = more_groups(false).into_iter().flat_map(|g| g.1).collect();
        let dev = usize::from(crate::core::channel::DEVELOPER_TOOLS);
        assert_eq!(all.len(), 15 + dev);
        for (i, a) in all.iter().enumerate() {
            assert!(
                all[i + 1..].iter().all(|b| a.1 != b.1 && a.2 != b.2),
                "{} shares an icon or a destination",
                a.0
            );
        }
        let day: Vec<Link> = more_groups(true).into_iter().flat_map(|g| g.1).collect();
        assert_eq!(day.len(), 14 + dev);
        assert!(day.iter().all(|l| l.0 != "Hostel"));
        for list in [&all, &day] {
            assert!(
                list.iter()
                    .any(|l| l.0 == SUPPORT_ROW && l.2 == Route::Fundraiser {}),
                "Support opennet opens the Fundraiser, in every build"
            );
        }
    }
}
