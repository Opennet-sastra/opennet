//! Reactive state. `CalendarState` is provided once, app-wide (AppShell), so
//! timetable / attendance / home read the same snapshot without opening the
//! calendar screen. Screen-only UI state lives in `CalendarView`.

use dioxus::prelude::*;

use super::model::{
    AcademicCalendar, CalendarFilter, CalendarTrack, DateNotes, LocalDate, MonthCursor, TrackId,
};
use super::service::{CalendarError, CalendarService};

/// Loading lifecycle of the selected track's calendar.
#[derive(Clone, Debug, PartialEq)]
pub enum LoadState {
    /// No track chosen yet; the screen shows the picker.
    NeedsTrack,
    /// First load, nothing cached.
    Loading,
    /// Data to show; `refreshing` = background refresh in flight.
    Ready {
        refreshing: bool,
        last_error: Option<CalendarError>,
    },
    /// Failed with nothing cached.
    Failed(CalendarError),
}

/// App-wide calendar data. `calendar` is what consumers read.
#[derive(Clone, Copy, PartialEq)]
pub struct CalendarState {
    pub load: Signal<LoadState>,
    pub calendar: Signal<Option<AcademicCalendar>>,
    pub tracks: Signal<Vec<CalendarTrack>>,
    pub notes: Signal<DateNotes>,
}

/// Body mode of the calendar screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BodyMode {
    #[default]
    Month,
    Agenda,
}

/// Which sheet is open on the calendar screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenSheet {
    TrackPicker,
    Search,
    Note { date: LocalDate },
    Legend,
}

/// Screen-local view state (provided by the screen).
#[derive(Clone, Copy, PartialEq)]
pub struct CalendarView {
    pub cursor: Signal<MonthCursor>,
    pub selected: Signal<LocalDate>,
    pub filter: Signal<CalendarFilter>,
    pub mode: Signal<BodyMode>,
    pub sheet: Signal<Option<OpenSheet>>,
}

/// Creates the app-wide state: loads prefs, cache and notes synchronously,
/// then refreshes in the background (revision check) and registers a
/// refresher with `use_refresh` (foreground / pull-to-refresh).
pub fn use_calendar_provider(service: CalendarService) -> CalendarState {
    todo!()
}

/// Reads the app-wide state (any feature).
pub fn use_calendar() -> CalendarState {
    todo!()
}

/// Creates the screen's view state; initial month from
/// `logic::nearest_month_with_data`, selected = today.
pub fn use_calendar_view(state: CalendarState, today: LocalDate) -> CalendarView {
    todo!()
}

impl CalendarState {
    /// Background refresh; `force` skips the revision check (pull-to-refresh).
    pub fn refresh(&self, force: bool) {
        todo!()
    }

    /// Switches track: saves the pref, shows its cache (or Loading), refreshes.
    pub fn select_track(&self, track: TrackId) {
        todo!()
    }

    /// Saves (or, when blank after trim, deletes) the note for `date`.
    pub fn set_note(&self, date: LocalDate, text: String) {
        todo!()
    }
}

impl CalendarView {
    /// Moves the displayed month by `delta` (buttons and horizontal swipe).
    pub fn shift_month(&self, delta: i32) {
        todo!()
    }

    /// Jumps cursor and selection to today.
    pub fn go_to_today(&self, today: LocalDate) {
        todo!()
    }

    /// Selects a date; moves the cursor if it is in another month.
    pub fn select(&self, date: LocalDate) {
        todo!()
    }
}
