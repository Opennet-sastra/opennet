//! "Your lab batch": one question per split-batch group, e.g.
//! "Tue P5-6: Physics Lab or Chemistry Lab?". Picking the first day's lab
//! sets the other day automatically (the batches swap).

use dioxus::prelude::*;

use crate::features::timetable::logic::{weekday_short, SplitChoice};
use crate::ui::theme::Space;
use crate::ui::{Button, ButtonVariant, Card, Sheet, Stack, Text, TextVariant};

/// "P5-6" / "P5" for the group's periods on its first day.
pub fn periods_label(group: &SplitChoice) -> String {
    match (group.periods.first(), group.periods.last()) {
        (Some(a), Some(b)) if a != b => format!("P{}-{}", a.0, b.0),
        (Some(a), _) => format!("P{}", a.0),
        _ => String::new(),
    }
}

/// "Tue Physics Lab · Thu Chemistry Lab" for picking `code` on the first day.
pub fn option_label(group: &SplitChoice, code: &str) -> String {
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
    let mut parts = vec![format!("{} {}", weekday_short(group.days[0]), name(code))];
    if let (Some(day), Some(other)) = (group.days.get(1), other) {
        parts.push(format!("{} {}", weekday_short(*day), name(other)));
    }
    parts.join(" \u{b7} ")
}

/// Sheet listing every split group with one button per option.
#[component]
pub fn BatchSheet(
    groups: Vec<SplitChoice>,
    on_pick: EventHandler<(SplitChoice, String)>,
    on_close: EventHandler<()>,
) -> Element {
    rsx! {
        Sheet { open: true, on_close, title: "Your lab batch",
            Stack { gap: Space::Md,
                if groups.is_empty() {
                    Text { variant: TextVariant::Body,
                        "Your timetable has no split-batch labs, so there is nothing to choose."
                    }
                } else {
                    Text { variant: TextVariant::Caption, muted: true,
                        "Half the class does one lab and half the other, then you swap. Pick what you have on the first day; the other day follows."
                    }
                }
                for (i, group) in groups.into_iter().enumerate() {
                    Card { key: "{i}",
                        Stack { gap: Space::Sm,
                            Text { variant: TextVariant::Heading,
                                "{weekday_short(group.days[0])} {periods_label(&group)}"
                            }
                            for course in group.courses.clone() {
                                {
                                    let picked = group.picked_first_day.as_deref() == Some(course.code.as_str());
                                    let g = group.clone();
                                    let code = course.code.clone();
                                    rsx! {
                                        Button {
                                            key: "{course.code}",
                                            label: option_label(&group, &course.code),
                                            icon: if picked { Some(crate::ui::IconName::Check) } else { None },
                                            variant: if picked { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                            full_width: true,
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
        assert_eq!(periods_label(&g), "P5-6");
        assert_eq!(
            option_label(&g, "PHYL"),
            "Tue Physics Lab \u{b7} Thu Chemistry Lab"
        );
    }
}
