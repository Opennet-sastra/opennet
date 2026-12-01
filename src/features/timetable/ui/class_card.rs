//! Card for a class slot: name, time, room, faculty, lab tag, note chip.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Badge, Card};

use crate::features::timetable::model::{ClassInfo, PeriodSlot};

/// Class card. Colour from `info.color_index`; "Now" badge when `is_now`;
/// "Edited" badge when source is a user override; note chip ("Add cabin"
/// placeholder for own timetable only, hidden when `read_only`).
#[component]
pub fn ClassCard(
    period: PeriodSlot,
    info: ClassInfo,
    is_now: bool,
    read_only: bool,
    on_edit_note: EventHandler<String>,
    on_edit_slot: EventHandler<()>,
) -> Element {
    todo!()
}
