//! Curriculum screen (`/curriculum`): the student's programme by semester,
//! one row per course with an "Open" action for its syllabus PDF.
//!
//! Data is sastrakit's stored curriculum (`programs()` / `curriculum()`).
//! sastrakit rev 43cb02a has the tables but no sync stage that fills them
//! (the public scraper only yields programme -> flipbook links), so until it
//! does this screen shows "not available yet".

use dioxus::prelude::*;

use crate::features::auth::use_auth;
use crate::ui::layout::{use_toast, Screen, TopBar};
use crate::ui::primitives::{
    Button, ButtonSize, ButtonVariant, Card, EmptyState, IconName, ListRow, Stack, TabItem, Tabs,
    TabsVariant, Text, TextVariant,
};
use crate::ui::theme::{Space, Tone};
use sastrakit::{CurriculumCourseView, ProgramView};

/// The stored programme that best matches the student's own (case-insensitive
/// containment either way); the first one when nothing matches.
fn pick_program<'a>(programs: &'a [ProgramView], mine: Option<&str>) -> Option<&'a ProgramView> {
    let mine = mine
        .map(|m| m.trim().to_lowercase())
        .filter(|m| !m.is_empty());
    mine.and_then(|m| {
        programs.iter().find(|p| {
            let name = p.program.to_lowercase();
            name.contains(&m) || m.contains(&name)
        })
    })
    .or_else(|| programs.first())
}

/// Distinct semester numbers, ascending.
fn semesters(courses: &[CurriculumCourseView]) -> Vec<u8> {
    let mut s: Vec<u8> = courses.iter().map(|c| c.semester_no).collect();
    s.sort_unstable();
    s.dedup();
    s
}

/// Semester tab to start on: the student's current one if listed, else the
/// first.
fn initial_semester(sems: &[u8], current: Option<u8>) -> Option<u8> {
    current
        .filter(|c| sems.contains(c))
        .or_else(|| sems.first().copied())
}

/// What the screen reads once from the store.
#[derive(Clone, Default, PartialEq)]
struct Loaded {
    title: String,
    courses: Vec<CurriculumCourseView>,
    current_semester: Option<u8>,
}

fn read(kit: &sastrakit::Sastrakit) -> Loaded {
    let profile = kit.profile().ok().flatten();
    let programs = kit.programs().unwrap_or_default();
    let mine = profile.as_ref().and_then(|p| p.program.clone());
    let Some(program) = pick_program(&programs, mine.as_deref()) else {
        return Loaded::default();
    };
    Loaded {
        title: program.program.clone(),
        courses: kit.curriculum(program.id).unwrap_or_default(),
        current_semester: profile.and_then(|p| p.current_semester),
    }
}

/// Semester tabs over one card of courses. States: nothing stored
/// (EmptyState "not available yet"), Ready.
#[component]
pub fn CurriculumScreen() -> Element {
    let auth = use_auth();
    let toast = use_toast();
    let data = use_signal(|| auth.kit().map(|k| read(&k)).unwrap_or_default());
    let sems = semesters(&data.read().courses);
    let mut selected = use_signal(|| initial_semester(&sems, data.peek().current_semester));

    let body = match selected()
        .filter(|s| sems.contains(s))
        .or_else(|| sems.first().copied())
    {
        None => rsx! {
            EmptyState {
                icon: IconName::Book,
                title: "Curriculum isn't available yet",
                message: "The programme syllabus hasn't been synced to this device.",
            }
        },
        Some(sem) => {
            let tabs: Vec<TabItem> = sems
                .iter()
                .map(|s| TabItem {
                    key: s.to_string(),
                    label: s.to_string(),
                })
                .collect();
            let rows: Vec<CurriculumCourseView> = data
                .read()
                .courses
                .iter()
                .filter(|c| c.semester_no == sem)
                .cloned()
                .collect();
            rsx! {
                Stack { gap: Space::Md,
                    if !data.read().title.is_empty() {
                        Text { variant: TextVariant::Caption, "{data.read().title}" }
                    }
                    Tabs {
                        items: tabs,
                        selected: sem.to_string(),
                        onchange: move |k: String| selected.set(k.parse().ok()),
                        variant: TabsVariant::Pill,
                        equal_width: true,
                    }
                    Card { padded: false,
                        for c in rows {
                            {
                                let title = c.course_title.clone().unwrap_or_else(|| c.course_code.clone());
                                let url = c.pdf_url.clone().filter(|u| !u.is_empty());
                                let initial = title
                                    .chars()
                                    .find(|ch| ch.is_alphanumeric())
                                    .map(|ch| ch.to_uppercase().to_string())
                                    .unwrap_or_default();
                                let open_url = url.clone();
                                rsx! {
                                    ListRow {
                                        key: "{c.course_code}",
                                        title,
                                        subtitle: if url.is_some() { "Syllabus PDF" } else { "No syllabus PDF" },
                                        initial,
                                        disabled: url.is_none(),
                                        trailing: rsx! {
                                            Button {
                                                label: "Open",
                                                size: ButtonSize::Sm,
                                                variant: ButtonVariant::Ghost,
                                                disabled: url.is_none(),
                                                onclick: move |_| {
                                                    if let Some(u) = &open_url {
                                                        if webbrowser::open(u).is_err() {
                                                            toast.show("Couldn't open the link", Tone::Danger);
                                                        }
                                                    }
                                                },
                                            }
                                        },
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };

    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Curriculum", back: true } },
            {body}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(id: i64, name: &str) -> ProgramView {
        ProgramView {
            id,
            school: "SoC".into(),
            program: name.into(),
            batch: None,
        }
    }

    fn course(sem: u8) -> CurriculumCourseView {
        CurriculumCourseView {
            semester_no: sem,
            course_code: format!("C{sem}"),
            course_title: None,
            credits: None,
            pdf_url: None,
        }
    }

    #[test]
    fn picks_matching_program_else_first() {
        let ps = [program(1, "B.Tech. ECE"), program(2, "B.Tech. CSE")];
        assert_eq!(
            pick_program(&ps, Some("b.tech. cse")).map(|p| p.id),
            Some(2)
        );
        assert_eq!(pick_program(&ps, Some("Law")).map(|p| p.id), Some(1));
        assert_eq!(pick_program(&ps, None).map(|p| p.id), Some(1));
        assert!(pick_program(&[], Some("x")).is_none());
    }

    #[test]
    fn semesters_sorted_unique_and_initial() {
        let s = semesters(&[course(5), course(3), course(5), course(4)]);
        assert_eq!(s, vec![3, 4, 5]);
        assert_eq!(initial_semester(&s, Some(5)), Some(5));
        assert_eq!(initial_semester(&s, Some(8)), Some(3));
        assert_eq!(initial_semester(&[], Some(1)), None);
    }
}
