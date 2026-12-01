//! Selected calendar track (one small prefs file). The choice is global:
//! every consumer (timetable, attendance, home) reads the same track.

use super::CalendarError;
use crate::features::academic_calendar::model::{CalendarTrack, TrackId};

/// Saved track, if the user picked one.
pub fn load_selected() -> Option<TrackId> {
    todo!()
}

/// Persists the picked track.
pub fn save_selected(track: &TrackId) -> Result<(), CalendarError> {
    todo!()
}

/// Default when nothing is saved: the first-year track for freshers, else
/// the first track of the student's campus; `None` -> ask the user.
/// `campus_hint` / `is_fresher` come from the sastrakit profile.
pub fn suggest(
    tracks: &[CalendarTrack],
    campus_hint: Option<&str>,
    is_fresher: bool,
) -> Option<TrackId> {
    todo!()
}
