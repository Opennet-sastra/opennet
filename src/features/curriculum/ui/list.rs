//! Curriculum programme list (public website).

use crate::ui::legacy::{card_style, empty_state, loading_spinner, section_title_style};
use dioxus::prelude::*;
use sastrakit_legacy::CurriculumProgram;

#[component]
pub fn CurriculumView(
    list: Vec<CurriculumProgram>,
    loading: bool,
    on_select: EventHandler<CurriculumProgram>,
) -> Element {
    rsx! {
        div { style: "{card_style()}",
            h2 { style: "{section_title_style()}", "📚 Curriculum & Syllabus" }
            if loading && list.is_empty() {
                { loading_spinner() }
            } else if list.is_empty() {
                { empty_state("Curriculum data not loaded yet. Tap ↺ Refresh above.") }
            } else {
                div {
                    // Group by school
                    {
                        let mut schools: Vec<String> = list.iter().map(|p| p.school.clone()).collect();
                        schools.dedup();
                        rsx! {
                            for school in schools {
                                div { style: "margin-bottom: 20px;",
                                    h3 { style: "font-size: 0.95rem; color: #475569; margin-bottom: 8px; \
                                                 text-transform: uppercase; letter-spacing: 0.05em;",
                                        "{school}"
                                    }
                                    div { style: "display: flex; flex-wrap: wrap; gap: 8px;",
                                        for prog in list.iter().filter(|p| p.school == school) {
                                            {
                                                let prog_clone = prog.clone();
                                                rsx! {
                                                    button {
                                                        style: "background: #eff6ff; border: 1px solid #bfdbfe; \
                                                                padding: 10px 14px; border-radius: 8px; cursor: pointer; \
                                                                text-align: left; min-width: 120px;",
                                                        onclick: move |_| on_select.call(prog_clone.clone()),
                                                        div { style: "font-weight: 700; color: #1e3a8a; font-size: 0.95rem;", "{prog.program}" }
                                                        div { style: "font-size: 0.75rem; color: #64748b; margin-top: 2px;", "{prog.batch}" }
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
        }
    }
}
