//! Route table for `dioxus-router` (requires enabling the `router` feature on
//! the `dioxus` dependency when wiring). Each variant's component is the
//! feature's `ui::screen` component, imported here at wiring time.

use super::shell::AppShell;
use dioxus::prelude::*;
// Wiring: `use crate::features::<f>::ui::screen::<Screen> as <Variant>;` per variant.

/// Every navigable screen. Tab roots sit directly under the `AppShell` layout;
/// detail screens are pushed on top (tab bar hidden, TopBar shows Back).
#[derive(Clone, Debug, PartialEq, Routable)]
#[rustfmt::skip]
pub enum Route {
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
        #[route("/courses")]
        Courses {},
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
        #[route("/settings")]
        Settings {},
    #[end_layout]

    /// Unknown path → EmptyState with a "Go home" action.
    #[route("/:..segments")]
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
