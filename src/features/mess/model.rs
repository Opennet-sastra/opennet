//! Plain data types for the mess menu. No IO, no Dioxus, no clock.
//! Dates and times reuse the timetable primitives and are IST wall-clock.

pub use crate::features::student_details::model::Gender;
pub use crate::features::timetable::model::{ClockTime, LocalDate, LocalDateTime, Weekday};

mod view;
pub use view::{MealPhase, MealSlot, MessCardState, MessCardView};

/// Server id of a mess ("boys_mess", "girls_mess"). Opaque; never parsed.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MessId(pub String);

/// One selectable mess plus the portal strings that map a student to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessInfo {
    pub id: MessId,
    pub name: String,
    /// Lowercase substrings matched against the portal mess / hostel name.
    pub match_keywords: Vec<String>,
}

/// Which of the two rotating menus applies to a week.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WeekParity {
    Odd,
    Even,
}

/// "The Mon–Sun week starting `monday` is `parity`." All parity maths
/// counts whole weeks from an anchor; nothing uses week-of-year numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeekAnchor {
    /// Must be a Monday (validated on parse).
    pub monday: LocalDate,
    pub parity: WeekParity,
}

/// Anchors published by the server. Several are allowed so a reset (e.g. a
/// new semester restarting at "odd") is data, not code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteAnchors {
    /// Sorted by `monday`.
    pub anchors: Vec<WeekAnchor>,
    /// Date the server last changed the anchors; a newer user pin wins.
    pub published_on: LocalDate,
}

/// User correction ("this week is Odd"), dated so a later server fix wins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UserPin {
    pub anchor: WeekAnchor,
    pub set_on: LocalDate,
}

/// Where the effective anchor came from (shown as a hint in the week sheet).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorSource {
    Remote,
    UserPin,
    BuiltIn,
}

/// The four daily meals, in serving order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MealKind {
    Breakfast,
    Lunch,
    Snacks,
    Dinner,
}

/// Serving window `[start, end)` for one meal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MealWindow {
    pub kind: MealKind,
    pub start: ClockTime,
    pub end: ClockTime,
}

/// Windows for regular days and holiday days (Sunday / published holiday).
/// Each list is chronological and non-overlapping.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MealTimings {
    pub regular: Vec<MealWindow>,
    pub holiday: Vec<MealWindow>,
}

/// Diet marker per item; `Unknown` until the data source provides it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diet {
    Veg,
    Egg,
    NonVeg,
    Unknown,
}

/// One dish, kept as a list entry (never a comma-joined string).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem {
    pub name: String,
    pub diet: Diet,
}

/// One meal on one weekday. Present even when `items` is empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Meal {
    pub kind: MealKind,
    pub items: Vec<MenuItem>,
}

/// Menu for one weekday of one parity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayMenu {
    pub weekday: Weekday,
    pub meals: Vec<Meal>,
    /// Optional highlight line for the day ("Biryani").
    pub special: Option<String>,
}

/// Full snapshot for one mess: both weeks, timings and anchors, one revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessMenu {
    pub mess: MessId,
    pub odd: Vec<DayMenu>,
    pub even: Vec<DayMenu>,
    pub timings: MealTimings,
    pub anchors: Option<RemoteAnchors>,
    pub revision: String,
}

/// Persisted user choices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessPrefs {
    /// Mess picked by hand (also how day scholars opt in). Stored per
    /// account, and only honoured while the gender it was picked under is
    /// still the gender in the student's details.
    pub mess_override: Option<MessId>,
    /// Gender in the student's details when `mess_override` was picked.
    pub override_gender: Option<Gender>,
    /// Campus-wide week parity pin (per device).
    pub pin: Option<UserPin>,
}
