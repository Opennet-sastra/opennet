//! Hours-per-weekday editor for the overall plan.

use dioxus::prelude::*;

use crate::features::academic_calendar::logic::format::weekday_name;
use crate::features::attendance::bunk_planner::logic::{slot, slot_mut, TEACHING_DAYS};
use crate::features::attendance::bunk_planner::model::DailyHours;
use crate::ui::primitives::{
    Button, ButtonVariant, Card, ListRow, Sheet, Stack, Stepper, Text, TextVariant,
};
use crate::ui::theme::Space;

/// Most class hours in one day the editor allows.
const MAX_HOURS: i32 = 8;

/// Monday..Friday rows, each with a stepper (0..=8), "Use timetable" resets to the timetable's hours, Save.
/// `on_save(None)` means "follow the timetable" (clears the saved override).
#[component]
pub fn DailyHoursSheet(
    hours: DailyHours,
    timetable: DailyHours,
    on_save: EventHandler<Option<DailyHours>>,
    on_close: EventHandler<()>,
) -> Element {
    let mut draft = use_signal(|| hours);
    let current = draft();
    let from_timetable = current == timetable;
    rsx! {
        Sheet {
            open: true,
            on_close,
            title: "Hours per day",
            unsaved: current != hours,
            footer: rsx! {
                Stack { gap: Space::Sm,
                    Button {
                        label: "Save",
                        full_width: true,
                        onclick: move |_| {
                            let d = *draft.peek();
                            on_save.call((d != timetable).then_some(d));
                            on_close.call(());
                        },
                    }
                    Button {
                        label: "Use timetable",
                        variant: ButtonVariant::Ghost,
                        full_width: true,
                        disabled: from_timetable,
                        onclick: move |_| draft.set(timetable),
                    }
                }
            },
            Stack { gap: Space::Md,
                Text { variant: TextVariant::Caption,
                    "Class hours on each weekday. Saturdays that follow a weekday's order use that day's hours."
                }
                Card { padded: false,
                    for day in TEACHING_DAYS {
                        ListRow {
                            key: "{weekday_name(day)}",
                            title: weekday_name(day).to_string(),
                            subtitle: (slot(&current, day) != slot(&timetable, day))
                                .then(|| format!("Timetable: {}", slot(&timetable, day))),
                            trailing: rsx! {
                                Stepper {
                                    label: format!("{} hours", weekday_name(day)),
                                    value: i32::try_from(slot(&current, day)).unwrap_or(0),
                                    min: 0,
                                    max: MAX_HOURS,
                                    onchange: move |v: i32| {
                                        if let Some(n) = slot_mut(&mut *draft.write(), day) {
                                            *n = u32::try_from(v.clamp(0, MAX_HOURS)).unwrap_or(0);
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
