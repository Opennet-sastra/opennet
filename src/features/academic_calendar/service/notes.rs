//! Personal per-date notes in one file (`academic_calendar/notes.json`,
//! keys "YYYY-MM-DD" local dates). Loaded once, not per day.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::cache::write_atomic;
use super::CalendarError;
use crate::features::academic_calendar::logic::parse::{format_date, parse_date};
use crate::features::academic_calendar::model::DateNotes;
use crate::ui::theme::prefs::data_dir;

fn notes_dir() -> Option<PathBuf> {
    data_dir().map(|d| d.join("academic_calendar"))
}

fn load_in(dir: &Path) -> DateNotes {
    let Ok(bytes) = std::fs::read(dir.join("notes.json")) else {
        return DateNotes::new();
    };
    let raw: BTreeMap<String, String> = serde_json::from_slice(&bytes).unwrap_or_default();
    // A bad key or a blank note is dropped rather than failing the whole file.
    raw.into_iter()
        .filter_map(|(k, v)| Some((parse_date(&k).ok()?, v)))
        .filter(|(_, v)| !v.trim().is_empty())
        .collect()
}

fn save_in(dir: &Path, notes: &DateNotes) -> Result<(), CalendarError> {
    let raw: BTreeMap<String, &String> = notes.iter().map(|(d, v)| (format_date(*d), v)).collect();
    let json = serde_json::to_vec(&raw).map_err(|e| CalendarError::Storage(e.to_string()))?;
    write_atomic(dir, &dir.join("notes.json"), &json)
}

/// All notes; empty on first run or unreadable file.
pub fn load_notes() -> DateNotes {
    notes_dir().map(|d| load_in(&d)).unwrap_or_default()
}

/// Writes all notes atomically (blank notes must already be removed).
pub fn save_notes(notes: &DateNotes) -> Result<(), CalendarError> {
    let dir = notes_dir().ok_or_else(|| CalendarError::Storage("no app data folder".into()))?;
    save_in(&dir, notes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::academic_calendar::model::LocalDate;
    use crate::features::academic_calendar::service::cache::tests::temp_dir;

    fn d(year: i32, month: u8, day: u8) -> LocalDate {
        LocalDate { year, month, day }
    }

    #[test]
    fn notes_round_trip_under_local_date_keys() {
        let dir = temp_dir("notes");
        assert!(load_in(&dir).is_empty());
        let mut notes = DateNotes::new();
        notes.insert(d(2027, 1, 14), "Pongal - go home".into());
        notes.insert(d(2026, 12, 5), "Fee".into());
        save_in(&dir, &notes).unwrap();
        let text = std::fs::read_to_string(dir.join("notes.json")).unwrap();
        assert!(text.contains("\"2027-01-14\""));
        assert_eq!(load_in(&dir), notes);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bad_keys_and_blank_notes_are_skipped() {
        let dir = temp_dir("notes-bad");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("notes.json"),
            br#"{"2027-01-14":"ok","nonsense":"x","2027-01-15":"  "}"#,
        )
        .unwrap();
        let notes = load_in(&dir);
        assert_eq!(notes.len(), 1);
        assert_eq!(notes.get(&d(2027, 1, 14)).map(String::as_str), Some("ok"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
