//! Calendar UI: components only; data comes from `state` and `logic`.

pub mod agenda_list;
pub mod day_cell;
pub mod day_detail;
pub mod filter_tabs;
pub mod header;
pub mod legend_sheet;
pub mod month_grid;
pub mod month_nav;
pub mod note_sheet;
pub mod screen;
pub mod search_sheet;
pub mod states;
pub mod tone;
pub mod track_sheet;
pub mod upcoming_card;

// Website calendar list, used until the Supabase-backed `screen` is implemented.
pub mod website_list;
pub use website_list::CalendarView;
