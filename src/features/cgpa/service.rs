//! Reads what sastrakit already holds; never fetches, retries or persists portal data
//! itself (per user spec, sastrakit's sync engine owns that). The only thing stored by
//! the app is the user's calculator draft (a local edit).

use sastrakit_legacy::PortalData;

use super::model::{CalcRow, CgpaSnapshot};

/// Build the CGPA snapshot from cached portal data (`grades` + `gpa`). Cheap; call from a memo.
pub fn snapshot(_portal: &PortalData) -> CgpaSnapshot {
    todo!()
}

/// Home stat tile value: portal CGPA string as published, else the computed CGPA to 2 dp;
/// `None` before the first grades sync. Home's `stat_tiles` calls this.
pub fn home_tile_cgpa(_portal: &PortalData) -> Option<String> {
    todo!()
}

/// Current-semester courses as calculator rows, credits from `course_history`
/// (matched by normalised code, never by name). Rows without credits are editable.
pub fn registered_rows(_portal: &PortalData, _current_semester: u32) -> Vec<CalcRow> {
    todo!()
}

/// Current semester number from `profile.semester`; None if unparsable.
pub fn current_semester(_portal: &PortalData) -> Option<u32> {
    todo!()
}

/// Load the calculator draft (rows + planner inputs) from local app storage.
pub fn load_draft() -> Option<Draft> {
    todo!()
}

/// Persist the calculator draft (debounced by the caller).
pub fn save_draft(_draft: &Draft) {
    todo!()
}

/// Locally stored calculator/planner inputs.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Draft {
    pub rows: Vec<CalcRow>,
    pub planner_target: Option<f32>, // target CGPA or expected SGPA, per mode
    pub planner_credits: Option<u32>, // next semester credits
}
