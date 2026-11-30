//! Pure mess logic. No IO, no Dioxus, no clock: `now` (IST) and holiday
//! lookups are always passed in, so every rule is unit-testable.
//! Test cases are listed in docs/features/mess.md ("Test cases").

mod card;
mod meals;
mod pick;
mod week;

pub use card::{card_state, next_refresh_at};
pub use meals::{
    current_or_next, day_menu, default_timings, format_minutes, format_window, meal_for,
    uses_holiday_timing, windows_for,
};
pub use pick::{chosen_mess, default_directory, resolve_mess};
pub use week::{
    builtin_anchor, day_number, effective_anchor, governing_anchor, mess_week_monday,
    parity_on, pin_for, week_dates, week_parity, weeks_between,
};
