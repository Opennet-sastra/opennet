//! App features, one folder each. A feature is split by concern:
//! `model` (data types) → `logic` (pure functions) → `service` (sastrakit /
//! Supabase / storage) → `state` (signals) → `ui` (one file per component).
//! Design docs: docs/features/<name>.md.

// Working features (wired into the app today).
pub mod about;
pub mod account;
pub mod app_update;
pub mod auth;
pub mod campus_map;
pub mod courses;
pub mod faculty;
pub mod share;
pub mod student_details;
pub mod updates;

// Designed features: skeletons (`todo!()` bodies). Lints for unfinished code are
// relaxed until each feature is implemented; remove the allow then.
#[allow(unused, clippy::all, clippy::pedantic)]
pub mod academic_calendar;
#[allow(unused, clippy::all, clippy::pedantic)]
pub mod attendance;
#[allow(unused, clippy::all, clippy::pedantic)]
pub mod cgpa;
#[allow(unused, clippy::all, clippy::pedantic)]
pub mod exam_schedule;
#[allow(unused, clippy::all, clippy::pedantic)]
pub mod fees;
pub mod friends;
#[allow(unused, clippy::all, clippy::pedantic)]
pub mod home;
#[allow(unused, clippy::all, clippy::pedantic)]
pub mod internal_marks;
#[allow(unused, clippy::all, clippy::pedantic)]
pub mod mess;
#[allow(unused, clippy::all, clippy::pedantic)]
pub mod settings;
#[allow(unused, clippy::all, clippy::pedantic)]
pub mod syllabus;
#[allow(unused, clippy::all, clippy::pedantic)]
pub mod timetable;
