//! One faculty member's details (public website).

use crate::ui::legacy::card_style;
use dioxus::prelude::*;
use sastrakit_legacy::FacultyMember;

#[component]
pub fn FacultyDetailView(member: FacultyMember, on_back: EventHandler<MouseEvent>) -> Element {
    rsx! {
        div { style: "{card_style()}",
            // Back
            div { style: "margin-bottom: 16px;",
                button {
                    style: "background: #e2e8f0; border: none; padding: 6px 12px; border-radius: 6px; cursor: pointer;",
                    onclick: on_back,
                    "← Back to Faculty"
                }
            }

            // Header card
            div {
                style: "display: flex; gap: 16px; align-items: flex-start; margin-bottom: 20px; \
                        padding-bottom: 20px; border-bottom: 1px solid #e2e8f0;",
                div {
                    style: "width: 72px; height: 72px; border-radius: 50%; background: #dbeafe; \
                            display: flex; align-items: center; justify-content: center; font-size: 2rem; flex-shrink: 0;",
                    if let Some(photo) = &member.photo_url {
                        img {
                            src: "{photo}",
                            style: "width: 72px; height: 72px; border-radius: 50%; object-fit: cover;",
                            alt: "photo",
                        }
                    } else {
                        "👤"
                    }
                }
                div {
                    h2 { style: "margin: 0 0 4px 0; font-size: 1.1rem; color: #1e3a8a;", "{member.name}" }
                    p { style: "margin: 0 0 2px 0; font-size: 0.9rem; color: #475569;", "{member.designation}" }
                    p { style: "margin: 0; font-size: 0.85rem; color: #94a3b8;", "{member.department}" }
                    if let Some(email) = &member.email {
                        a {
                            href: "mailto:{email}",
                            style: "font-size: 0.85rem; color: #2563eb; display: block; margin-top: 4px;",
                            "✉ {email}"
                        }
                    }
                }
            }

            if let Some(detail) = &member.detail {
                // Qualifications
                if !detail.qualifications.is_empty() {
                    div { style: "margin-bottom: 16px;",
                        h3 { style: "font-size: 0.9rem; font-weight: 700; color: #475569; margin-bottom: 6px;", "🎓 Qualifications" }
                        p { style: "font-size: 0.85rem; color: #334155; margin: 0;", "{detail.qualifications}" }
                    }
                }
                // Experience
                if !detail.experience.is_empty() {
                    div { style: "margin-bottom: 16px;",
                        h3 { style: "font-size: 0.9rem; font-weight: 700; color: #475569; margin-bottom: 6px;", "💼 Experience" }
                        p { style: "font-size: 0.85rem; color: #334155; margin: 0;", "{detail.experience}" }
                    }
                }
                // Research areas
                if !detail.research_areas.is_empty() {
                    div { style: "margin-bottom: 16px;",
                        h3 { style: "font-size: 0.9rem; font-weight: 700; color: #475569; margin-bottom: 6px;", "🔬 Research Areas" }
                        div { style: "display: flex; flex-wrap: wrap; gap: 6px;",
                            for area in &detail.research_areas {
                                span {
                                    style: "background: #eff6ff; color: #1e40af; padding: 3px 10px; \
                                            border-radius: 999px; font-size: 0.8rem;",
                                    "{area}"
                                }
                            }
                        }
                    }
                }
                // Publications
                if !detail.publications.is_empty() {
                    div { style: "margin-bottom: 16px;",
                        h3 { style: "font-size: 0.9rem; font-weight: 700; color: #475569; margin-bottom: 6px;",
                            "📄 Publications ({detail.publications.len()})"
                        }
                        for (i, pub_) in detail.publications.iter().enumerate() {
                            div {
                                style: "font-size: 0.8rem; color: #334155; padding: 6px 0; \
                                        border-bottom: 1px solid #f8fafc;",
                                "{i + 1}. {pub_}"
                            }
                        }
                    }
                }
            } else {
                div {
                    style: "text-align: center; padding: 24px; color: #64748b;",
                    p { "Detailed profile not yet loaded." }
                    a {
                        href: "{member.profile_url}",
                        target: "_blank",
                        style: "color: #2563eb; font-size: 0.9rem;",
                        "View full profile →"
                    }
                }
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// PUBLIC: Calendar
// ─────────────────────────────────────────────────────────────────────────────
