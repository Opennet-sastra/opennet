//! "Now / Next" card: current class with minutes left, or the next class
//! with its start countdown. Hidden when nothing is on today.

use dioxus::prelude::*;

use crate::features::timetable::logic::{format_hm, format_minutes};
use crate::features::timetable::model::{NowStatus, ResolvedSlot, SlotKind, UpcomingClass};
use crate::ui::{Card, CardVariant, Stack, Text, TextVariant};

fn name_of(slot: &ResolvedSlot) -> String {
    match &slot.kind {
        SlotKind::Class(c) => c.course.name.clone(),
        SlotKind::Lunch => "Lunch".into(),
        SlotKind::Free => "Free".into(),
    }
}

/// "Next: OS at 9:45 (LTC-101)".
fn next_line(slot: &ResolvedSlot) -> String {
    let mut s = format!(
        "Next: {} at {}",
        name_of(slot),
        format_hm(slot.period.start)
    );
    if let SlotKind::Class(c) = &slot.kind {
        if let Some(room) = &c.room {
            s.push_str(&format!(" ({room})"));
        }
    }
    s
}

/// Title and optional second line, or `None` when the card should be hidden.
pub fn banner_lines(status: &NowStatus) -> Option<(String, Option<String>)> {
    match status {
        NowStatus::NoClassesToday(_) | NowStatus::UnknownDay => None,
        NowStatus::InSlot {
            current,
            ends_in_min,
            next,
        } => Some((
            format!(
                "In {} · ends in {}",
                name_of(current),
                format_minutes(*ends_in_min)
            ),
            Some(
                next.as_ref()
                    .map_or_else(|| "Last class of the day".to_string(), next_line),
            ),
        )),
        NowStatus::BeforeFirst {
            next,
            starts_in_min,
        }
        | NowStatus::Break {
            next,
            starts_in_min,
        } => Some((
            format!("{} in {}", name_of(next), format_minutes(*starts_in_min)),
            Some(next_line(next)),
        )),
        NowStatus::DoneForDay => Some(("Done for today".into(), None)),
    }
}

/// Compact status card. `upcoming` (a later day's class) is accepted for
/// when today is over; not wired yet.
#[component]
pub fn NowBanner(status: NowStatus, upcoming: Option<UpcomingClass>) -> Element {
    let Some((title, subtitle)) = banner_lines(&status) else {
        return rsx! {};
    };
    rsx! {
        Card { variant: CardVariant::Tinted,
            Stack {
                Text { variant: TextVariant::Heading, "{title}" }
                if let Some(s) = subtitle {
                    Text { variant: TextVariant::Caption, "{s}" }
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
    fn in_class_matches_the_mockup() {
        let status = NowStatus::InSlot {
            current: slot("DBMS", None, 525),
            ends_in_min: 22,
            next: Some(slot("OS", Some("LTC-101"), 9 * 60 + 45)),
        };
        let (title, sub) = banner_lines(&status).unwrap();
        assert_eq!(title, "In DBMS · ends in 22 min");
        assert_eq!(sub.unwrap(), "Next: OS at 9:45 (LTC-101)");
    }

    #[test]
    fn hidden_without_classes() {
        assert!(banner_lines(&NowStatus::UnknownDay).is_none());
        assert!(banner_lines(&NowStatus::DoneForDay).is_some());
    }
}
