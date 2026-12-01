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
        match self {
            Self::Timetable => "Timetable",
            Self::Attendance => "Attendance",
            Self::Home => "Home",
            Self::Map => "Map",
            Self::More => "More",
        }
    }
    /// Icon shown in the tab bar.
    pub const fn icon(self) -> IconName {
        match self {
            Self::Timetable => IconName::Clock,
            Self::Attendance => IconName::Chart,
            Self::Home => IconName::Home,
            Self::Map => IconName::Map,
            Self::More => IconName::Grid,
        }
    }
    /// Root route the tab navigates to.
    pub fn root(self) -> Route {
        match self {
            Self::Timetable => Route::Timetable {},
            Self::Attendance => Route::Attendance {},
            Self::Home => Route::Home {},
            Self::Map => Route::CampusMap {},
            Self::More => Route::More {},
        }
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
        AppTab::ALL
            .into_iter()
            .filter(|t| *t != AppTab::Attendance || self.has_attendance)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attendance_hidden_without_data() {
        let none = TabVisibility {
            has_attendance: false,
        }
        .visible_tabs();
        assert!(!none.contains(&AppTab::Attendance));
        assert!(none.contains(&AppTab::Home) && none.contains(&AppTab::More));
        assert_eq!(
            TabVisibility {
                has_attendance: true
            }
            .visible_tabs(),
            AppTab::ALL
        );
    }
}
