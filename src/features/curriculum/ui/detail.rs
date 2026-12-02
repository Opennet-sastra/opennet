//! One programme's curriculum details (public website).

use crate::ui::legacy::card_style;
use dioxus::prelude::*;
use sastrakit_legacy::CurriculumProgram;

#[component]
pub fn ProgramDetailView(program: CurriculumProgram, on_back: EventHandler<MouseEvent>) -> Element {
    rsx! {
        div { style: "{card_style()}",
            // Back button
            div { style: "margin-bottom: 16px; display: flex; align-items: center; gap: 10px;",
                button {
                    style: "background: #e2e8f0; border: none; padding: 6px 12px; border-radius: 6px; cursor: pointer;",
                    onclick: on_back,
                    "← Back"
                }
                h2 { style: "font-size: 1.05rem; margin: 0; color: #1e3a8a;",
                    "{program.school} — {program.program} ({program.batch})"
                }
            }

            if program.semesters.is_empty() {
                div {
                    style: "text-align: center; padding: 24px; color: #64748b;",
                    p { "No course details scraped yet." }
                    a {
                        href: "{program.index_url}",
                        target: "_blank",
                        style: "color: #2563eb; font-size: 0.9rem;",
                        "Open full curriculum page →"
                    }
                }
            } else {
                for sem in &program.semesters {
                    div { style: "margin-bottom: 16px;",
                        h3 { style: "font-size: 0.9rem; font-weight: 700; color: #475569; \
                                     border-bottom: 2px solid #e2e8f0; padding-bottom: 6px; margin-bottom: 8px;",
                            "Semester {sem.semester}"
                        }
                        for course in &sem.courses {
                            div {
                                style: "display: flex; justify-content: space-between; align-items: center; \
                                        padding: 8px 0; border-bottom: 1px solid #f8fafc;",
                                div {
                                    div { style: "font-weight: 600; font-size: 0.85rem;", "{course.code}" }
                                    div { style: "font-size: 0.8rem; color: #64748b;", "{course.name}" }
                                }
                                a {
                                    href: "{course.pdf_url}",
                                    target: "_blank",
                                    style: "font-size: 0.75rem; background: #2563eb; color: white; \
                                            padding: 4px 10px; border-radius: 4px; text-decoration: none; white-space: nowrap;",
                                    "📄 PDF"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// PUBLIC: Faculty
// ─────────────────────────────────────────────────────────────────────────────
