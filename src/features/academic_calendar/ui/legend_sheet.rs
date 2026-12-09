//! Colour legend (opened from the info action).

use dioxus::prelude::*;

use super::tone::{category_label, category_tone, day_kind_tone};
use crate::features::academic_calendar::model::{DayKind, EventCategory};
use crate::ui::{Badge, Card, ListRow, Section, Sheet};

const CATEGORIES: [(EventCategory, &str); 5] = [
    (EventCategory::Holiday, "Public and institute holidays"),
    (EventCategory::Fest, "Cultural and technical fests"),
    (EventCategory::Deadline, "Fee and registration last dates"),
    (
        EventCategory::Academic,
        "Reopening, semester start, releases",
    ),
    (EventCategory::Notice, "Anything else worth knowing"),
];

const MARKS: [(&str, &str); 4] = [
    ("Today", "A ring around the date"),
    ("Selected", "The filled date; its details show below"),
    (
        "Wed, Thu…",
        "A small caption on a Saturday that follows another day's timetable",
    ),
    (
        "Dots",
        "Up to three event dots, plus a grey dot when you saved a note",
    ),
];

/// `Sheet` with one `Badge` per category (tone from `tone::category_tone`)
/// plus today ring, selected fill, Saturday swap caption and note dot.
#[component]
pub fn LegendSheet(on_close: EventHandler<()>) -> Element {
    rsx! {
        Sheet { open: true, title: "Legend", on_close,
            Section { title: "Events (dot colours)",
                Card { padded: false,
                    for (category, meaning) in CATEGORIES {
                        ListRow {
                            key: "{category:?}",
                            title: category_label(category),
                            subtitle: meaning,
                            trailing: rsx! {
                                Badge { label: category_label(category), tone: category_tone(category) }
                            },
                        }
                    }
                }
            }
            Section { title: "Day numbers",
                Card { padded: false,
                    ListRow {
                        title: "Holiday",
                        subtitle: "No classes, a published holiday",
                        trailing: rsx! {
                            Badge { label: "Holiday", tone: day_kind_tone(DayKind::Holiday) }
                        },
                    }
                    ListRow {
                        title: "No classes",
                        subtitle: "CIA days, fests, weekends and breaks",
                        trailing: rsx! {
                            Badge { label: "No classes", tone: day_kind_tone(DayKind::NoClasses) }
                        },
                    }
                    ListRow {
                        title: "Classes",
                        subtitle: "Plain number: a regular teaching day",
                    }
                }
            }
            Section { title: "Marks",
                Card { padded: false,
                    for (title, meaning) in MARKS {
                        ListRow { key: "{title}", title, subtitle: meaning }
                    }
                }
            }
        }
    }
}
