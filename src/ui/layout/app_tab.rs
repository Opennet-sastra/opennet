//! Bottom-navigation destinations and their visibility rules (pure logic).

use super::route::Route;
use crate::ui::primitives::IconName;

/// Bottom tab. Order of `AppTab::ALL` is the display order; Home is centred.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AppTab {
    Timetable,
    Attendance,
    Home,
    Map,
    More,
}

impl AppTab {
    /// Display order.
    pub const ALL: [AppTab; 5] = [
        Self::Timetable,
        Self::Attendance,
        Self::Home,
        Self::Map,
        Self::More,
    ];

    /// Short caption under the icon.
    pub const fn label(self) -> &'static str {
        todo!()
    }
    /// Icon shown in the tab bar.
    pub const fn icon(self) -> IconName {
        todo!()
    }
    /// Root route the tab navigates to.
    pub fn root(self) -> Route {
        todo!()
    }
}

/// Facts about the signed-in student that change which tabs exist
/// (derived from sastrakit `PortalData`, e.g. first-years without attendance yet).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TabVisibility {
    /// Attendance data exists for this student.
    pub has_attendance: bool,
}

impl TabVisibility {
    /// Visible tabs in display order. Always includes Home and More, so a
    /// hidden tab's screen stays reachable from More.
    pub fn visible_tabs(self) -> Vec<AppTab> {
        todo!()
    }
}
