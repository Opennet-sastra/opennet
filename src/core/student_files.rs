//! Files the app keeps for one student in its data folder: the virtual ID
//! card, typed exam dates, the fee-notice ledger and the finished semester.
//!
//! They are named by register number. sastrakit's `student_id()` can't tell
//! accounts apart: every account has its own database, so it is 1 in all of
//! them. Files named by it (up to v1.6.3) were shared by every account;
//! [`migrate`] sorts those out.

use std::io;
use std::path::{Path, PathBuf};

use sastrakit::Sastrakit;

use crate::ui::theme::prefs::data_dir;

/// One kind of per-student file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StudentFile {
    IdCard,
    ExamDates,
    FeeLedger,
    FinishedSemester,
}

const ALL: [StudentFile; 4] = [
    StudentFile::IdCard,
    StudentFile::ExamDates,
    StudentFile::FeeLedger,
    StudentFile::FinishedSemester,
];

/// What `student_id()` was in the old names.
const OLD_ID: &str = "1";

impl StudentFile {
    fn at(self, dir: &Path, who: &str) -> PathBuf {
        match self {
            Self::IdCard => dir.join("id_card").join(format!("virtual-id-{who}.pdf")),
            Self::ExamDates => dir.join(format!("exam-dates-{who}.json")),
            Self::FeeLedger => dir.join(format!("fee-ledger-{who}")),
            Self::FinishedSemester => dir.join(format!("semester-finished-{who}")),
        }
    }

    /// Where the signed-in student's file is; `None` when signed out.
    pub fn path(self, kit: &Sastrakit) -> Option<PathBuf> {
        let who = file_key(&kit.profile().ok().flatten()?.reg_number)?;
        Some(self.at(&data_dir()?, &who))
    }
}

/// The register number as a file name part.
fn file_key(reg_no: &str) -> Option<String> {
    let key: String = reg_no
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    (!key.is_empty()).then_some(key)
}

/// Deletes a signed-out student's files. Errors are only logged.
pub fn forget(reg_no: &str) {
    if let (Some(dir), Some(who)) = (data_dir(), file_key(reg_no)) {
        for file in ALL {
            remove(&file.at(&dir, &who));
        }
    }
}

/// Moves files with the old shared names to `reg_nos`, the signed-in
/// accounts. Waits (does nothing) until an account is listed.
pub fn migrate(reg_nos: &[String]) {
    if let Some(dir) = data_dir() {
        migrate_in(&dir, reg_nos);
    }
}

fn migrate_in(dir: &Path, reg_nos: &[String]) {
    let keys: Vec<String> = reg_nos.iter().filter_map(|r| file_key(r)).collect();
    if keys.is_empty() {
        return;
    }
    for file in ALL {
        let old = file.at(dir, OLD_ID);
        if !old.exists() {
            continue;
        }
        let heirs: &[String] = match file {
            // Could be anyone's card: downloaded again when Profile opens.
            StudentFile::IdCard => &[],
            // Worked out again when it isn't clear whose it is.
            StudentFile::FeeLedger | StudentFile::FinishedSemester if keys.len() > 1 => &[],
            // One account: its own. Exam dates are typed by hand, so with
            // several accounts nothing is dropped: each keeps a copy.
            _ => &keys,
        };
        let copied = heirs.iter().all(|who| {
            let new = file.at(dir, who);
            new.exists()
                || std::fs::copy(&old, &new)
                    .inspect_err(|e| log::warn!("student files: could not move {file:?}: {e}"))
                    .is_ok()
        });
        if copied {
            remove(&old);
        }
    }
}

fn remove(path: &Path) {
    if let Err(e) = std::fs::remove_file(path) {
        if e.kind() != io::ErrorKind::NotFound {
            log::warn!("student files: could not delete {}: {e}", path.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn old_files(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "opennet-student-files-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("id_card")).unwrap();
        for file in ALL {
            std::fs::write(file.at(&dir, OLD_ID), "old").unwrap();
        }
        dir
    }

    fn kept(dir: &Path, who: &str) -> Vec<StudentFile> {
        ALL.into_iter()
            .filter(|f| f.at(dir, who).exists())
            .collect()
    }

    #[test]
    fn each_student_has_their_own_files() {
        let dir = Path::new("data");
        for file in ALL {
            assert_ne!(file.at(dir, "127003001"), file.at(dir, "127003002"));
        }
        assert_eq!(file_key(" 12A/01 ").as_deref(), Some("12a01"));
        assert_eq!(file_key("../"), None);
    }

    #[test]
    fn one_account_keeps_all_but_the_card() {
        let dir = old_files("one");
        migrate_in(&dir, &["127003001".into()]);
        assert_eq!(kept(&dir, OLD_ID), []);
        assert_eq!(
            kept(&dir, "127003001"),
            [
                StudentFile::ExamDates,
                StudentFile::FeeLedger,
                StudentFile::FinishedSemester
            ]
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn several_accounts_only_share_the_typed_dates_so_far() {
        let dir = old_files("two");
        // Dates already saved under the new name win.
        std::fs::write(StudentFile::ExamDates.at(&dir, "127003002"), "new").unwrap();
        migrate_in(&dir, &["127003001".into(), "127003002".into()]);
        assert_eq!(kept(&dir, OLD_ID), []);
        for who in ["127003001", "127003002"] {
            assert_eq!(kept(&dir, who), [StudentFile::ExamDates]);
        }
        let dates = std::fs::read_to_string(StudentFile::ExamDates.at(&dir, "127003002"));
        assert_eq!(dates.unwrap(), "new");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn waits_for_an_account() {
        let dir = old_files("none");
        migrate_in(&dir, &[String::new()]);
        assert_eq!(kept(&dir, OLD_ID), ALL);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
