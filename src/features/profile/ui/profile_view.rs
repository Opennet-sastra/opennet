//! Student profile card. Current working view of the raw portal data; replaced by this feature's `screen.rs` once implemented.

use crate::ui::legacy::InfoRow;
use dioxus::prelude::*;

#[component]
pub fn ProfileView(profile: Option<sastrakit_legacy::StudentProfile>) -> Element {
    if let Some(p) = profile {
        rsx! {
            div {
                h2 { style: "font-size: 1.1rem; margin-top: 0;", "Student Profile" }
                InfoRow { label: "Student ID", value: p.student_id }
                InfoRow { label: "Name", value: p.name }
                InfoRow { label: "Program", value: p.program }
                InfoRow { label: "Institution", value: p.institution }
                InfoRow { label: "Semester", value: p.semester }
            }
        }
    } else {
        rsx! { p { "No profile information available." } }
    }
}
