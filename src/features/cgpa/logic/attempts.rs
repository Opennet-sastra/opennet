//! Normalise portal grade rows into attempts and resolve re-attempts.

use sastrakit_legacy::GradeRecord;

use crate::features::cgpa::model::{CourseAttempt, ExamMonth};

/// Parse "NOV 2023" / "Nov-2023" / "11/2023" into an exam month; None if unrecognised.
pub fn parse_exam_month(_raw: &str) -> Option<ExamMonth> {
    todo!()
}

/// Uppercase, strip whitespace/punctuation so "cse 301" and "CSE301" match.
pub fn normalize_code(_raw: &str) -> String {
    todo!()
}

/// Convert one portal row; cia is kept only if numeric.
pub fn from_record(_r: &GradeRecord) -> CourseAttempt {
    todo!()
}

/// Drop exact duplicate rows (same code, exam month, grade) the portal sometimes repeats.
pub fn dedupe(_attempts: Vec<CourseAttempt>) -> Vec<CourseAttempt> {
    todo!()
}

/// The attempt that counts per course code: latest exam month; ties -> best grade.
/// A cleared arrear therefore replaces its F/Ab attempt.
pub fn latest_per_course(_attempts: &[CourseAttempt]) -> Vec<CourseAttempt> {
    todo!()
}
