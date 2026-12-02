//! Course history list. Current working view of the raw portal data; replaced by this feature's `screen.rs` once implemented.

use dioxus::prelude::*;

#[component]
pub fn CoursesView(list: Vec<sastrakit_legacy::CourseHistoryItem>) -> Element {
    rsx! {
        div {
            h2 { style: "font-size: 1.1rem; margin-top: 0;", "Course History" }
            if list.is_empty() {
                p { "No course history found." }
            } else {
                div {
                    style: "overflow-x: auto;",
                    table {
                        style: "width: 100%; border-collapse: collapse; font-size: 0.85rem;",
                        thead {
                            tr {
                                style: "background: #f8fafc; text-align: left;",
                                th { style: "padding: 8px;", "Course" }
                                th { style: "padding: 8px; text-align: center;", "Sem" }
                                th { style: "padding: 8px; text-align: center;", "Credits" }
                            }
                        }
                        tbody {
                            for item in list {
                                tr {
                                    style: "border-bottom: 1px solid #f1f5f9;",
                                    td { style: "padding: 8px;",
                                        div { style: "font-weight: 600;", "{item.code}" }
                                        div { style: "color: #64748b; font-size: 0.75rem;", "{item.description}" }
                                    }
                                    td { style: "padding: 8px; text-align: center;", "{item.semester}" }
                                    td { style: "padding: 8px; text-align: center;", "{item.credits}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
