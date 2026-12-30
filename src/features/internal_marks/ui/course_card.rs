//! One course: name, code, "New" badge, rounded internal "38 / 50", component rows,
//! and (expanded) grade targets, CIA planner and what-if sections.

use dioxus::prelude::*;

use super::breakdown_row::BreakdownRow;
use super::cia_planner::CiaPlanner;
use super::grade_targets::GradeTargets;
use super::what_if::WhatIfSection;
use crate::features::internal_marks::logic::cia_plan::MIDS_PER_COURSE;
use crate::features::internal_marks::logic::totals::{format_mark, rounded, INTERNAL_MAX};
use crate::features::internal_marks::logic::what_if;
use crate::features::internal_marks::model::{ComponentKind, CourseKind, CourseMarks, MarkValue};
use crate::features::internal_marks::state::MarksState;
use crate::ui::{Align, Axis, Badge, Card, Icon, IconName, ListRow, Space, Stack, Tone};

/// Planner target when the user has not picked one.
const DEFAULT_TARGET: u8 = 40;

#[component]
pub fn CourseCard(
    course: CourseMarks,
    is_new: bool,
    expanded: bool,
    on_toggle: EventHandler<String>,
) -> Element {
    let state = use_context::<MarksState>();
    let total = format!(
        "{} / {}",
        rounded(course.total),
        format_mark(course.total.max)
    );
    let code = course.code.clone();

    let turn = if expanded { "180deg" } else { "0deg" };
    let trailing = rsx! {
        Stack { axis: Axis::Horizontal, gap: Space::Sm, align: Align::Center,
            span { class: "ui-text", style: "font:var(--type-body);font-weight:600", "{total}" }
            span { style: "display:flex;transform:rotate({turn})",
                Icon { name: IconName::ChevronDown, size: 18 }
            }
        }
    };

    let new_badge = is_new.then(|| {
        rsx! {
            Badge { label: "New", tone: Tone::Info }
        }
    });

    if !expanded {
        return rsx! {
            Card { padded: false,
                ListRow {
                    title: course.name.clone(),
                    subtitle: course.code.clone(),
                    trailing,
                    below: new_badge,
                    chevron: false,
                    expanded: false,
                    onclick: move |_| on_toggle.call(code.clone()),
                }
            }
        };
    }

    let mids_written = course
        .components
        .iter()
        .filter(|c| matches!(c.kind, ComponentKind::MidTerm { .. }))
        .filter(|c| !matches!(c.value, MarkValue::NotEntered))
        .count();
    let theory = course.kind == CourseKind::Theory;
    let show_planner = theory && mids_written < MIDS_PER_COURSE;
    let show_what_if = what_if::applies(&course);
    let show_targets = course.total.max == INTERNAL_MAX;

    let target = state
        .cia_target
        .read()
        .get(&course.code)
        .copied()
        .unwrap_or(DEFAULT_TARGET);
    let inputs = state
        .what_if
        .read()
        .get(&course.code)
        .cloned()
        .unwrap_or_default();

    let toggle_code = course.code.clone();
    let target_code = course.code.clone();
    let what_if_code = course.code.clone();
    let mut cia_target = state.cia_target;
    let mut what_if_map = state.what_if;

    rsx! {
        Card { padded: false,
            ListRow {
                title: course.name.clone(),
                subtitle: course.code.clone(),
                trailing,
                below: new_badge,
                chevron: false,
                expanded: true,
                onclick: move |_| on_toggle.call(toggle_code.clone()),
            }
            div { style: "padding:var(--space-xs) var(--space-lg) var(--space-lg)",
                Stack { gap: Space::Xl,
                    if !course.components.is_empty() {
                        Stack { gap: Space::Md,
                            for c in course.components.iter() {
                                BreakdownRow { key: "{c.id}", component: c.clone() }
                            }
                        }
                    }
                    if show_targets {
                        GradeTargets { internal: course.total.scored }
                    }
                    if show_planner {
                        CiaPlanner {
                            course: course.clone(),
                            target,
                            on_target: move |t: u8| {
                                cia_target.write().insert(target_code.clone(), t);
                            },
                        }
                    }
                    if show_what_if {
                        WhatIfSection {
                            course: course.clone(),
                            inputs,
                            on_change: move |w| {
                                what_if_map.write().insert(what_if_code.clone(), w);
                            },
                        }
                    }
                }
            }
        }
    }
}
