//! SGPA / CGPA and credit totals. See the formulas in docs/features/cgpa.md.

use sastrakit::SemesterResultView;

use crate::features::cgpa::model::{CgpaSnapshot, CourseAttempt, SemesterResult};

/// Credit-weighted grade points over GPA-bearing attempts:
/// sum(credits * points) / sum(credits). Skips 0-credit and `Grade::Other`.
/// F/Ab count with 0 points. `None` when no credits remain.
pub fn weighted_gpa(_attempts: &[CourseAttempt]) -> Option<f32> {
    todo!()
}

/// SGPA of one semester over its latest attempts (`weighted_gpa`).
pub fn sgpa(_semester_attempts: &[CourseAttempt]) -> Option<f32> {
    todo!()
}

/// Fallback CGPA: `weighted_gpa` over the latest attempt of every course, all semesters.
pub fn cgpa(_semesters: &[SemesterResult]) -> Option<f32> {
    todo!()
}

/// Credits of passed courses (latest attempt passed, credits > 0).
pub fn credits_earned(_latest: &[CourseAttempt]) -> u32 {
    todo!()
}

/// Parse portal "8.4521" / " 8.45 " into f32; rejects NaN and values outside 0..=10.
pub fn parse_gpa(_raw: &str) -> Option<f32> {
    todo!()
}

/// Group latest attempts by semester, attach portal SGPA, compute fallbacks.
pub fn semesters(_attempts: &[CourseAttempt], _gpa: &[SemesterResultView]) -> Vec<SemesterResult> {
    todo!()
}

/// Build the full snapshot: portal CGPA if parsable else computed; arrears; distribution.
pub fn snapshot(_attempts: Vec<CourseAttempt>, _gpa: &[SemesterResultView]) -> CgpaSnapshot {
    todo!()
}

/// Display string, 2 decimals ("8.45"); the screen hero may show 4.
pub fn format_gpa(_value: f32, _decimals: usize) -> String {
    todo!()
}
