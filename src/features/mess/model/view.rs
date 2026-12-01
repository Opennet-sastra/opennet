//! Derived view types: built by `logic`, rendered by `ui`.

use super::{AnchorSource, LocalDate, MealWindow, MenuItem, WeekParity};

/// One concrete meal occurrence: date + window + which week's menu applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MealSlot {
    pub date: LocalDate,
    pub window: MealWindow,
    pub parity: WeekParity,
    /// True when the holiday timing set was used for `date`.
    pub holiday_timing: bool,
}

/// Where `now` sits relative to a slot (whole minutes, rounded up).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MealPhase {
    Serving { minutes_left: u16 },
    Upcoming { minutes_until: u16 },
}

/// Everything the home card shows once a menu is loaded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessCardView {
    pub mess_name: String,
    pub slot: MealSlot,
    pub phase: MealPhase,
    /// `slot.date` is tomorrow (after dinner).
    pub is_tomorrow: bool,
    /// Empty = "not listed" (meal exists but no items published).
    pub items: Vec<MenuItem>,
    pub special: Option<String>,
    pub anchor_source: AnchorSource,
}

/// Home card state machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MessCardState {
    /// No cache yet and the first fetch is running.
    Loading,
    /// Day scholar / unmapped hostel and no override: show "Choose your mess".
    NoMessChosen,
    /// No cache and the fetch failed.
    Error(String),
    Ready(MessCardView),
}
