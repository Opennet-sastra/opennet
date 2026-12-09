//! Selected calendar track (one small prefs file). The choice is global:
//! every consumer (timetable, attendance, home) reads the same track.

use std::path::{Path, PathBuf};

use super::cache::write_atomic;
use super::CalendarError;
use crate::features::academic_calendar::model::{CalendarTrack, Campus, TrackId};
use crate::ui::theme::prefs::data_dir;

const FILE: &str = "selected-track";

fn prefs_dir() -> Option<PathBuf> {
    data_dir().map(|d| d.join("academic_calendar"))
}

fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn load_in(dir: &Path) -> Option<TrackId> {
    let text = std::fs::read_to_string(dir.join(FILE)).ok()?;
    let id = text.trim();
    is_valid_id(id).then(|| TrackId(id.to_string()))
}

fn save_in(dir: &Path, track: &TrackId) -> Result<(), CalendarError> {
    if !is_valid_id(&track.0) {
        return Err(CalendarError::Storage(format!(
            "bad track id {:?}",
            track.0
        )));
    }
    // `write_atomic` swaps a temp file in, so a crash never leaves half a pref.
    write_atomic(dir, &dir.join(FILE), track.0.as_bytes())
}

/// Saved track, if the user picked one.
pub fn load_selected() -> Option<TrackId> {
    load_in(&prefs_dir()?)
}

/// Persists the picked track.
pub fn save_selected(track: &TrackId) -> Result<(), CalendarError> {
    let dir = prefs_dir().ok_or_else(|| CalendarError::Storage("no app data folder".into()))?;
    save_in(&dir, track)
}

fn campus_of(hint: &str) -> Option<Campus> {
    let hint = hint.trim().to_lowercase();
    if hint.contains("kumbakonam") {
        Some(Campus::Kumbakonam)
    } else if hint.contains("thanjavur") || hint.contains("tanjore") {
        Some(Campus::Thanjavur)
    } else {
        None
    }
}

/// Default when nothing is saved: the first-year track for freshers, else
/// the first track of the student's campus; `None` -> ask the user.
/// `campus_hint` / `is_fresher` come from the sastrakit profile.
pub fn suggest(
    tracks: &[CalendarTrack],
    campus_hint: Option<&str>,
    is_fresher: bool,
) -> Option<TrackId> {
    let campus = campus_of(campus_hint?)?;
    let mut mine: Vec<&CalendarTrack> = tracks.iter().filter(|t| t.campus == campus).collect();
    mine.sort_by_key(|t| t.sort_order);
    let pick = if is_fresher {
        mine.iter().find(|t| t.first_year)
    } else {
        mine.first()
    };
    pick.map(|t| t.id.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::academic_calendar::service::cache::tests::temp_dir;

    fn track(id: &str, campus: Campus, first_year: bool, sort_order: i16) -> CalendarTrack {
        CalendarTrack {
            id: TrackId(id.into()),
            campus,
            label: id.into(),
            audience: "x".into(),
            first_year,
            sort_order,
        }
    }

    fn tracks() -> Vec<CalendarTrack> {
        vec![
            track("btech-1", Campus::Thanjavur, true, 20),
            track("btech", Campus::Thanjavur, false, 10),
            track("kmb", Campus::Kumbakonam, false, 5),
        ]
    }

    #[test]
    fn freshers_get_the_first_year_track_of_their_campus() {
        assert_eq!(
            suggest(&tracks(), Some("Thanjavur"), true),
            Some(TrackId("btech-1".into()))
        );
    }

    #[test]
    fn others_get_the_first_track_of_their_campus() {
        assert_eq!(
            suggest(&tracks(), Some("thanjavur"), false),
            Some(TrackId("btech".into()))
        );
        assert_eq!(
            suggest(&tracks(), Some("Kumbakonam"), false),
            Some(TrackId("kmb".into()))
        );
    }

    #[test]
    fn unknown_campus_or_missing_first_year_asks_the_user() {
        assert_eq!(suggest(&tracks(), None, false), None);
        assert_eq!(suggest(&tracks(), Some("Chennai"), false), None);
        assert_eq!(suggest(&tracks(), Some("Kumbakonam"), true), None);
        assert_eq!(suggest(&[], Some("Thanjavur"), false), None);
    }

    #[test]
    fn the_saved_track_round_trips() {
        let dir = temp_dir("prefs");
        assert_eq!(load_in(&dir), None);
        save_in(&dir, &TrackId("btech-1".into())).unwrap();
        assert_eq!(load_in(&dir), Some(TrackId("btech-1".into())));
        assert!(save_in(&dir, &TrackId("../x".into())).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
