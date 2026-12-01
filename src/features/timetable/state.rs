//! Reactive state and actions for the timetable screen (Dioxus signals).
//! Holds no time logic itself: derived values are memos over `logic`.

use dioxus::prelude::*;

use super::model::{
    BellSchedule, CalendarDay, LabChoice, LabDayPreference, LocalDate, LocalDateTime, NowStatus,
    PeriodNo, ReminderSettings, SlotOverrideKind, Timetable, UserEdits, ViewMode, WeekSchedule,
    Weekday,
};
use super::service::{TimetableError, TimetableService};

/// Loading lifecycle of the timetable snapshot.
#[derive(Clone, Debug, PartialEq)]
pub enum LoadState {
    /// First load, nothing cached yet.
    Loading,
    /// Data to show; `refreshing` = a background refresh is in flight.
    Ready {
        data: Timetable,
        refreshing: bool,
        last_error: Option<TimetableError>,
    },
    /// Fetched successfully but the portal has no timetable.
    Empty,
    /// Failed with nothing cached to fall back on.
    Failed(TimetableError),
}

/// Which bottom sheet is open, if any.
#[derive(Clone, Debug, PartialEq)]
pub enum OpenSheet {
    SlotEditor { day: Weekday, period: PeriodNo },
    CourseNote { course_code: String },
    LabDays,
    DayOrder { date: LocalDate },
    Reminders,
}

/// All signals for the feature; provided once via context by the screen.
#[derive(Clone, Copy, PartialEq)]
pub struct TimetableState {
    pub load: Signal<LoadState>,
    pub edits: Signal<UserEdits>,
    pub calendar: Signal<Vec<CalendarDay>>,
    pub view: Signal<ViewMode>,
    pub selected_day: Signal<Weekday>,
    /// Monday of the displayed week.
    pub week_start: Signal<LocalDate>,
    /// Current local time, updated at period boundaries only.
    pub now: Signal<LocalDateTime>,
    pub sheet: Signal<Option<OpenSheet>>,
    pub bell: Signal<BellSchedule>,
}

/// Creates the state, loads cache + edits, kicks off a background refresh,
/// starts the ticker and provides it as context. Call once in the screen.
pub fn use_timetable_provider(service: TimetableService) -> TimetableState {
    todo!()
}

/// Reads the provided state from context (child components).
pub fn use_timetable_state() -> TimetableState {
    todo!()
}

/// Updates `now` at the next period boundary / midnight (one timer, re-armed
/// each fire) and immediately when the app returns to the foreground.
pub fn use_now_ticker(now: Signal<LocalDateTime>, bell: Signal<BellSchedule>) {
    todo!()
}

/// Memo of the resolved week for the displayed `week_start`.
pub fn use_week_schedule(state: TimetableState) -> Memo<Option<WeekSchedule>> {
    todo!()
}

/// Memo of today's now/next status (`None` while nothing is loaded).
pub fn use_now_status(state: TimetableState) -> Memo<Option<NowStatus>> {
    todo!()
}

/// Memo of labs still needing a day choice (drives the setup prompt).
pub fn use_lab_choices(state: TimetableState) -> Memo<Vec<LabChoice>> {
    todo!()
}

// ── Actions ─────────────────────────────────────────────────────────────────

impl TimetableState {
    /// Pull-to-refresh / refresh button. Keeps showing cached data on error.
    pub async fn refresh(self, service: TimetableService) {
        todo!()
    }

    /// Switches day/week view.
    pub fn set_view(mut self, mode: ViewMode) {
        todo!()
    }

    /// Selects a day tab.
    pub fn select_day(mut self, day: Weekday) {
        todo!()
    }

    /// Moves the displayed week by `delta` weeks (0 = back to this week).
    pub fn shift_week(mut self, delta: i32) {
        todo!()
    }

    /// Jumps to today's tab in the current week.
    pub fn jump_to_today(mut self) {
        todo!()
    }

    /// Sets/clears a weekly override for one slot; persists edits.
    pub fn set_slot_override(
        mut self,
        service: &TimetableService,
        day: Weekday,
        period: PeriodNo,
        kind: Option<SlotOverrideKind>,
    ) {
        todo!()
    }

    /// Saves lab day preferences; persists edits and reschedules reminders.
    pub fn set_lab_days(mut self, service: &TimetableService, prefs: Vec<LabDayPreference>) {
        todo!()
    }

    /// Sets/clears a per-date day order correction.
    pub fn set_day_order(
        mut self,
        service: &TimetableService,
        date: LocalDate,
        order: Option<super::model::DayOrder>,
    ) {
        todo!()
    }

    /// Sets/clears the note for a course (sanitised in logic).
    pub fn set_course_note(
        mut self,
        service: &TimetableService,
        course_code: String,
        note: String,
    ) {
        todo!()
    }

    /// Updates reminder settings and re-plans notifications.
    pub fn set_reminders(mut self, service: &TimetableService, settings: ReminderSettings) {
        todo!()
    }

    /// Opens/closes a sheet.
    pub fn open_sheet(mut self, sheet: Option<OpenSheet>) {
        todo!()
    }
}
