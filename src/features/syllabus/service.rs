//! Syllabus reads over sastrakit. Never touches the network except
//! [`fetch_missing`], which the viewer calls when a PDF is not stored yet.
//!
//! The PDF bytes live in sastrakit's database. Viewers need a file, so
//! [`file_for`] writes the bytes to `<data dir>/syllabus/<code>.pdf`, and
//! rewrites it only when the stored content changed.

use std::collections::HashMap;
use std::path::PathBuf;

use sastrakit::storage::{SyllabusMeta, SyllabusPdfView};
use sastrakit::Sastrakit;

/// Stored syllabi by exact course code (no bytes, no network).
pub fn index(kit: &Sastrakit) -> HashMap<String, SyllabusMeta> {
    kit.syllabus_index()
        .unwrap_or_default()
        .into_iter()
        .map(|m| (m.course_code.clone(), m))
        .collect()
}

/// The stored PDF of a course, or `None` when it is not downloaded yet.
pub fn pdf(kit: &Sastrakit, course_code: &str) -> Result<Option<SyllabusPdfView>, String> {
    kit.syllabus_pdf(course_code).map_err(|e| e.to_string())
}

/// Downloads the current semester's syllabi that are not stored yet.
/// Returns the failure message for `course_code`, if its download failed.
pub async fn fetch_missing(kit: &Sastrakit, course_code: &str) -> Result<(), String> {
    if crate::core::demo::active() {
        return Err("The demo has no syllabus PDFs.".into());
    }
    let report = kit.sync_syllabi(false).await.map_err(|e| e.to_string())?;
    match report.failed.into_iter().find(|(c, _)| c == course_code) {
        Some((_, reason)) => Err(reason),
        None => Ok(()),
    }
}

/// Writes the PDF where a viewer can open it and returns the path. The file
/// is named after the course code and its content hash, so an unchanged
/// syllabus is never rewritten and a changed one never shows a stale copy.
pub fn file_for(view: &SyllabusPdfView) -> Result<PathBuf, String> {
    let dir = crate::ui::theme::prefs::data_dir()
        .ok_or("No app data folder on this device.")?
        .join("syllabus");
    let name = file_name(&view.meta);
    let path = dir.join(&name);
    if path.is_file() {
        return Ok(path);
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // Older copies of this course's syllabus are now stale.
    let prefix = format!("{}-", safe_code(&view.meta.course_code));
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for e in entries.flatten() {
            let n = e.file_name();
            if n.to_string_lossy().starts_with(&prefix) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    let tmp = dir.join(format!("{name}.part"));
    std::fs::write(&tmp, &view.content).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(path)
}

/// `CSE307R01-1a2b3c4d.pdf`.
fn file_name(meta: &SyllabusMeta) -> String {
    let hash: String = meta.sha256.chars().take(8).collect();
    format!("{}-{hash}.pdf", safe_code(&meta.course_code))
}

/// Course code reduced to characters that are safe in a file name.
fn safe_code(code: &str) -> String {
    code.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

/// "245 KB" / "1.2 MB".
pub fn size_label(bytes: u64) -> String {
    #[allow(clippy::cast_precision_loss)]
    let kb = bytes as f64 / 1024.0;
    if kb < 1024.0 {
        format!("{} KB", kb.round().max(1.0))
    } else {
        format!("{:.1} MB", kb / 1024.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(code: &str, sha: &str) -> SyllabusMeta {
        SyllabusMeta {
            course_code: code.into(),
            attachment_id: "1".into(),
            file_name: None,
            sha256: sha.into(),
            size: 10,
            revision: 1,
            fetched_at: 0,
        }
    }

    #[test]
    fn file_name_uses_code_and_short_hash() {
        assert_eq!(
            file_name(&meta("CSE307R01", "abcdef0123456789")),
            "CSE307R01-abcdef01.pdf"
        );
    }

    #[test]
    fn file_name_never_escapes_the_folder() {
        assert_eq!(file_name(&meta("../x/y", "ff")), "___x_y-ff.pdf");
    }

    #[test]
    fn size_label_rounds() {
        assert_eq!(size_label(300), "1 KB");
        assert_eq!(size_label(250 * 1024), "250 KB");
        assert_eq!(size_label(3 * 1024 * 1024 / 2), "1.5 MB");
    }
}
