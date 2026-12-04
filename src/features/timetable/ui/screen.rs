//! Root timetable screen: provides state, picks the body for the current
//! load state and view mode.
//!
//! Out of scope for now (see the mockup): week grid, sheets (lab days, slot
//! editor, reminders, day order, notes) and the top-bar actions.

use dioxus::prelude::*;

use super::day_tabs::DayTabs;
use super::day_view::DayView;
use super::header::TimetableHeader;
use super::now_banner::NowBanner;
use super::states::{StaleBanner, TimetableEmpty, TimetableFailed, TimetableLoading};
use crate::features::auth::use_auth;
use crate::features::timetable::logic::{add_days, weekday_of};
use crate::features::timetable::model::{DaySchedule, LocalDate, ViewMode, Weekday};
use crate::features::timetable::service::{TimetableError, TimetableService};
use crate::features::timetable::state::{
    use_lab_choices, use_now_status, use_timetable_provider, use_timetable_state,
    use_week_schedule, LoadState,
};
use crate::ui::layout::{Screen, TopBar};
use crate::ui::{
    Button, ButtonVariant, Card, CardVariant, EmptyState, IconName, Stack, Text, TextVariant,
};

/// Props wrapper: the handle never changes while the screen is mounted
/// (sign-out remounts the app shell), so equality is trivially true.
#[derive(Clone)]
struct KitProp(sastrakit::Sastrakit);

impl PartialEq for KitProp {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// Timetable tab. Layout: top bar, Day/Week switch, now banner, day tabs,
/// day card, lab-days prompt.
#[component]
pub fn TimetableScreen() -> Element {
    rsx! { TimetableEntry { start: ViewMode::Day } }
}

/// The Friends route: the same screen, opened on the Friends tab.
#[component]
pub fn FriendsScreen() -> Element {
    rsx! { TimetableEntry { start: ViewMode::Friends } }
}

#[component]
fn TimetableEntry(start: ViewMode) -> Element {
    match use_auth().kit() {
        Some(kit) => rsx! {
            TimetableRoot { kit: KitProp(kit), start }
        },
        None => rsx! {
            Screen { header: rsx! { TopBar { title: "Timetable" } },
                TimetableFailed {
                    error: TimetableError::Storage("app storage is not open".into()),
                    on_retry: |_| {},
                }
            }
        },
    }
}

#[component]
fn TimetableRoot(kit: KitProp, start: ViewMode) -> Element {
    let service = use_hook(|| TimetableService::new(kit.0.clone()));
    let state = use_timetable_provider(service.clone());
    use_hook(move || state.set_view(start));
    use_context_provider({
        let service = service.clone();
        || service
    });
    let refreshing = matches!(
        &*state.load.read(),
        LoadState::Ready {
            refreshing: true,
            ..
        }
    );
    // TODO(timetable): week navigation and the menu (lab days, reminders,
    // fix a day order) open sheets, which are not built yet.
    let actions = rsx! {
        Button {
            icon: IconName::Calendar,
            aria_label: "Week navigation",
            variant: ButtonVariant::Ghost,
        }
        Button {
            icon: IconName::Settings,
            aria_label: "Menu",
            variant: ButtonVariant::Ghost,
        }
    };
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Timetable", actions } },
            refreshing,
            on_refresh: move |()| {
                if !refreshing {
                    let service = service.clone();
                    spawn(async move { state.refresh(service).await });
                }
            },
            TimetableBody {}
        }
    }
}

#[component]
fn TimetableBody() -> Element {
    let state = use_timetable_state();
    let service = use_context::<TimetableService>();
    let retry = move |_| {
        let service = service.clone();
        spawn(async move { state.refresh(service).await });
    };
    let load = state.load.read().clone();
    match load {
        LoadState::Loading => rsx! { TimetableLoading {} },
        LoadState::Empty => rsx! {
            TimetableEmpty { on_retry: retry }
        },
        LoadState::Failed(error) => rsx! {
            TimetableFailed { error, on_retry: retry }
        },
        LoadState::Ready {
            data, last_error, ..
        } => rsx! {
            if let Some(error) = last_error {
                StaleBanner { error, fetched_at: data.fetched_at }
            }
            TimetableHeader {
                view: *state.view.read(),
                on_view: move |mode| state.set_view(mode),
            }
            if *state.view.read() == ViewMode::Friends {
                crate::features::friends::FriendsTab {}
            } else {
                DayContent {}
            }
        },
    }
}

fn current_weekday(today: LocalDate, week_start: LocalDate) -> Option<Weekday> {
    // "Today" only marks a tab when the displayed week contains it.
    (0..6)
        .any(|i| add_days(week_start, i) == today)
        .then(|| weekday_of(today))
}

#[component]
fn DayContent() -> Element {
    let state = use_timetable_state();
    let week = use_week_schedule(state);
    let status = use_now_status(state);
    let now = *state.now.read();
    let selected = *state.selected_day.read();
    let day: Option<DaySchedule> = week
        .read()
        .as_ref()
        .and_then(|w| w.days.iter().find(|d| d.weekday == selected).cloned());
    let today_tab = current_weekday(now.date, *state.week_start.read());
    rsx! {
        if let Some(status) = status.read().clone() {
            NowBanner { status, upcoming: None }
        }
        DayTabs {
            selected,
            today: today_tab,
            on_select: move |d| state.select_day(d),
        }
        if let Some(day) = day {
            DayView { day, now }
        }
        // The "Pick your lab days" card returns with the lab-days sheet; a
        // button with nowhere to go would just stay on screen.
    }
}
