//! Cell renderers. Each takes one `ExamRow` and renders text/badges only;
//! row tone (dim / highlight) is applied by the table, not by cells.

use dioxus::prelude::*;

use crate::features::exam_schedule::logic;
use crate::features::exam_schedule::model::{ExamKind, ExamRow};
use crate::ui::{Axis, Badge, Space, Stack, Text, TextVariant, Tone};

use super::columns::ExamColumn;

/// Tone for an exam kind (badge and compact dot).
pub fn kind_tone(kind: ExamKind) -> Tone {
    match kind {
        ExamKind::Cia => Tone::Info,
        ExamKind::EndSem => Tone::Primary,
        ExamKind::Lab => Tone::Warning,
        ExamKind::Other => Tone::Neutral,
    }
}

/// "Hall 3 · Seat 41", or `None` when the portal gave neither.
pub fn venue_text(row: &ExamRow) -> Option<String> {
    match (&row.exam.venue, &row.exam.seat) {
        (Some(v), Some(s)) => Some(format!("{v} \u{b7} Seat {s}")),
        (Some(v), None) => Some(v.clone()),
        (None, Some(s)) => Some(format!("Seat {s}")),
        (None, None) => None,
    }
}

/// Dispatches to the renderer for `col`.
#[component]
pub fn ExamCell(row: ExamRow, col: ExamColumn, compact: bool) -> Element {
    let exam = &row.exam;
    match col {
        ExamColumn::Date => {
            let text = match exam.date {
                None => "TBA".to_string(),
                Some(d) if compact => format!(
                    "{} {:02}",
                    logic::weekday_short(logic::weekday_of(d)),
                    d.day
                ),
                Some(d) => logic::day_month_label(d),
            };
            rsx! { Text { variant: TextVariant::Body, "{text}" } }
        }
        ExamColumn::Day => {
            let text = exam.weekday.map_or("", logic::weekday_short);
            rsx! { Text { variant: TextVariant::Body, muted: true, "{text}" } }
        }
        ExamColumn::Time => {
            let session = logic::session_label(exam.time.session);
            if compact {
                let text = if session.is_empty() {
                    "\u{2014}"
                } else {
                    session
                };
                rsx! { Text { variant: TextVariant::Body, "{text}" } }
            } else {
                let range = logic::time_range_label(&exam.time);
                let range = if range.is_empty() {
                    "\u{2014}".to_string()
                } else {
                    range
                };
                rsx! {
                    Stack { axis: Axis::Horizontal, gap: Space::Xs,
                        Text { variant: TextVariant::Body, "{range}" }
                        if !session.is_empty() && exam.time.start.is_some() {
                            Text { variant: TextVariant::Caption, muted: true, "{session}" }
                        }
                    }
                }
            }
        }
        ExamColumn::Course => {
            let tone = kind_tone(exam.key.kind);
            rsx! {
                Stack { axis: Axis::Horizontal, gap: Space::Sm,
                    if compact {
                        Text { variant: TextVariant::Caption, tone, "\u{25cf}" }
                    }
                    Stack { gap: Space::Xs,
                        Text { variant: TextVariant::Body, truncate: true, "{exam.key.course_code}" }
                        Text { variant: TextVariant::Caption, truncate: true, "{exam.course_name}" }
                    }
                }
            }
        }
        ExamColumn::Kind => rsx! {
            Badge { label: logic::kind_label(exam.key.kind), tone: kind_tone(exam.key.kind) }
        },
        ExamColumn::Venue => {
            let text = venue_text(&row).unwrap_or_default();
            rsx! { Text { variant: TextVariant::Body, muted: true, truncate: true, "{text}" } }
        }
        ExamColumn::Countdown => rsx! { CountdownCell { days_left: row.days_left, compact } },
    }
}

/// Countdown pill: Today = Primary solid, Tomorrow = Warning, <= 7 d = Info, else muted text.
#[component]
pub fn CountdownCell(days_left: Option<i32>, #[props(default)] compact: bool) -> Element {
    let text = if compact {
        logic::countdown_short(days_left)
    } else {
        logic::countdown_label(days_left)
    };
    match days_left {
        Some(0) => rsx! { Badge { label: text, tone: Tone::Primary, solid: true } },
        Some(1) => rsx! { Badge { label: text, tone: Tone::Warning } },
        Some(d) if (2..=7).contains(&d) => rsx! { Badge { label: text, tone: Tone::Info } },
        _ => rsx! { Text { variant: TextVariant::Caption, muted: true, "{text}" } },
    }
}
