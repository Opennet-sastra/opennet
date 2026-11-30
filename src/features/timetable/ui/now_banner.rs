//! "Now / Next" strip at the top: current class with minutes left, or next
//! class with start countdown, or "Done for today" / "No classes".

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Badge, Card};

use crate::features::timetable::model::{NowStatus, UpcomingClass};

/// Compact status card. `upcoming` is the next class on a later day,
/// shown when today is done or has no classes ("Next: Mon 8:45 · DBMS").
#[component]
pub fn NowBanner(status: NowStatus, upcoming: Option<UpcomingClass>) -> Element {
    todo!()
}
