//! Public website views (no login): updates, curriculum, faculty, calendar.

use dioxus::prelude::*;
use sastrakit::{BannerItem, CalendarEntry, CurriculumProgram, FacultyMember};

use crate::components::{card_style, empty_state, loading_spinner, section_title_style};

#[component]
pub fn UpdatesView(
    academic_updates: Vec<BannerItem>,
    news_events: Vec<BannerItem>,
    loading: bool,
) -> Element {
    rsx! {
        div {
            if loading && academic_updates.is_empty() && news_events.is_empty() {
                { loading_spinner() }
            } else {
                // Academic Updates
                div { style: "{card_style()}",
                    h2 { style: "{section_title_style()}", "📢 Academic Updates" }
                    if academic_updates.is_empty() {
                        { empty_state("No academic updates available.") }
                    } else {
                        div {
                            for item in &academic_updates {
                                BannerCard { item: item.clone() }
                            }
                        }
                    }
                }
                // News & Events
                div { style: "{card_style()}",
                    h2 { style: "{section_title_style()}", "📰 News & Events" }
                    if news_events.is_empty() {
                        { empty_state("No news & events available.") }
                    } else {
                        div {
                            for item in &news_events {
                                BannerCard { item: item.clone() }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn BannerCard(item: BannerItem) -> Element {
    rsx! {
        div {
            style: "padding: 10px 0; border-bottom: 1px solid #f1f5f9; display: flex; justify-content: space-between; align-items: flex-start;",
            div {
                style: "flex: 1;",
                p { style: "margin: 0; font-size: 0.9rem; color: #1e293b;", "{item.title}" }
            }
            if let Some(url) = &item.url {
                a {
                    href: "{url}",
                    target: "_blank",
                    style: "font-size: 0.75rem; color: #2563eb; margin-left: 12px; white-space: nowrap;",
                    "View →"
                }
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// PUBLIC: Curriculum
// ─────────────────────────────────────────────────────────────────────────────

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

#[component]
pub fn CalendarView(list: Vec<CalendarEntry>, loading: bool) -> Element {
    rsx! {
        div { style: "{card_style()}",
            h2 { style: "{section_title_style()}", "📅 Academic Calendar" }
            if loading && list.is_empty() {
                { loading_spinner() }
            } else if list.is_empty() {
                { empty_state("Calendar data not loaded yet. Tap ↺ Refresh above.") }
            } else {
                div {
                    for entry in &list {
                        div {
                            style: "display: flex; justify-content: space-between; align-items: flex-start; \
                                    padding: 10px 0; border-bottom: 1px solid #f1f5f9;",
                            div { style: "flex: 1; padding-right: 12px;",
                                div { style: "font-size: 0.9rem; font-weight: 600; color: #1e293b;", "{entry.event}" }
                                if !entry.date_range.is_empty() {
                                    div { style: "font-size: 0.8rem; color: #64748b; margin-top: 2px;", "📅 {entry.date_range}" }
                                }
                            }
                            if let Some(pdf_url) = &entry.pdf_url {
                                a {
                                    href: "{pdf_url}",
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
