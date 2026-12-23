//! Every navigable screen and its URL path.
//!
//! Each variant renders the component of the same name. Today those are the
//! placeholder screens in `crate::screens`; as a feature's screen lands,
//! import it here under the variant name instead.

use dioxus::prelude::*;

use super::app_tab::AppTab;
use super::shell::AppShell;
#[allow(clippy::wildcard_imports)]
use crate::screens::*;

/// Every navigable screen. Tab roots sit directly under the `AppShell` layout;
/// detail screens are pushed on top (tab bar hidden, TopBar shows Back).
#[derive(Routable, Clone, Debug, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    /// Continue with Google (the app's own account). First screen; no tab bar.
    #[route("/welcome")]
    Welcome {},
    /// Portal login + captcha. Outside the shell (no tab bar).
    #[route("/login")]
    Login {},

    #[layout(AppShell)]
        // ── Tab roots ──
        #[route("/")]
        Home {},
        #[route("/timetable")]
        Timetable {},
        #[route("/attendance")]
        Attendance {},
        #[route("/map")]
        CampusMap {},
        #[route("/more")]
        More {},
        // ── Pushed detail screens ──
        #[route("/marks")]
        Marks {},
        #[route("/grades")]
        Grades {},
        #[route("/exams")]
        Exams {},
        #[route("/hostel")]
        Hostel {},
        #[route("/fees")]
        Fees {},
        #[route("/courses")]
        Courses {},
        #[route("/courses/:code/syllabus")]
        CourseSyllabus { code: String },
        #[route("/profile")]
        Profile {},
        #[route("/updates")]
        Updates {},
        #[route("/curriculum")]
        Curriculum {},
        #[route("/faculty")]
        Faculty {},
        #[route("/calendar")]
        Calendar {},
        #[route("/friends")]
        Friends {},
        #[route("/timetable/friends")]
        TimetableFriends {},
        #[route("/settings")]
        Settings {},
        #[route("/account")]
        Account {},
        #[route("/themes")]
        Themes {},
        #[route("/notifications")]
        Notifications {},
        #[route("/developer-tools")]
        DevTools {},
        #[route("/support")]
        Fundraiser {},
        #[route("/about")]
        About {},
        #[route("/share")]
        Share {},
        #[route("/feedback")]
        Feedback {},
        #[route("/settings/sync-status")]
        SyncStatus {},
    #[end_layout]

    /// Unknown path → EmptyState with a "Go home" action.
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

impl Route {
    /// True for every route except `Login`/`NotFound`; the shell redirects to
    /// `Login` when no session exists.
    pub fn requires_session(&self) -> bool {
        !matches!(
            self,
            Self::Welcome {} | Self::Login {} | Self::NotFound { .. }
        )
    }

    /// The bottom tab this route belongs to (detail screens map to their
    /// parent tab, e.g. `Marks` → `AppTab::More`), so the tab bar highlights it.
    pub fn tab(&self) -> Option<AppTab> {
        match self {
            Self::Welcome {} | Self::Login {} | Self::NotFound { .. } => None,
            Self::Home {} => Some(AppTab::Home),
            Self::Timetable {} | Self::TimetableFriends {} => Some(AppTab::Timetable),
            Self::Attendance {} | Self::Hostel {} => Some(AppTab::Attendance),
            Self::CampusMap {} => Some(AppTab::Map),
            Self::More {}
            | Self::Marks {}
            | Self::Grades {}
            | Self::Exams {}
            | Self::Fees {}
            | Self::Courses {}
            | Self::CourseSyllabus { .. }
            | Self::Profile {}
            | Self::Updates {}
            | Self::Curriculum {}
            | Self::Faculty {}
            | Self::Calendar {}
            | Self::Friends {}
            | Self::Settings {}
            | Self::Account {}
            | Self::Themes {}
            | Self::Notifications {}
            | Self::DevTools {}
            | Self::Fundraiser {}
            | Self::About {}
            | Self::Share {}
            | Self::Feedback {}
            | Self::SyncStatus {} => Some(AppTab::More),
        }
    }

    /// True for tab roots; false for pushed detail screens.
    pub fn is_tab_root(&self) -> bool {
        self.tab().is_some_and(|t| t.root() == *self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_roots_and_details() {
        for tab in AppTab::ALL {
            let root = tab.root();
            assert!(root.is_tab_root(), "{root:?}");
            assert_eq!(root.tab(), Some(tab));
        }
        assert!(!Route::Marks {}.is_tab_root());
        assert_eq!(Route::Marks {}.tab(), Some(AppTab::More));
        assert!(!Route::Login {}.requires_session());
        for route in [
            Route::Settings {},
            Route::Account {},
            Route::Themes {},
            Route::Notifications {},
            Route::DevTools {},
            Route::Fundraiser {},
        ] {
            assert!(route.requires_session(), "{route:?}");
            assert_eq!(route.tab(), Some(AppTab::More), "{route:?}");
        }
    }
}
