//! Course-wise list.

use dioxus::prelude::*;

use super::course_row::CourseRow;
use crate::features::attendance::model::{CourseView, Target};
use crate::ui::primitives::{Card, Stack};
use crate::ui::theme::Space;

// TODO(attendance): sort by standing (Below first) once the design asks for it.
/// One `CourseRow` per course, in portal order.
#[component]
pub fn CourseList(courses: Vec<CourseView>, target: Target) -> Element {
    rsx! {
        Card {
            Stack { gap: Space::Lg,
                for c in courses.iter() {
                    CourseRow { key: "{c.record.course_code}", course: c.clone(), target }
                }
            }
        }
    }
}
