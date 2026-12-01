//! Every navigable screen and its URL path.
//!
//! Plain enum for now: the app still switches screens with `app::nav::Tab`.
//! When the feature screens exist, enable the dioxus `router` feature, derive
//! `Routable`, turn each `path:` doc line into `#[route(..)]`, wrap the tab
//! roots in `#[layout(AppShell)]`, and import each feature's screen component
//! under its variant name.

/// Every navigable screen. Tab roots sit directly under the `AppShell` layout;
/// detail screens are pushed on top (tab bar hidden, TopBar shows Back).
#[derive(Clone, Debug, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    /// Portal login + captcha. Outside the shell (no tab bar).
    /// path: `/login`
    Login {},

    // layout: AppShell (tab roots and detail screens below)
        // ── Tab roots ──
        /// path: `/`
        Home {},
        /// path: `/timetable`
        Timetable {},
        /// path: `/attendance`
        Attendance {},
        /// path: `/map`
        CampusMap {},
        /// path: `/more`
        More {},
        // ── Pushed detail screens ──
        /// path: `/marks`
        Marks {},
        /// path: `/grades`
        Grades {},
        /// path: `/exams`
        Exams {},
        /// path: `/hostel`
        Hostel {},
        /// path: `/courses`
        Courses {},
        /// path: `/profile`
        Profile {},
        /// path: `/updates`
        Updates {},
        /// path: `/curriculum`
        Curriculum {},
        /// path: `/faculty`
        Faculty {},
        /// path: `/calendar`
        Calendar {},
        /// path: `/friends`
        Friends {},
        /// path: `/settings`
        Settings {},
    // end layout

    /// Unknown path → EmptyState with a "Go home" action.
    /// path: `/:..segments`
    NotFound { segments: Vec<String> },
}

impl Route {
    /// True for every route except `Login`/`NotFound`; the shell redirects to
    /// `Login` when no session exists.
    pub fn requires_session(&self) -> bool {
        todo!()
    }

    /// The bottom tab this route belongs to (detail screens map to their
    /// parent tab, e.g. `Marks` → `AppTab::More`), so the tab bar highlights it.
    pub fn tab(&self) -> Option<super::AppTab> {
        todo!()
    }

    /// True for tab roots; false for pushed detail screens.
    pub fn is_tab_root(&self) -> bool {
        todo!()
    }
}
