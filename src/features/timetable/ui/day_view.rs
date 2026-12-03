//! One day's slots: class, free and lunch rows in a card.

use dioxus::prelude::*;

use super::states::NoClassesDay;
use crate::features::timetable::logic::{day_rows, format_range, DayRow, RowKind};
use crate::features::timetable::model::{DaySchedule, LocalDateTime};
use crate::ui::{Card, ListRow, Tone};

/// Title, subtitle and trailing label of a row.
fn row_text(row: &DayRow, is_now: bool) -> (String, String, Option<String>) {
    let range = format_range(row.start, row.end);
    match &row.kind {
        RowKind::Class {
            name,
            room,
            faculty,
            note,
            is_lab,
        } => {
            let mut parts = vec![range];
            parts.extend(room.clone());
            parts.extend(faculty.clone());
            parts.extend(note.as_ref().map(|n| format!("note: {n}")));
            let value = if is_now {
                Some("Now".to_string())
            } else {
                is_lab.then(|| "Lab".to_string())
            };
            (name.clone(), parts.join(" · "), value)
        }
        RowKind::Free => ("Free".into(), range, None),
        RowKind::Lunch => ("Lunch".into(), range, None),
    }
}

/// The rows of `day` as list rows. `classes_only` hides free and lunch rows.
#[component]
pub fn DayList(
    day: DaySchedule,
    now: LocalDateTime,
    #[props(default)] classes_only: bool,
) -> Element {
    let rows: Vec<DayRow> = day_rows(&day)
        .into_iter()
        .filter(|r| !classes_only || r.is_class())
        .collect();
    rsx! {
        for row in rows {
            {
                let is_now = now.date == day.date && row.contains(now.time);
                let (title, subtitle, value) = row_text(&row, is_now);
                let initial = title.chars().next().map(|c| c.to_uppercase().to_string());
                rsx! {
                    ListRow {
                        key: "{row.from.0}",
                        initial,
                        title,
                        subtitle,
                        value,
                        status_tone: if is_now { Some(Tone::Primary) } else { None },
                    }
                }
            }
        }
    }
}

/// Day card. An empty day explains why (`NoClassesDay`).
#[component]
pub fn DayView(day: DaySchedule, now: LocalDateTime) -> Element {
    if day.slots.is_empty() {
        return rsx! {
            NoClassesDay { order: day.order.clone() }
        };
    }
    rsx! {
        Card { padded: false,
            DayList { day, now }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::timetable::model::{ClockTime, PeriodNo};

    #[test]
    fn row_text_matches_the_mockup() {
        let row = DayRow {
            kind: RowKind::Class {
                name: "DBMS".into(),
                room: Some("LTC-204".into()),
                faculty: Some("Faculty A".into()),
                note: None,
                is_lab: false,
            },
            from: PeriodNo(1),
            to: PeriodNo(1),
            start: ClockTime(525),
            end: ClockTime(575),
        };
        let (t, s, v) = row_text(&row, true);
        assert_eq!(t, "DBMS");
        assert_eq!(s, "8:45–9:35 · LTC-204 · Faculty A");
        assert_eq!(v.as_deref(), Some("Now"));
        assert_eq!(row_text(&row, false).2, None);
    }

    #[test]
    fn lab_and_note() {
        let row = DayRow {
            kind: RowKind::Class {
                name: "Networks Lab".into(),
                room: Some("Lab 2".into()),
                faculty: None,
                note: Some("bring record".into()),
                is_lab: true,
            },
            from: PeriodNo(5),
            to: PeriodNo(6),
            start: ClockTime(780),
            end: ClockTime(900),
        };
        let (_, s, v) = row_text(&row, false);
        assert_eq!(s, "1:00–3:00 · Lab 2 · note: bring record");
        assert_eq!(v.as_deref(), Some("Lab"));
    }
}
