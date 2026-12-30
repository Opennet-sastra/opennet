//! Working-day corrections.

use dioxus::prelude::*;

use crate::features::academic_calendar::logic::format::weekday_name;
use crate::features::attendance::bunk_planner::logic::{
    effective_days, slot, slot_mut, TEACHING_DAYS,
};
use crate::features::attendance::bunk_planner::model::{WorkingDayCorrection, WorkingDays};
use crate::ui::primitives::{
    Button, ButtonVariant, Card, ListRow, Sheet, Stack, Stepper, Text, TextVariant,
};
use crate::ui::theme::Space;

/// Largest correction either way for one weekday.
const MAX_CORRECTION: i32 = 15;

/// Per weekday: its name, where the count comes from, and a -/+ stepper around
/// the resulting count; "Done" and "Reset all"; plans recompute live (every
/// change goes straight to `on_change`, which saves it).
#[component]
pub fn RecalibrateSheet(
    working: WorkingDays,
    correction: WorkingDayCorrection,
    /// e.g. "Semester: 412 hours · 103 can be missed", recomputed by the caller.
    summary: String,
    on_change: EventHandler<WorkingDayCorrection>,
    on_close: EventHandler<()>,
) -> Element {
    let effective = effective_days(&working, &correction);
    let changed = correction != WorkingDayCorrection::default();
    rsx! {
        Sheet {
            open: true,
            on_close,
            title: "Working days",
            footer: rsx! {
                Stack { gap: Space::Md,
                    Text { variant: TextVariant::Caption, "{summary}" }
                    Stack { gap: Space::Sm,
                        Button {
                            label: "Done",
                            full_width: true,
                            onclick: move |_| on_close.call(()),
                        }
                        Button {
                            label: "Reset all",
                            variant: ButtonVariant::Ghost,
                            full_width: true,
                            disabled: !changed,
                            onclick: move |_| on_change.call(WorkingDayCorrection::default()),
                        }
                    }
                }
            },
            Stack { gap: Space::Lg,
                Text { variant: TextVariant::Caption,
                    "Take a day off when classes are cancelled, add one for an extra working day."
                }
                Card { padded: false,
                    for day in TEACHING_DAYS {
                        ListRow {
                            key: "{weekday_name(day)}",
                            title: weekday_name(day).to_string(),
                            subtitle: count_line(
                                slot(&working.weekdays, day),
                                slot(&working.saturdays_following, day),
                                slot(&correction, day),
                            ),
                            trailing: rsx! {
                                Stepper {
                                    label: format!("{} working days", weekday_name(day)),
                                    value: slot(&correction, day),
                                    min: -MAX_CORRECTION,
                                    max: MAX_CORRECTION,
                                    format: slot(&effective, day).to_string(),
                                    onchange: move |v: i32| {
                                        let mut next = correction;
                                        if let Some(n) = slot_mut(&mut next, day) {
                                            *n = v.clamp(-MAX_CORRECTION, MAX_CORRECTION);
                                        }
                                        on_change.call(next);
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

/// Where a weekday's count comes from: "Calendar 14 + 1 Sat · you: −2".
fn count_line(base: u32, saturdays: u32, fix: i32) -> String {
    let mut line = format!("Calendar {base}");
    match saturdays {
        0 => {}
        n => line.push_str(&format!(" + {n} Sat")),
    }
    if fix != 0 {
        let sign = if fix < 0 { '\u{2212}' } else { '+' };
        line.push_str(&format!(" · you:\u{a0}{sign}{}", fix.unsigned_abs()));
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_says_what_the_calendar_and_the_student_counted() {
        assert_eq!(count_line(14, 0, 0), "Calendar 14");
        assert_eq!(
            count_line(14, 1, -2),
            "Calendar 14 + 1 Sat · you:\u{a0}\u{2212}2"
        );
        assert_eq!(count_line(9, 2, 1), "Calendar 9 + 2 Sat · you:\u{a0}+1");
    }
}
