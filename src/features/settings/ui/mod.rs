//! Settings UI: one screen iterating `model::sections()`, a generic row, and a
//! file per section for anything beyond the generic row patterns.

mod about;
mod account;
mod appearance;
mod data_storage;
mod notifications;
mod privacy;
mod row;
mod screen;

pub use screen::SettingsScreen;
