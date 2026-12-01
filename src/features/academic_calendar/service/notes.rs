//! Personal per-date notes in one file (`academic_calendar/notes.json`,
//! keys "YYYY-MM-DD" local dates). Loaded once, not per day.

use super::CalendarError;
use crate::features::academic_calendar::model::DateNotes;

/// All notes; empty on first run or unreadable file.
pub fn load_notes() -> DateNotes {
    todo!()
}

/// Writes all notes atomically (blank notes must already be removed).
pub fn save_notes(notes: &DateNotes) -> Result<(), CalendarError> {
    todo!()
}
