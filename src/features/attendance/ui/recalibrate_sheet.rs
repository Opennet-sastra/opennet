//! Working-day corrections.

use dioxus::prelude::*;

use crate::features::attendance::bunk_planner::logic::{
    effective_days, slot, slot_mut, TEACHING_DAYS,
};
use crate::features::attendance::bunk_planner::model::{WorkingDayCorrection, WorkingDays};
use crate::features::timetable::logic::weekday_short;
use crate::ui::primitives::{Button, ButtonVariant, Sheet, Stack, Stepper, Text, TextVariant};
use crate::ui::theme::Space;

/// Largest correction either way for one weekday.
const MAX_CORRECTION: i32 = 15;

/// Per weekday: calendar count (+ Saturdays following it), -/+ stepper for the
/// correction, resulting count; "Reset all"; plans recompute live (every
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
            title: "Recalibrate working days",
            footer: rsx! {
                Stack { gap: Space::Sm,
                    Text { variant: TextVariant::Caption, "{summary}" }
                    Button {
                        label: "Reset all",
                        variant: ButtonVariant::Ghost,
                        full_width: true,
                        disabled: !changed,
                        onclick: move |_| on_change.call(WorkingDayCorrection::default()),
                    }
                }
            },
            Stack { gap: Space::Md,
                Text { variant: TextVariant::Caption,
                    "Fix the calendar's count when classes are cancelled (−) or extra working days are added (+)."
                }
                for day in TEACHING_DAYS {
                    {
                        let base = slot(&working.weekdays, day);
                        let sat = slot(&working.saturdays_following, day);
                        let fix = slot(&correction, day);
                        let calendar = if sat > 0 {
                            format!("calendar {base} + {sat} Sat")
                        } else {
                            format!("calendar {base}")
                        };
                        let shown = format!(
                            "{} days ({calendar}{})",
                            slot(&effective, day),
                            if fix == 0 { String::new() } else { format!(", {fix:+}") }
                        );
                        rsx! {
                            Stepper {
                                key: "{weekday_short(day)}",
                                label: weekday_short(day).to_string(),
                                value: fix,
                                min: -MAX_CORRECTION,
                                max: MAX_CORRECTION,
                                format: shown,
                                onchange: move |v: i32| {
                                    let mut next = correction;
                                    if let Some(n) = slot_mut(&mut next, day) {
                                        *n = v.clamp(-MAX_CORRECTION, MAX_CORRECTION);
                                    }
                                    on_change.call(next);
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}
