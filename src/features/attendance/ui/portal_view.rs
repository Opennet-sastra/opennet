//! Course-wise attendance list. Current working view of the raw portal data; replaced by this feature's `screen.rs` once implemented.

use dioxus::prelude::*;

#[component]
pub fn AttendanceView(list: Vec<sastrakit_legacy::AttendanceRecord>) -> Element {
    rsx! {
        div {
            h2 { style: "font-size: 1.1rem; margin-top: 0;", "Attendance (Course-wise)" }
            if list.is_empty() {
                p { "No attendance records found." }
            } else {
                div {
                    style: "overflow-x: auto;",
                    table {
                        style: "width: 100%; border-collapse: collapse; font-size: 0.85rem;",
                        thead {
                            tr {
                                style: "background: #f8fafc; text-align: left;",
                                th { style: "padding: 8px; border-bottom: 2px solid #e2e8f0;", "Course" }
                                th { style: "padding: 8px; border-bottom: 2px solid #e2e8f0; text-align: center;", "Attended" }
                                th { style: "padding: 8px; border-bottom: 2px solid #e2e8f0; text-align: center;", "%" }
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
                                    td { style: "padding: 8px; text-align: center;", "{item.present} / {item.total}" }
                                    td {
                                        style: "padding: 8px; text-align: center; font-weight: bold; \
                                                color: if item.percentage < 75 { \"#dc2626\" } else { \"#16a34a\" };",
                                        "{item.percentage}%"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
