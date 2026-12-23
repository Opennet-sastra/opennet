//! "Now / Next" card: current class with minutes left, or the next class
//! with its start countdown. Hidden when nothing is on today.

use dioxus::prelude::*;

use crate::features::timetable::logic::{format_hm, format_minutes};
use crate::features::timetable::model::{NowStatus, ResolvedSlot, SlotKind};
use crate::ui::{Card, CardVariant, Space, Stack, Text, TextVariant};

fn name_of(slot: &ResolvedSlot) -> String {
    match &slot.kind {
        SlotKind::Class(c) => c.course.name.clone(),
        SlotKind::Lunch => "Lunch".into(),
        SlotKind::Free => "Free".into(),
    }
}

fn room_of(slot: &ResolvedSlot) -> Option<&str> {
    match &slot.kind {
        SlotKind::Class(c) => c.room.as_deref(),
        _ => None,
    }
}

/// "Next: OS at 9:45 (LTC-101)".
fn next_line(slot: &ResolvedSlot) -> String {
    let room = room_of(slot).map_or_else(String::new, |r| format!(" ({r})"));
    format!(
        "Next: {} at {}{room}",
        name_of(slot),
        format_hm(slot.period.start)
    )
}

/// What the card says: when, which class, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NowText {
    /// "Now · ends in 22 min", "Next class · in 25 min".
    pub when: Option<String>,
    pub title: String,
    pub details: Vec<String>,
}

/// The card's text, or `None` when there is nothing to say about today.
pub fn now_text(status: &NowStatus) -> Option<NowText> {
    match status {
        NowStatus::NoClassesToday(_) | NowStatus::UnknownDay => None,
        NowStatus::InSlot {
            current,
            ends_in_min,
            next,
        } => {
            let mut details: Vec<String> =
                room_of(current).map(str::to_string).into_iter().collect();
            details.push(
                next.as_ref()
                    .map_or_else(|| "Last class of the day".to_string(), next_line),
            );
            Some(NowText {
                when: Some(format!("Now · ends in {}", format_minutes(*ends_in_min))),
                title: name_of(current),
                details,
            })
        }
        NowStatus::BeforeFirst {
            next,
            starts_in_min,
        }
        | NowStatus::Break {
            next,
            starts_in_min,
        } => {
            let mut line = format_hm(next.period.start);
            if let Some(room) = room_of(next) {
                line = format!("{line} · {room}");
            }
            Some(NowText {
                when: Some(format!(
                    "Next class · in {}",
                    format_minutes(*starts_in_min)
                )),
                title: name_of(next),
                details: vec![line],
            })
        }
        NowStatus::DoneForDay => Some(NowText {
            when: None,
            title: "Done for today".into(),
            details: Vec::new(),
        }),
    }
}

/// The current or next class on the Timetable tab.
#[component]
pub fn NowBanner(status: NowStatus) -> Element {
    match now_text(&status) {
        Some(text) => rsx! { NowCard { text } },
        None => rsx! {},
    }
}

/// `text` as the screen's main card. Without a `when` there is nothing to
/// lead with (classes are over), so it is an ordinary card.
#[component]
pub fn NowCard(text: NowText, onclick: Option<EventHandler<MouseEvent>>) -> Element {
    let Some(when) = text.when else {
        return rsx! {
            Card { onclick,
                Text { variant: TextVariant::Heading, "{text.title}" }
            }
        };
    };
    rsx! {
        Card { variant: CardVariant::Main, onclick,
            Stack { gap: Space::Xs,
                Text { variant: TextVariant::Caption, "{when}" }
                // Course names are long: a step below the screen's own title.
                span { class: "ui-text ui-text--title", style: "font-size:var(--fs-title)", "{text.title}" }
                for line in text.details {
                    Text { key: "{line}", variant: TextVariant::Body, "{line}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::timetable::model::{
        ClassInfo, ClockTime, Course, PeriodNo, PeriodSlot, SlotSource,
    };

    fn slot(name: &str, room: Option<&str>, start: u16) -> ResolvedSlot {
        ResolvedSlot {
            period: PeriodSlot {
                no: PeriodNo(2),
                start: ClockTime(start),
                end: ClockTime(start + 60),
            },
            kind: SlotKind::Class(ClassInfo {
                course: Course {
                    name: name.into(),
                    ..Course::default()
                },
                room: room.map(Into::into),
                faculty: None,
                is_lab: false,
                note: None,
                color_index: 0,
                source: SlotSource::Portal,
            }),
        }
    }

    #[test]
    fn a_running_class_leads_with_its_name() {
        let mut status = NowStatus::InSlot {
            current: slot("DBMS", Some("LTC-204"), 525),
            ends_in_min: 22,
            next: Some(slot("OS", Some("LTC-101"), 9 * 60 + 45)),
        };
        let text = now_text(&status).unwrap();
        assert_eq!(text.when.as_deref(), Some("Now · ends in 22 min"));
        assert_eq!(text.title, "DBMS");
        assert_eq!(text.details, ["LTC-204", "Next: OS at 9:45 (LTC-101)"]);
        if let NowStatus::InSlot { next, .. } = &mut status {
            *next = None;
        }
        assert_eq!(
            now_text(&status).unwrap().details,
            ["LTC-204", "Last class of the day"]
        );
    }

    #[test]
    fn the_next_class_is_named_once() {
        let text = now_text(&NowStatus::Break {
            next: slot("OS", Some("LTC-101"), 9 * 60 + 45),
            starts_in_min: 25,
        })
        .unwrap();
        assert_eq!(text.when.as_deref(), Some("Next class · in 25 min"));
        assert_eq!(text.title, "OS");
        assert_eq!(text.details, ["9:45 · LTC-101"]);
    }

    #[test]
    fn hidden_without_classes() {
        assert!(now_text(&NowStatus::UnknownDay).is_none());
        let done = now_text(&NowStatus::DoneForDay).unwrap();
        assert_eq!((done.when, done.title.as_str()), (None, "Done for today"));
    }
}
