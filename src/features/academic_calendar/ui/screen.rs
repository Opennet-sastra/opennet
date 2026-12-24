//! Root calendar screen (route: Home quick link / More → Academic calendar).

use dioxus::prelude::*;

use super::agenda_list::AgendaList;
use super::day_detail::DayDetail;
use super::filter_tabs::FilterTabs;
use super::header::CalendarHeader;
use super::legend_sheet::LegendSheet;
use super::month_grid::MonthGridView;
use super::month_nav::MonthNav;
use super::note_sheet::NoteSheet;
use super::search_sheet::SearchSheet;
use super::states::{CalendarFailed, CalendarLoading, NeedsTrack, StaleBanner};
use super::track_sheet::TrackSheet;
use super::CSS;
use crate::features::academic_calendar::logic::{
    agenda, day_entry, events_on, month_grid, nearest_month_with_data, search,
};
use crate::features::academic_calendar::service::CalendarService;
use crate::features::academic_calendar::state::{
    use_calendar_provider_with, use_calendar_view, BodyMode, CalendarState, CalendarView,
    LoadState, OpenSheet,
};
use crate::features::timetable::service::local_now;
use crate::ui::{ActionMenu, IconName, MenuItem, Screen};

/// Layout: `Screen { header: CalendarHeader, on_refresh }` then, per
/// `LoadState`: picker prompt / skeleton / failed, or MonthNav +
/// (MonthGrid + DayDetail | FilterTabs + AgendaList). Sheets on top.
#[component]
pub fn AcademicCalendarScreen() -> Element {
    // The shell does not provide the calendar yet, so the screen does; the
    // saved calendar and notes load from disk, then a revision check runs.
    let state = use_calendar_provider_with(CalendarService::new());
    let today = local_now().date;
    let view = use_calendar_view(state, today);
    use_context_provider(|| view);

    let mut cursor = view.cursor;
    let mut sheet = view.sheet;

    // Another programme (or the first load) finished: show its nearest month.
    let track_id = use_memo(move || state.calendar.read().as_ref().map(|c| c.track.id.clone()));
    use_effect(move || {
        if track_id().is_some() {
            if let Some(cal) = state.calendar.peek().as_ref() {
                cursor.set(nearest_month_with_data(cal, today));
            }
        }
    });
    // First run: the picker opens by itself.
    use_effect(move || {
        if matches!(*state.load.read(), LoadState::NeedsTrack) {
            sheet.set(Some(OpenSheet::TrackPicker));
            state.load_tracks();
        }
    });

    let load = state.load.read().clone();
    let refreshing = matches!(
        load,
        LoadState::Ready {
            refreshing: true,
            ..
        }
    );
    let track_label = state
        .calendar
        .read()
        .as_ref()
        .map(|c| c.track.label.clone());
    let open_picker = move |()| {
        if state.tracks.peek().is_empty() {
            state.load_tracks();
        }
        sheet.set(Some(OpenSheet::TrackPicker));
    };

    let header = rsx! {
        CalendarHeader {
            track_label,
            refreshing,
            on_search: move |()| sheet.set(Some(OpenSheet::Search)),
            on_menu: move |()| sheet.set(Some(OpenSheet::Menu)),
        }
    };

    rsx! {
        style { "{CSS}" }
        Screen {
            header,
            refreshing,
            on_refresh: move |()| state.refresh(true),
            match load {
                LoadState::NeedsTrack => rsx! {
                    NeedsTrack { on_pick: open_picker }
                },
                LoadState::Loading => rsx! {
                    CalendarLoading {}
                },
                LoadState::Failed(error) => rsx! {
                    CalendarFailed { error, on_retry: move |()| state.refresh(false) }
                },
                LoadState::Ready { last_error, .. } => rsx! {
                    if let (Some(error), Some(fetched_at)) = (
                        last_error,
                        state.calendar.read().as_ref().map(|c| c.fetched_at),
                    ) {
                        StaleBanner { error, fetched_at }
                    }
                    CalendarBody { state, view, today: today }
                },
            }
            ActiveSheet {}
        }
    }
}

