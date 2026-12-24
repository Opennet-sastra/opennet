//! Sheet to correct a date's day order: follows weekday X, or no classes.

use dioxus::prelude::*;

use super::day_note::weekday_name;
use crate::features::timetable::logic::short_date_label;
use crate::features::timetable::model::{DayOrder, LocalDate, NoClassReason, Weekday};
use crate::features::timetable::service::MARKED_NO_CLASSES;
use crate::ui::theme::Space;
use crate::ui::{Card, IconName, ListRow, Sheet, Stack, Text, TextVariant};

/// Weekday orders a date can follow.
const ORDERS: [Weekday; 6] = [
    Weekday::Mon,
    Weekday::Tue,
    Weekday::Wed,
    Weekday::Thu,
    Weekday::Fri,
    Weekday::Sat,
];

/// Options: Monday..Saturday order, "No classes", and "Use the academic
/// calendar" when the student changed this date. Picking one saves it.
#[component]
pub fn DayOrderSheet(
    date: LocalDate,
    current: DayOrder,
    edited: bool,
    on_save: EventHandler<Option<DayOrder>>,
    on_close: EventHandler<()>,
) -> Element {
    let off = matches!(current, DayOrder::NoClasses(_));
    rsx! {
        Sheet {
            open: true,
            on_close,
            title: "Day order",
            subtitle: short_date_label(date),
            Stack { gap: Space::Sm,
                Text { variant: TextVariant::Caption,
                    "Set it here when the college moves or cancels classes. Only this date changes."
                }
                Card { padded: false,
                    for wd in ORDERS {
                        ListRow {
                            key: "{wd:?}",
                            title: format!("{} order", weekday_name(wd)),
                            selected: current == DayOrder::Follows(wd),
                            onclick: move |_| on_save.call(Some(DayOrder::Follows(wd))),
                        }
                    }
                    ListRow {
                        title: "No classes",
                        subtitle: "Holiday, event or cancelled day",
                        selected: off,
                        onclick: move |_| {
                            on_save.call(Some(DayOrder::NoClasses(NoClassReason::Event(
                                MARKED_NO_CLASSES.into(),
                            ))));
                        },
                    }
                    if edited {
                        ListRow {
                            title: "Use the academic calendar",
                            subtitle: "Undo your change for this date",
                            leading: IconName::Refresh,
                            plain: true,
                            chevron: false,
                            onclick: move |_| on_save.call(None),
                        }
                    }
                }
            }
        }
    }
}
