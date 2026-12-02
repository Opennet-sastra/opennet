//! Reactive CGPA state. Derived from the app-wide `PortalData` signal, so a sastrakit
//! sync that updates grades re-renders the screen and the Home tile automatically.

use dioxus::prelude::*;
use sastrakit_legacy::PortalData;

use super::model::{CalcRow, CgpaSnapshot, GradeCombination, RequiredSgpa};

/// Which in-screen tab is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CgpaTab {
    #[default]
    Overview, // hero, SGPA trend, semester timeline, distribution
    Calculator, // running-semester SGPA calculator + planner
}

/// Planner direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PlannerMode {
    #[default]
    Project, // expected SGPA -> projected CGPA
    Required, // target CGPA -> required SGPA (+ grade combinations)
}

/// Handles the CGPA UI reads; `Copy` so sections can take it by value.
#[derive(Clone, Copy, PartialEq)]
pub struct CgpaState {
    pub snapshot: Memo<CgpaSnapshot>,
    pub tab: Signal<CgpaTab>,
    pub expanded_semester: Signal<Option<u32>>,
    pub rows: Signal<Vec<CalcRow>>,
    pub planner_mode: Signal<PlannerMode>,
    pub planner_target: Signal<Option<f32>>,
    pub planner_credits: Signal<Option<u32>>,
    pub required: Memo<Option<RequiredSgpa>>,
    pub combinations: Memo<Vec<GradeCombination>>,
}

/// Create state from the shared portal signal; loads the draft once, saves it on change.
pub fn use_cgpa_state(_portal: ReadSignal<PortalData>) -> CgpaState {
    todo!()
}

/// Pull-to-refresh: ask sastrakit to sync grades now (it owns retries/priority).
pub async fn refresh() {
    todo!()
}
