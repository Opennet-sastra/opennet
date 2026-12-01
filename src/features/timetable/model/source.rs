//! Source data: what the portal gives us, per owner.

use super::time::{PeriodNo, Weekday};

/// Whose timetable this is. Leaves room for friends' timetables
/// (`docs/friends-timetable.md`) to reuse every type and function here.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Owner {
    Me,
    Friend { reg_no: String },
}

/// A registered course for the semester.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Course {
    pub code: String,
    pub name: String,
    pub faculty: Option<String>,
    pub room: Option<String>,
}

/// One raw cell from the portal timetable, before any resolution.
/// `subject_raw` may be a code, a code with a batch suffix, a course name,
/// or a placeholder ("-", "NIL", "Free").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawEntry {
    pub day: Weekday,
    pub period: PeriodNo,
    pub subject_raw: String,
    pub room: Option<String>,
    pub faculty: Option<String>,
}

/// A full timetable snapshot for one owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timetable {
    pub owner: Owner,
    pub semester: Option<String>,
    pub entries: Vec<RawEntry>,
    pub courses: Vec<Course>,
    /// Unix seconds when scraped.
    pub fetched_at: i64,
}
