//! Hostel details card (crate::ui::Card + ListRow).

use dioxus::prelude::*;

use crate::features::attendance::hostel::model::HostelDetails;
use crate::ui::primitives::{Card, CardVariant, Stack, Text, TextVariant};
use crate::ui::theme::Space;

/// Shows hostel name, room, allocation date, mess.
#[component]
pub fn HostelDetailsHeader(details: HostelDetails) -> Element {
    let name = details
        .hostel_name
        .clone()
        .unwrap_or_else(|| "Hostel".to_string());
    let heading = match &details.room_no {
        Some(room) => format!("{name} · Room {room}"),
        None => name,
    };
    let mut parts: Vec<String> = Vec::new();
    if let Some(mess) = &details.mess_name {
        parts.push(format!("Mess: {mess}"));
    }
    if let Some(on) = details.allocated_on {
        parts.push(format!("allotted {}", on.format("%d %b %Y")));
    }
    let sub = parts.join(" · ");
    rsx! {
        Card { variant: CardVariant::Tinted,
            Stack { gap: Space::Xs,
                Text { variant: TextVariant::Heading, "{heading}" }
                if !sub.is_empty() {
                    Text { variant: TextVariant::Caption, "{sub}" }
                }
            }
        }
    }
}
