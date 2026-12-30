//! The leading card: the last check-in or record, then hostel, room and mess.

use dioxus::prelude::*;

use crate::features::attendance::hostel::logic::{
    check_in_text, day_label, format_time_12h, record_label,
};
use crate::features::attendance::hostel::model::{HostelDetails, HostelLogEntry};
use crate::features::attendance::model::LocalDate;
use crate::features::timetable::logic::title_case;
use crate::ui::primitives::{Card, CardVariant, Stack, Text, TextVariant};
use crate::ui::theme::Space;

/// "Kaveri Hostel · Room 204".
fn place(details: &HostelDetails) -> Option<String> {
    let name = details.hostel_name.as_deref().map(title_case);
    let room = details.room_no.as_ref().map(|r| format!("Room {r}"));
    let parts: Vec<String> = name.into_iter().chain(room).collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// "Mess: North Mess · allotted 12 Jul 2026".
fn extras(details: &HostelDetails) -> Option<String> {
    let mess = details
        .mess_name
        .as_deref()
        .map(|m| format!("Mess: {}", title_case(m)));
    let on = details
        .allocated_on
        .map(|d| format!("allotted {}", d.format("%d %b %Y")));
    let parts: Vec<String> = mess.into_iter().chain(on).collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// With a check-in: when it was and what the portal recorded, then the
/// hostel. Without one, the hostel and room lead.
#[component]
pub fn HostelHeader(
    details: Option<HostelDetails>,
    latest: Option<HostelLogEntry>,
    today: LocalDate,
) -> Element {
    let place = details.as_ref().and_then(place);
    let extras = details.as_ref().and_then(extras);
    if latest.is_none() && place.is_none() && extras.is_none() {
        return rsx! {};
    }
    rsx! {
        Card { variant: CardVariant::Main,
            Stack { gap: Space::Xs,
                if let Some(e) = &latest {
                    Text { variant: TextVariant::Caption, "{record_label(e.status)} · {day_label(e.date, today)}" }
                    Text { variant: TextVariant::Headline, "{check_in_text(e)}" }
                    if !e.log_time.is_empty() {
                        Text { variant: TextVariant::Body, "{format_time_12h(&e.log_time)}" }
                    }
                    if let Some(p) = &place {
                        Text { variant: TextVariant::Body, "{p}" }
                    }
                } else if let Some(p) = &place {
                    Text { variant: TextVariant::Headline, "{p}" }
                }
                if let Some(x) = extras {
                    Text { variant: TextVariant::Caption, "{x}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hostel_lines_leave_out_what_is_missing() {
        let mut d = HostelDetails {
            hostel_name: Some("KAVERI HOSTEL".into()),
            room_no: Some("204".into()),
            mess_name: Some("NORTH MESS".into()),
            allocated_on: None,
        };
        assert_eq!(place(&d).as_deref(), Some("Kaveri Hostel · Room 204"));
        assert_eq!(extras(&d).as_deref(), Some("Mess: North Mess"));
        d.hostel_name = None;
        d.mess_name = None;
        assert_eq!(place(&d).as_deref(), Some("Room 204"));
        assert_eq!(extras(&d), None);
        d.room_no = None;
        assert_eq!(place(&d), None);
    }
}
