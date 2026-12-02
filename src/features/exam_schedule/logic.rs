//! Pure functions: parse portal strings, classify, derive rows, sort, group,
//! countdown and change text. `today` is always a parameter.

use super::model::{
    Exam, ExamChange, ExamGroup, ExamHint, ExamKind, ExamRow, ExamStatus, ExamTime, GroupBy,
    LocalDate, SortDir, SortKey, Weekday,
};

/// Parses the portal date ("dd-mm-yyyy", also "dd/mm/yyyy", "yyyy-mm-dd").
/// Never falls back to a locale-dependent parser.
pub fn parse_date(raw: &str) -> Option<LocalDate> {
    todo!()
}

/// Parses "10:00 AM - 01:00 PM" / "FN" / "AN" into an `ExamTime`;
/// session derived from start when no label. Keeps `raw` on failure.
pub fn parse_time(raw: &str) -> ExamTime {
    todo!()
}

/// Weekday of a date (Zeller/Sakamoto; no clock or locale).
pub fn weekday_of(date: LocalDate) -> Weekday {
    todo!()
}

/// Classifies an exam. Uses an explicit sastrakit kind when present (missing
/// today); else lab if `code` is in `lab_codes` (from the timetable), else EndSem.
pub fn classify(code: &str, portal_status: &str, lab_codes: &[String]) -> ExamKind {
    todo!()
}

/// Builds normalised exams from sastrakit rows: trims, parses, drops exact
/// duplicates and rows without a course code.
pub fn normalize(raw: &[sastrakit_legacy::ExamScheduleItem], lab_codes: &[String]) -> Vec<Exam> {
    todo!()
}

/// Signed whole days from `today` to `date` (0 = today).
pub fn days_between(today: LocalDate, date: LocalDate) -> i32 {
    todo!()
}

/// Derives status + countdown for every exam. `Next` = all exams on the
/// earliest date strictly after today.
pub fn build_rows(exams: &[Exam], today: LocalDate) -> Vec<ExamRow> {
    todo!()
}

/// Stable sort; ties break by date, start time, course code. Undated rows last.
pub fn sort_rows(rows: &mut [ExamRow], key: SortKey, dir: SortDir) {
    todo!()
}

/// Splits sorted rows into sticky-header groups (kind order: CIA, End-sem,
/// Lab, Other). `GroupBy::None` yields one untitled group.
pub fn group_rows(rows: Vec<ExamRow>, by: GroupBy) -> Vec<ExamGroup> {
    todo!()
}

/// Countdown text: "Today", "Tomorrow", "in 5 days", "3 days ago", "TBA".
pub fn countdown_label(days_left: Option<i32>) -> String {
    todo!()
}

/// Home tile hint from the current rows.
pub fn exam_hint(rows: &[ExamRow]) -> ExamHint {
    todo!()
}

/// One toast line for a batch of changes ("Maths moved to Mon 08 Dec",
/// "3 exam dates changed"). `None` when nothing user-visible changed.
pub fn change_toast(changes: &[ExamChange], exams: &[Exam]) -> Option<String> {
    todo!()
}

/// INTERIM until sastrakit emits `ExamChange`s: diff two schedules by `ExamKey`.
pub fn diff(old: &[Exam], new: &[Exam]) -> Vec<ExamChange> {
    todo!()
}
