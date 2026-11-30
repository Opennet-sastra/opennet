//! Programme (calendar track) picker.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Icon, ListRow, Section, Sheet};

use crate::features::academic_calendar::model::{CalendarTrack, TrackId};

/// `Sheet` listing tracks grouped by campus, then `audience` (`Section`
/// per group, `ListRow` per track, check icon on the selected one).
/// Not dismissible when `selected` is `None` (first run).
#[component]
pub fn TrackSheet(
    tracks: Vec<CalendarTrack>,
    selected: Option<TrackId>,
    on_pick: EventHandler<TrackId>,
    on_close: EventHandler<()>,
) -> Element {
    todo!()
}
