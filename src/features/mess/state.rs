//! Reactive mess state, provided app-wide so the home card and the week
//! sheet share one snapshot. Cache-first: first paint never waits on IO.

use dioxus::prelude::*;
use sastrakit_legacy::PortalData;

use super::model::{
    LocalDate, LocalDateTime, MessCardState, MessId, MessInfo, MessMenu, MessPrefs, WeekParity,
};
use super::service::MessService;

/// Fetch lifecycle for the selected mess.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadState {
    Idle,
    Loading,
    Failed(String),
}

/// Signal handles; `Copy`, cheap to pass to components.
#[derive(Clone, Copy)]
pub struct MessState {
    pub menu: Signal<Option<MessMenu>>,
    pub directory: Signal<Vec<MessInfo>>,
    pub prefs: Signal<MessPrefs>,
    pub load: Signal<LoadState>,
    /// IST "now", re-armed by `use_mess_ticker` (not a fixed interval).
    pub now: Signal<LocalDateTime>,
    /// Week sheet open, and which date's week it shows.
    pub sheet: Signal<Option<LocalDate>>,
}

/// Creates and provides the state; loads cache, then refreshes in the
/// background when the mess is known. Call once near the app root.
pub fn use_mess_provider(service: MessService, portal: ReadSignal<PortalData>) -> MessState {
    todo!()
}

/// Reads the provided state from context.
pub fn use_mess() -> MessState {
    todo!()
}

/// Memo of the home card (re-derives on now / menu / prefs / calendar).
pub fn use_mess_card(state: MessState) -> Memo<MessCardState> {
    todo!()
}

/// One timer set to `logic::next_refresh_at`, re-armed after each fire,
/// and an immediate update when the app returns to the foreground.
pub fn use_mess_ticker(state: MessState) {
    todo!()
}

impl MessState {
    /// Revision-checked refresh (pull-to-refresh, app start). Keeps the
    /// cached menu on failure.
    pub fn refresh(&self, force: bool) {
        todo!()
    }

    /// User picks a mess (override); loads its cache, then refreshes.
    pub fn choose_mess(&self, mess: Option<MessId>) {
        todo!()
    }

    /// "The week containing `week_of` is `parity`" (from the week sheet).
    pub fn pin_week(&self, week_of: LocalDate, parity: WeekParity) {
        todo!()
    }

    /// Drop the user pin and fall back to remote / built-in anchors.
    pub fn clear_pin(&self) {
        todo!()
    }

    /// Open the week sheet on the week of `date` (the card's slot date).
    pub fn open_sheet(&self, date: LocalDate) {
        todo!()
    }
}
