//! Student details: hosteller or day scholar, gender and date of birth.
//! Asked once in a sheet right after sign-in (skippable) and editable any
//! time from Settings → Your details. Other features read them through
//! `use_details()`.
//!
//! - `model`: the answers and their stable storage keys.
//! - `logic`: form validation and when to prompt (pure, unit-tested).
//! - `service`: sastrakit storage (per-student settings; DOB in the vault).
//! - `state`: the `DetailsState` context.
//! - `ui`: `DetailsPrompt` (the sheet) and `DetailsSection` (Settings row).
//!
//! Design: [docs/features/student-details.md](../../../docs/features/student-details.md).

pub mod logic;
pub mod model;
pub mod profile;
pub mod service;
pub mod state;
pub mod ui;

pub use profile::ProfileScreen;
pub use state::{use_details, use_details_provider};
