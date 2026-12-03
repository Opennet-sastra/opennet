//! Compact "Today" card for the home screen: today's classes.

use dioxus::prelude::*;

use super::day_view::DayList;
use crate::features::auth::use_auth;
use crate::features::timetable::logic::today_schedule;
use crate::features::timetable::service::TimetableService;
use crate::features::timetable::state::{use_timetable_provider, LoadState};
use crate::ui::{Card, Stack, Text, TextVariant};

/// Self-contained card: builds its own timetable state (cache first). Hidden
/// when signed out, still loading, or nothing is scheduled today; tap
/// calls `on_open` (the host navigates to the Timetable tab).
#[component]
pub fn TodayCard(on_open: EventHandler<()>) -> Element {
    // The guard lives here and the hooks in `TodayBody`, so a handle that
    // comes and goes never changes the order hooks run in.
    match use_auth().kit() {
        Some(kit) => rsx! {
            TodayBody { kit: KitProp(kit), on_open }
        },
        None => rsx! {},
    }
}

/// Props wrapper: equality is trivially true; an account switch remounts
/// everything under the router anyway.
#[derive(Clone)]
struct KitProp(sastrakit::Sastrakit);

impl PartialEq for KitProp {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

#[component]
fn TodayBody(kit: KitProp, on_open: EventHandler<()>) -> Element {
    let service = use_hook(|| TimetableService::new(kit.0.clone()));
    let state = use_timetable_provider(service);
    let load = state.load.read();
    let LoadState::Ready { data, .. } = &*load else {
        return rsx! {};
    };
    let now = *state.now.read();
    let today = today_schedule(
        &state.bell.read(),
        data,
        &state.edits.read(),
        &state.calendar.read(),
        now.date,
    );
    if today.slots.is_empty() {
        return rsx! {};
    }
    rsx! {
        Card { padded: false, onclick: move |_| on_open.call(()),
            Stack {
                div { class: "ui-card--padded",
                    Text { variant: TextVariant::Heading, "Today" }
                }
                DayList { day: today, now, classes_only: true }
            }
        }
    }
}
