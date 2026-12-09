//! Plain internal-marks data types.

pub mod change; // "new marks" events reported by sastrakit
pub mod marks; // components and per-course marks
pub mod targets; // grade thresholds, end-sem targets, CIA planner results

pub use change::{MarksChange, MarksChangeKind};
pub use marks::{Component, ComponentKind, CourseKind, CourseMarks, InternalTotal, MarkValue};
pub use targets::{EndSemTarget, GradeThreshold, NextCia, WhatIf};
