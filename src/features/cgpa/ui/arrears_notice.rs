//! `Banner` listing open arrears and unrecognised grades (never hidden silently).

use dioxus::prelude::*;

use crate::features::cgpa::model::CourseAttempt;

#[component]
pub fn ArrearsNotice(arrears: Vec<CourseAttempt>, unknown: Vec<CourseAttempt>) -> Element {
    todo!()
}
