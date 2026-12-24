//! "Your lab batch": one question per split-batch group, e.g.
//! "Tue P5-6: Physics Lab or Chemistry Lab?". Picking the first day's lab
//! sets the other day automatically (the batches swap).

use dioxus::prelude::*;

use super::day_note::weekday_name;
use crate::features::timetable::logic::SplitChoice;
use crate::ui::theme::Space;
use crate::ui::{Button, Card, ListRow, Section, Sheet, Stack, Text, TextVariant};

/// "Tuesday, hours 5–6" for the group's first day.
pub fn when_label(group: &SplitChoice) -> String {
    let day = weekday_name(group.days[0]);
    match (group.periods.first(), group.periods.last()) {
        (Some(a), Some(b)) if a != b => format!("{day}, hours {}–{}", a.0, b.0),
        (Some(a), _) => format!("{day}, hour {}", a.0),
        _ => day.to_string(),
    }
}

/// What picking `code` on the first day means: that lab, then the other
/// day's ("Physics Lab", "Then Chemistry Lab on Thursday").
pub fn option_label(group: &SplitChoice, code: &str) -> (String, Option<String>) {
    let name = |c: &str| {
        group
            .courses
            .iter()
            .find(|x| x.code == c)
            .map_or_else(|| c.to_string(), |x| x.name.clone())
    };
    let other = group
        .courses
        .iter()
        .map(|c| c.code.as_str())
        .find(|c| *c != code);
    let then = group
        .days
        .get(1)
        .zip(other)
        .map(|(day, other)| format!("Then {} on {}", name(other), weekday_name(*day)));
    (name(code), then)
}

/// Sheet listing every split group with one row per option; a tap saves.
#[component]
pub fn BatchSheet(
    groups: Vec<SplitChoice>,
    on_pick: EventHandler<(SplitChoice, String)>,
    on_close: EventHandler<()>,
) -> Element {
    rsx! {
        Sheet {
            open: true,
            on_close,
            title: "Your lab batch",
            footer: rsx! {
                Button {
                    label: "Done",
                    full_width: true,
                    onclick: move |_| on_close.call(()),
                }
            },
            Stack { gap: Space::Md,
                if groups.is_empty() {
                    Text { variant: TextVariant::Body,
                        "Your timetable has no split-batch labs, so there is nothing to choose."
                    }
                } else {
                    Text { variant: TextVariant::Caption, muted: true,
                        "The two halves of the class swap labs. Pick what you have on the first day; the other day follows."
                    }
                }
                for (i, group) in groups.into_iter().enumerate() {
                    Section { key: "{i}", title: when_label(&group),
                        Card { padded: false,
                            for course in group.courses.clone() {
                                {
                                    let picked = group.picked_first_day.as_deref() == Some(course.code.as_str());
                                    let (title, subtitle) = option_label(&group, &course.code);
                                    let g = group.clone();
                                    let code = course.code.clone();
                                    rsx! {
                                        ListRow {
                                            key: "{course.code}",
                                            title,
                                            subtitle,
                                            selected: picked,
                                            onclick: move |_| on_pick.call((g.clone(), code.clone())),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::timetable::model::{Course, PeriodNo, Weekday};

    #[test]
    fn labels() {
        let g = SplitChoice {
            courses: vec![
                Course {
                    code: "CHEL".into(),
                    name: "Chemistry Lab".into(),
                    ..Course::default()
                },
                Course {
                    code: "PHYL".into(),
                    name: "Physics Lab".into(),
                    ..Course::default()
                },
            ],
            days: vec![Weekday::Tue, Weekday::Thu],
            periods: vec![PeriodNo(5), PeriodNo(6)],
            picked_first_day: None,
        };
        assert_eq!(when_label(&g), "Tuesday, hours 5–6");
        assert_eq!(
            option_label(&g, "PHYL"),
            (
                "Physics Lab".to_string(),
                Some("Then Chemistry Lab on Thursday".to_string())
            )
        );
    }
}
