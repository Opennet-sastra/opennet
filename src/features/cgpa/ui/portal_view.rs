//! GPA summary and grade list. Current working view of the raw portal data; replaced by this feature's `screen.rs` once implemented.

use dioxus::prelude::*;

#[component]
pub fn GradesView(
    gpa: Option<sastrakit_legacy::GpaSummary>,
    list: Vec<sastrakit_legacy::GradeRecord>,
) -> Element {
    rsx! {
        div {
            h2 { style: "font-size: 1.1rem; margin-top: 0;", "Grades & GPA" }
            if let Some(summary) = gpa {
                div {
                    style: "background: #eff6ff; padding: 12px; border-radius: 6px; margin-bottom: 16px;",
                    if let Some(cgpa) = summary.cgpa {
                        div { style: "font-size: 1.1rem; font-weight: bold; color: #1e40af;", "CGPA: {cgpa}" }
                    }
                    if !summary.sgpa_list.is_empty() {
                        div {
                            style: "display: flex; gap: 12px; margin-top: 8px; flex-wrap: wrap;",
                            for (sem, sgpa) in summary.sgpa_list {
                                span { style: "font-size: 0.85rem; color: #1e3a8a;", "Sem {sem}: {sgpa}" }
                            }
                        }
                    }
                }
            }
            if list.is_empty() {
                p { "No grades recorded." }
            } else {
                div {
                    style: "overflow-x: auto;",
                    table {
                        style: "width: 100%; border-collapse: collapse; font-size: 0.85rem;",
                        thead {
                            tr {
                                style: "background: #f8fafc; text-align: left;",
                                th { style: "padding: 8px;", "Sem" }
                                th { style: "padding: 8px;", "Course" }
                                th { style: "padding: 8px; text-align: center;", "Grade" }
                            }
                        }
                        tbody {
                            for item in list {
                                tr {
                                    style: "border-bottom: 1px solid #f1f5f9;",
                                    td { style: "padding: 8px;", "{item.semester}" }
                                    td { style: "padding: 8px;",
                                        div { style: "font-weight: 600;", "{item.code}" }
                                        div { style: "color: #64748b; font-size: 0.75rem;", "{item.description}" }
                                    }
                                    td { style: "padding: 8px; text-align: center; font-weight: bold;", "{item.grade}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
