//! Lab-day chooser.

use dioxus::prelude::*;

use crate::features::academic_calendar::logic::format::weekday_name;
use crate::features::attendance::model::Weekday;
use crate::ui::primitives::{Button, Card, ListRow, Sheet, Stack, Text, TextVariant};
use crate::ui::theme::Space;

/// Sheet with one row per day the lab is scheduled on. Save hands the chosen
/// day to `on_save`, which writes the timetable's lab-day pick (shared with
/// the Timetable tab) and recomputes the plans. Save stays off until a day
/// is chosen.
#[component]
pub fn LabDayPicker(
    course_code: String,
    course_name: String,
    options: Vec<Weekday>,
    selected: Option<Weekday>,
    on_save: EventHandler<Weekday>,
    on_close: EventHandler<()>,
) -> Element {
    let mut draft = use_signal(|| selected);
    let chosen = draft();
    rsx! {
        Sheet {
            open: true,
            on_close,
            title: "Your lab day",
            subtitle: course_name,
            unsaved: chosen != selected,
            footer: rsx! {
                Button {
                    label: "Save",
                    full_width: true,
                    disabled: chosen.is_none(),
                    onclick: move |_| {
                        if let Some(day) = *draft.peek() {
                            on_save.call(day);
                            on_close.call(());
                        }
                    },
                }
            },
            Stack { gap: Space::Md,
                Text { variant: TextVariant::Caption,
                    "{course_code} is on more than one day. Pick the one your batch attends; the Timetable tab follows it."
                }
                Card { padded: false,
                    for day in options {
                        ListRow {
                            key: "{weekday_name(day)}",
                            title: weekday_name(day).to_string(),
                            selected: chosen == Some(day),
                            onclick: move |_| draft.set(Some(day)),
                        }
                    }
                }
            }
        }
    }
}
