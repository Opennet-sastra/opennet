//! User overrides on the hour grid: OD (On-Duty) marks, manual absents for
//! hours the portal hasn't posted yet, and private absence reasons. Stored
//! on device only.

pub mod logic; // eligibility rules, toggling, reconciliation after refresh
pub mod model; // OverrideStore and its records
pub mod service; // load/save OverrideStore
