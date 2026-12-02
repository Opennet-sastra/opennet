//! Faculty directory (public website): search and list.

use crate::ui::legacy::{card_style, empty_state, loading_spinner, section_title_style};
use dioxus::prelude::*;
use sastrakit_legacy::FacultyMember;

#[component]
pub fn FacultyView(
    list: Vec<FacultyMember>,
    loading: bool,
    on_select: EventHandler<FacultyMember>,
) -> Element {
    let mut search = use_signal(String::new);

    rsx! {
        div { style: "{card_style()}",
            h2 { style: "{section_title_style()}", "👨‍🏫 Faculty Directory" }

            if loading && list.is_empty() {
                { loading_spinner() }
            } else if list.is_empty() {
                { empty_state("Faculty data not loaded yet. Tap ↺ Refresh above.") }
            } else {
                // Search bar
                input {
                    style: "width: 100%; box-sizing: border-box; padding: 8px 12px; \
                            border: 1px solid #cbd5e1; border-radius: 6px; margin-bottom: 14px; font-size: 0.9rem;",
                    r#type: "text",
                    placeholder: "Search by name, department…",
                    value: "{search()}",
                    oninput: move |e| search.set(e.value()),
                }

                // Faculty count
                {
                    let query = search().to_lowercase();
                    let filtered: Vec<&FacultyMember> = list.iter()
                        .filter(|f| {
                            if query.is_empty() { return true; }
                            f.name.to_lowercase().contains(&query)
                                || f.department.to_lowercase().contains(&query)
                                || f.designation.to_lowercase().contains(&query)
                        })
                        .collect();

                    rsx! {
                        p { style: "font-size: 0.75rem; color: #94a3b8; margin-bottom: 10px;",
                            "Showing {filtered.len()} of {list.len()} faculty"
                        }
                        div {
                            for member in filtered {
                                {
                                    let m = member.clone();
                                    rsx! {
                                        div {
                                            style: "display: flex; align-items: center; gap: 12px; \
                                                    padding: 10px; border-bottom: 1px solid #f1f5f9; \
                                                    cursor: pointer; border-radius: 6px; \
                                                    transition: background 0.1s;",
                                            onclick: move |_| on_select.call(m.clone()),
                                            // Photo avatar
                                            div {
                                                style: "width: 44px; height: 44px; border-radius: 50%; \
                                                        background: #dbeafe; display: flex; align-items: center; \
                                                        justify-content: center; font-size: 1.2rem; flex-shrink: 0;",
                                                if let Some(photo) = &member.photo_url {
                                                    img {
                                                        src: "{photo}",
                                                        style: "width: 44px; height: 44px; border-radius: 50%; object-fit: cover;",
                                                        alt: "photo",
                                                    }
                                                } else {
                                                    "👤"
                                                }
                                            }
                                            div { style: "flex: 1;",
                                                div { style: "font-weight: 600; font-size: 0.9rem;", "{member.name}" }
                                                div { style: "font-size: 0.8rem; color: #64748b;", "{member.designation}" }
                                                div { style: "font-size: 0.75rem; color: #94a3b8;", "{member.department}" }
                                            }
                                            span { style: "color: #94a3b8; font-size: 1rem;", "›" }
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
}
