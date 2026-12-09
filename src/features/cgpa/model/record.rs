//! Results as published by the portal, normalised for the GPA math.

use super::grade::Grade;

/// Exam session ("NOV 2023") as a sortable value; later sessions compare greater.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExamMonth {
    pub year: u16,
    pub month: u8, // 1..=12
}

/// One sitting of one course (a re-attempt of an arrear is a separate attempt).
#[derive(Clone, Debug, PartialEq)]
pub struct CourseAttempt {
    pub code: String, // normalised: uppercase, no spaces
    pub name: String,
    pub semester: u32, // semester the course belongs to (not the exam session)
    pub exam: Option<ExamMonth>, // parsed from `GradeView.exam_session`; None if unparsable
    pub credits: u32,  // 0 = non-credit course (excluded from GPA)
    pub grade: Grade,
    pub cia: Option<u32>, // internal mark printed next to the grade, if numeric
}

/// One semester's results.
#[derive(Clone, Debug, PartialEq)]
pub struct SemesterResult {
    pub semester: u32,
    pub attempts: Vec<CourseAttempt>, // every attempt belonging to this semester
    pub portal_sgpa: Option<f32>,     // as published (`SemesterResultView.sgpa`)
    pub computed_sgpa: Option<f32>,   // `logic::gpa::sgpa` over this semester
    pub credits_registered: u32,      // sum of credits of counted courses (latest attempt each)
    pub credits_earned: u32,          // same, passed courses only
}

impl SemesterResult {
    /// Portal SGPA when published, else the computed one.
    pub fn sgpa(&self) -> Option<f32> {
        self.portal_sgpa.or(self.computed_sgpa)
    }
}

/// Where the headline CGPA came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CgpaSource {
    Portal,   // `SemesterResultView.cgpa` parsed successfully
    Computed, // fallback from grade records
}

/// Count of one grade overall and per semester.
#[derive(Clone, Debug, PartialEq)]
pub struct GradeBucket {
    pub grade: Grade,
    pub total: u32,
    pub by_semester: Vec<(u32, u32)>, // (semester, count), ascending semester
}

/// Grade distribution over all latest attempts, in `GRADE_ORDER`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct GradeDistribution {
    pub buckets: Vec<GradeBucket>,
    pub max_count: u32, // for bar scaling; >= 1
}

/// Everything the CGPA screen and the Home tile need, derived from sastrakit reads.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CgpaSnapshot {
    pub semesters: Vec<SemesterResult>, // ascending semester
    pub cgpa: Option<f32>,
    pub cgpa_source: Option<CgpaSource>,
    pub credits_earned: u32, // planner's "current credits"
    pub courses_cleared: u32,
    pub open_arrears: Vec<CourseAttempt>, // latest attempt is F/Absent
    pub unknown_grades: Vec<CourseAttempt>, // `Grade::Other`, shown as a notice
    pub distribution: GradeDistribution,
}
