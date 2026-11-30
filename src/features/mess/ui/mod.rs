//! Mess UI: components only; data comes from `state` and `logic`.
//! No screen and no tab: `MessCard` lives on the home dashboard and opens
//! `MessWeekSheet`. Built on `crate::ui` primitives only.

pub mod card;
pub mod meal_items;
pub mod mess_picker;
pub mod week_sheet;

pub use card::MessCard;
pub use week_sheet::MessWeekSheet;
