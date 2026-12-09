//! Home widget: what's next on the calendar.

use dioxus::prelude::*;

use crate::features::academic_calendar::logic::format::{distance_label, range_label};
use crate::features::academic_calendar::logic::upcoming_summary;
use crate::features::academic_calendar::model::{AcademicCalendar, AgendaItem};
use crate::features::academic_calendar::service::{prefs, CalendarService};
use crate::features::academic_calendar::state::CalendarState;
use crate::features::timetable::service::local_now;
use crate::ui::layout::Route;
use crate::ui::{Card, IconName, ListRow, Section};

/// The saved calendar straight from disk, for when no screen has provided
/// the app-wide state (the home tab).
fn saved_calendar() -> Option<AcademicCalendar> {
    CalendarService::new()
        .ok()?
        .cached(&prefs::load_selected()?)
}

fn event_row(item: &AgendaItem, icon: IconName) -> Element {
    rsx! {
        ListRow {
            key: "{item.event.id.0}",
            title: item.event.title.clone(),
            subtitle: range_label(item.event.starts_on, item.event.ends_on),
            value: distance_label(item),
            leading: icon,
        }
    }
}

/// Reads `use_calendar()` + today, renders `logic::upcoming_summary`:
/// next holiday, "N working days left", up to 3 events.
/// Tap opens the calendar screen. Renders nothing without a calendar.
#[component]
pub fn UpcomingCard() -> Element {
    let state = try_use_context::<CalendarState>();
    let fallback = use_hook(|| {
        if state.is_none() {
            saved_calendar()
        } else {
            None
        }
    });
    let calendar = match state {
        Some(s) => s.calendar.read().clone(),
        None => fallback,
    };
    let Some(cal) = calendar else {
        return rsx! {};
    };
    let summary = upcoming_summary(&cal, local_now().date, 3);
    let holiday_id = summary.next_holiday.as_ref().map(|i| i.event.id);
    rsx! {
        Section { title: "Academic calendar",
            Card {
                padded: false,
                onclick: move |_| {
                    navigator().push(Route::Calendar {});
                },
                if let Some(holiday) = &summary.next_holiday {
                    {event_row(holiday, IconName::Calendar)}
                }
                if let Some(days) = summary.working_days_left {
                    ListRow {
                        title: "{days} working days left",
                        subtitle: "This semester",
                        leading: IconName::Clock,
                    }
                }
                for item in summary.next.iter().filter(|i| Some(i.event.id) != holiday_id) {
                    {event_row(item, IconName::Bell)}
                }
            }
        }
    }
}