/// Month nav plus the month or agenda body for the loaded calendar.
#[component]
fn CalendarBody(
    state: CalendarState,
    view: CalendarView,
    today: crate::features::academic_calendar::model::LocalDate,
) -> Element {
    let calendar = state.calendar.read();
    let Some(cal) = calendar.as_ref() else {
        return rsx! {};
    };
    let cursor = *view.cursor.read();
    let selected = *view.selected.read();
    let mode = *view.mode.read();
    let filter = *view.filter.read();
    let notes = state.notes.read();
    let mut mode_signal = view.mode;
    let mut filter_signal = view.filter;
    let mut sheet = view.sheet;

    rsx! {
        MonthNav {
            cursor,
            mode,
            on_shift: move |delta| view.shift_month(delta),
            on_today: move |()| {
                view.go_to_today(today);
                mode_signal.set(BodyMode::Month);
            },
            on_mode: move |m| mode_signal.set(m),
        }
        match mode {
            BodyMode::Month => rsx! {
                MonthGridView {
                    grid: month_grid(Some(cal), &notes, cursor, today, selected),
                    on_select: move |date| view.select(date),
                    on_swipe: move |delta| view.shift_month(delta),
                }
                DayDetail {
                    date: selected,
                    entry: day_entry(cal, selected).cloned(),
                    events: events_on(cal, selected).into_iter().cloned().collect::<Vec<_>>(),
                    note: notes.get(&selected).cloned(),
                    on_edit_note: move |date| sheet.set(Some(OpenSheet::Note { date })),
                }
            },
            BodyMode::Agenda => rsx! {
                FilterTabs { selected: filter, on_change: move |f| filter_signal.set(f) }
                AgendaList {
                    items: agenda(cal, cursor, filter, today),
                    on_open: move |date| {
                        view.select(date);
                        mode_signal.set(BodyMode::Month);
                    },
                }
            },
        }
    }
}

/// Renders whichever sheet `view.sheet` holds (or nothing).
#[component]
fn ActiveSheet() -> Element {
    let state = use_context::<CalendarState>();
    let view = use_context::<CalendarView>();
    let today = local_now().date;
    let mut query = use_signal(String::new);
    let mut sheet = view.sheet;
    let mut mode = view.mode;
    let mut close = move || {
        query.set(String::new());
        sheet.set(None);
    };

    let open = view.sheet.read().clone();
    match open {
        None => rsx! {},
        Some(OpenSheet::Menu) => rsx! {
            ActionMenu {
                open: true,
                on_close: move |()| sheet.set(None),
                title: "More options",
                items: vec![
                    MenuItem::new("track", "Choose programme", IconName::Book),
                    MenuItem::new("legend", "What the colours mean", IconName::Info),
                ],
                onselect: move |key| sheet.set(Some(if key == "track" { OpenSheet::TrackPicker } else { OpenSheet::Legend })),
            }
        },
        Some(OpenSheet::TrackPicker) => rsx! {
            TrackSheet {
                tracks: state.tracks.read().clone(),
                selected: state.selected.read().clone(),
                failed: *state.tracks_failed.read(),
                on_retry: move |()| state.load_tracks(),
                on_pick: move |id| {
                    state.select_track(id);
                    sheet.set(None);
                },
                on_close: move |()| sheet.set(None),
            }
        },
        Some(OpenSheet::Search) => {
            let results = state
                .calendar
                .read()
                .as_ref()
                .map(|cal| search(cal, &query.read(), today))
                .unwrap_or_default();
            rsx! {
                SearchSheet {
                    query: query(),
                    results,
                    on_query: move |q| query.set(q),
                    on_pick: move |date| {
                        view.select(date);
                        mode.set(BodyMode::Month);
                        close();
                    },
                    on_close: move |()| close(),
                }
            }
        }
        Some(OpenSheet::Note { date }) => rsx! {
            NoteSheet {
                key: "{date.year}-{date.month}-{date.day}",
                date,
                initial: state.notes.read().get(&date).cloned(),
                on_save: move |(date, text)| {
                    state.set_note(date, text);
                    sheet.set(None);
                },
                on_close: move |()| sheet.set(None),
            }
        },
        Some(OpenSheet::Legend) => rsx! {
            LegendSheet { on_close: move |()| sheet.set(None) }
        },
    }
}
