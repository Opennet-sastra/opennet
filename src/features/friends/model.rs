//! A friend as stored on this phone. The timetable is kept in a small,
//! app-owned shape (not sastrakit's) so the file format stays stable.

use serde::{Deserialize, Serialize};

/// One friend's timetable side. `dob` is kept only so a refresh is one tap;
/// it is sent nowhere except the parent portal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Friend {
    pub reg_no: String,
    pub nickname: String,
    /// `YYYY-MM-DD`.
    pub dob: String,
    pub timetable: FriendTimetable,
    /// Their opennet account (Supabase user id) when added by QR: the same
    /// person on the map. `None` for reg no + DOB friends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
}

/// The scraped timetable.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendTimetable {
    pub slots: Vec<FriendSlot>,
    pub courses: Vec<FriendCourse>,
    /// Unix seconds when fetched.
    pub fetched_at: i64,
}

/// One occupied grid cell.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendSlot {
    /// 1 = Monday .. 7 = Sunday (portal numbering).
    pub day: u8,
    pub period: u8,
    pub code: String,
}

/// One row of the portal's course table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendCourse {
    pub code: String,
    pub title: Option<String>,
    pub faculty: Option<String>,
    pub venue: Option<String>,
}

/// What a friend is doing at a given moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FriendNow {
    /// In a class until `until` (minutes since midnight).
    InClass {
        course: String,
        room: Option<String>,
        until: u16,
    },
    /// Free; `until` = start of their next class today, `None` = rest of the day.
    Free { until: Option<u16> },
    /// No classes today (Sunday, holiday, exams).
    NoClasses,
    /// Day order unknown (e.g. a Saturday the calendar doesn't cover).
    Unknown,
}

impl FriendNow {
    pub fn is_free(&self) -> bool {
        matches!(self, Self::Free { .. } | Self::NoClasses)
    }
}
