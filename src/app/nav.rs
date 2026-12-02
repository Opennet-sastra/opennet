//! Screens and the two navigation panels (public, and private after login).

use dioxus::prelude::*;
use sastrakit_legacy::SyncService;

use super::public_data::load_public;
use super::AppState;
use crate::ui::legacy::TabButton;

/// Every screen the app can show.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    // Portal (needs login)
    Profile,
    Attendance,
    Marks,
    Grades,
    Exams,
    Hostel,
    Absent,
    Courses,
    // Public website (no login)
    Updates,
    Curriculum,
    Faculty,
    Calendar,
    Map,
}

impl Tab {
    pub const PUBLIC: [Tab; 5] = [
        Tab::Updates,
        Tab::Curriculum,
        Tab::Faculty,
        Tab::Calendar,
        Tab::Map,
    ];
    pub const PRIVATE: [Tab; 8] = [
        Tab::Profile,
        Tab::Attendance,
        Tab::Marks,
        Tab::Grades,
        Tab::Exams,
        Tab::Hostel,
        Tab::Absent,
        Tab::Courses,
    ];

    /// Button label.
    pub fn label(self) -> &'static str {
        match self {
            Tab::Profile => "Profile",
            Tab::Attendance => "Attendance",
            Tab::Marks => "Marks",
            Tab::Grades => "Grades",
            Tab::Exams => "Exams",
            Tab::Hostel => "Hostel",
            Tab::Absent => "Absent Hours",
            Tab::Courses => "Courses",
            Tab::Updates => "📢 Updates",
            Tab::Curriculum => "📚 Curriculum",
            Tab::Faculty => "👨‍🏫 Faculty",
            Tab::Calendar => "📅 Calendar",
            Tab::Map => "🗺️ Map",
        }
    }

    /// True for screens that show portal data.
    pub fn needs_login(self) -> bool {
        Self::PRIVATE.contains(&self)
    }
}

const PANEL: &str = "background: white; padding: 12px; border-radius: 9px; margin-bottom: 12px; border: 1px solid #e2e8f0;";
const PANEL_TITLE: &str = "font-size: 0.78rem; font-weight: 700; color: #64748b; text-transform: uppercase; letter-spacing: 0.06em;";

/// Row of tab buttons. Opening a tab also closes any open detail page.
#[component]
fn TabRow(tabs: Vec<Tab>) -> Element {
    let app = use_context::<AppState>();
    let mut current = app.tab;
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 7px;",
            for tab in tabs {
                TabButton {
                    key: "{tab:?}",
                    title: tab.label(),
                    active: current() == tab,
                    onclick: move |_| {
                        current.set(tab);
                        app.clear_drilldowns();
                    },
                }
            }
        }
    }
}

/// Public pages, always visible, with a "Refresh" button.
#[component]
pub fn PublicNav() -> Element {
    let app = use_context::<AppState>();
    let svc = use_context::<SyncService>();
    let loading = (app.public_loading)();
    rsx! {
        div { style: PANEL,
            div { style: "display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 8px; margin-bottom: 10px;",
                div { style: PANEL_TITLE, "Public Information" }
                button {
                    style: "background: #eff6ff; color: #1d4ed8; border: 1px solid #bfdbfe; padding: 6px 11px; \
                            border-radius: 6px; font-size: 0.78rem; cursor: pointer;",
                    disabled: loading,
                    onclick: move |_| {
                        if !(app.public_loading)() {
                            spawn(load_public(svc.clone(), app, true));
                        }
                    },
                    if loading { "Refreshing..." } else { "↻ Refresh" }
                }
            }
            TabRow { tabs: Tab::PUBLIC.to_vec() }
        }
    }
}

/// Portal pages, only after login.
#[component]
pub fn PrivateNav() -> Element {
    rsx! {
        div { style: PANEL,
            div { style: "{PANEL_TITLE} margin-bottom: 10px;", "My Student Portal" }
            TabRow { tabs: Tab::PRIVATE.to_vec() }
        }
    }
}
