//! App-wide state shared through context.

use dioxus::prelude::*;
use sastrakit_legacy::{CurriculumProgram, FacultyMember, PortalData, PublicData};

use super::Tab;

/// Signals every screen may read. `Copy`, so it can be passed into async tasks;
/// provided once by `App`.
#[derive(Clone, Copy, PartialEq)]
pub struct AppState {
    /// The screen being shown.
    pub tab: Signal<Tab>,
    /// One-line status under the header (login progress, errors).
    pub status: Signal<String>,
    pub logged_in: Signal<bool>,
    /// Private data synced from the student portal after login.
    pub portal: Signal<PortalData>,
    /// Data from the public website (no login needed).
    pub public: Signal<PublicData>,
    pub public_loading: Signal<bool>,
    /// Status line at the bottom for the public data load.
    pub public_status: Signal<String>,
    /// Drill-down selections; cleared when the data they point into changes.
    pub selected_program: Signal<Option<CurriculumProgram>>,
    pub selected_faculty: Signal<Option<FacultyMember>>,
}

impl AppState {
    /// Close any open programme/faculty detail page.
    pub fn clear_drilldowns(mut self) {
        self.selected_program.set(None);
        self.selected_faculty.set(None);
    }
}

/// Create the app state and share it with every component below.
pub fn use_app_provider() -> AppState {
    let state = AppState {
        tab: use_signal(|| Tab::Updates),
        status: use_signal(|| "Initializing application...".to_string()),
        logged_in: use_signal(|| false),
        portal: use_signal(PortalData::default),
        public: use_signal(PublicData::default),
        public_loading: use_signal(|| false),
        public_status: use_signal(|| "Loading public data...".to_string()),
        selected_program: use_signal(|| None),
        selected_faculty: use_signal(|| None),
    };
    use_context_provider(|| state)
}
