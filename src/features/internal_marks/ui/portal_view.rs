//! Internal marks list. Current working view of the raw portal data; replaced by this feature's `screen.rs` once implemented.

use dioxus::prelude::*;

#[component]
pub fn MarksView(list: Vec<sastrakit_legacy::InternalMark>) -> Element {
    rsx! {
        div {
            h2 { style: "font-size: 1.1rem; margin-top: 0;", "Internal Marks" }
            if list.is_empty() {
                p { "No marks recorded." }
            } else {
                div {
                    style: "overflow-x: auto;",
                    table {
                        style: "width: 100%; border-collapse: collapse; font-size: 0.85rem;",
                        thead {
                            tr {
                                style: "background: #f8fafc; text-align: left;",
                                th { style: "padding: 8px;", "Course" }
                                th { style: "padding: 8px;", "Component" }
                                th { style: "padding: 8px; text-align: right;", "Marks" }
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
                                    td { style: "padding: 8px;", "{item.component}" }
                                    td { style: "padding: 8px; text-align: right; font-weight: 600;", "{item.marks} / {item.max_marks}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
