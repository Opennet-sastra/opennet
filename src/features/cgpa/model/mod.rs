//! Plain CGPA data types. No logic beyond trivial accessors.

pub mod calculator; // editable SGPA calculator rows and outcome
pub mod grade; // letter grade scale
pub mod planner; // target planner inputs/outputs and grade combinations
pub mod record; // course attempts, semester results, snapshot, distribution

pub use calculator::{CalcOutcome, CalcRow, RowSource};
pub use grade::Grade;
pub use planner::{
    CombinationRow, CombinationStrategy, GradeCombination, Projection, RequiredSgpa,
};
pub use record::{
    CgpaSnapshot, CgpaSource, CourseAttempt, ExamMonth, GradeBucket, GradeDistribution,
    SemesterResult,
};
