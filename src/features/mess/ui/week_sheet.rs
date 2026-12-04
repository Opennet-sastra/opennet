//! Full-week view: bottom sheet with a Mon..Sun day picker (option A in
//! the doc). Opened from the home card; never a screen of its own.

use dioxus::prelude::*;

use super::meal_items::MealItems;
use crate::features::mess::logic::{
    current_or_next, day_menu, format_window, parity_on, uses_holiday_timing, week_dates,
    windows_for,
};
use crate::features::mess::model::{
    AnchorSource, DayMenu, LocalDate, MealPhase, MealTimings, WeekParity,
};
use crate::features::mess::state::use_mess;
use crate::features::timetable::logic::{add_days, weekday_of, weekday_short};
use crate::ui::theme::Space;
use crate::ui::{
    Align, Axis, Badge, Button, ButtonVariant, Card, IconName, Sheet, Stack, TabItem, Tabs,
    TabsVariant, Text, TextVariant, Tone,
};

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn short(d: LocalDate) -> String {
    let month = MONTHS
        .get(usize::from(d.month.saturating_sub(1)))
        .copied()
        .unwrap_or("");
    format!("{} {month}", d.day)
}

fn key(d: LocalDate) -> String {
    format!("{:04}-{:02}-{:02}", d.year, d.month, d.day)
}

/// Reads `use_mess()`; open while `state.sheet` is `Some(date)`.
#[component]
pub fn MessWeekSheet() -> Element {
    let state = use_mess();
    let Some(opened) = *state.sheet.read() else {
        return rsx! {};
    };
    rsx! { WeekSheetBody { key: "{key(opened)}", opened } }
}

#[component]
fn WeekSheetBody(opened: LocalDate) -> Element {
    let mut state = use_mess();
    let mut shown = use_signal(|| opened);
    let date = shown();
    let menu = state.menu.read().clone();
    let prefs = state.prefs.read().clone();
    let today = state.now.read().date;
    let name = state
        .chosen()
        .map(|id| state.mess_name(&id))
        .unwrap_or_default();
    let Some(menu) = menu else {
        return rsx! {};
    };
    let anchors = menu.anchors.clone();
    let (parity, source) = parity_on(date, prefs.pin.as_ref(), anchors.as_ref());
    let days = week_dates(date);
    let tabs: Vec<TabItem> = days
        .iter()
        .map(|d| TabItem {
            key: key(*d),
            label: format!("{} {}", weekday_short(weekday_of(*d)), d.day),
        })
        .collect();
    let day = day_menu(&menu, parity, weekday_of(date)).cloned();
    let subtitle = format!("Week of {} · {}", short(days[0]), parity.label());
    rsx! {
        Sheet {
            open: true,
            on_close: move |()| state.sheet.set(None),
            title: format!("Mess menu · {name}"),
            Stack { gap: Space::Md,
                Stack { axis: Axis::Horizontal, align: Align::Between, gap: Space::Sm,
                    Button {
                        icon: IconName::Back,
                        aria_label: "Previous week",
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| shown.set(add_days(date, -7)),
                    }
                    Text { variant: TextVariant::Body, "{subtitle}" }
                    Button {
                        icon: IconName::ChevronRight,
                        aria_label: "Next week",
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| shown.set(add_days(date, 7)),
                    }
                }
                Tabs {
                    items: tabs,
                    selected: key(date),
                    variant: TabsVariant::Pill,
                    onchange: move |k: String| {
                        if let Some(d) = days.iter().find(|d| key(**d) == k) {
                            shown.set(*d);
                        }
                    },
                }
                DayMeals { date, day, timings: menu.timings.clone(), today }
                ParityFix { week_of: date, shown: parity, pinned: source == AnchorSource::UserPin }
            }
        }
    }
}

/// Four meal sections for one date: name, window from the date's own
/// timing set (holiday breakfast on Sundays/holidays), `MealItems`, and a
/// "Now" / "Next" badge only when `date` is today.
#[component]
fn DayMeals(
    date: LocalDate,
    day: Option<DayMenu>,
    timings: MealTimings,
    today: LocalDate,
) -> Element {
    let state = use_mess();
    let cal = state.calendar.read().clone();
    let holiday = uses_holiday_timing(cal.as_ref(), date);
    let now = *state.now.read();
    // Which meal is current/next today (same rule as the card).
    let highlight = (date == today).then(|| {
        current_or_next(
            now,
            &timings,
            &|d| uses_holiday_timing(cal.as_ref(), d),
            &|_| WeekParity::Odd,
        )
    });
    let windows = windows_for(&timings, holiday).to_vec();
    rsx! {
        Stack { gap: Space::Md,
            for window in windows {
                {
                    let items = day
                        .as_ref()
                        .and_then(|d| d.meals.iter().find(|m| m.kind == window.kind))
                        .map(|m| m.items.clone())
                        .unwrap_or_default();
                    let badge = highlight.and_then(|(slot, phase)| {
                        (slot.date == date && slot.window.kind == window.kind).then_some(match phase {
                            MealPhase::Serving { .. } => ("Now", Tone::Success),
                            MealPhase::Upcoming { .. } => ("Next", Tone::Primary),
                        })
                    });
                    rsx! {
                        Card { key: "{window.kind.label()}",
                            Stack { gap: Space::Sm,
                                Stack { axis: Axis::Horizontal, align: Align::Between,
                                    Stack { gap: Space::Xs,
                                        Text { variant: TextVariant::Heading, "{window.kind.label()}" }
                                        Text { variant: TextVariant::Caption, "{format_window(&window)}" }
                                    }
                                    if let Some((label, tone)) = badge {
                                        Badge { label, tone }
                                    }
                                }
                                MealItems { items, limit: None }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// "Wrong week?" -> mark the shown week as the other parity; "Reset to
/// automatic" when a pin exists.
#[component]
fn ParityFix(week_of: LocalDate, shown: WeekParity, pinned: bool) -> Element {
    let state = use_mess();
    let other = shown.flip();
    rsx! {
        Stack { gap: Space::Xs,
            Text { variant: TextVariant::Caption, muted: true,
                if pinned { "You set this week's menu by hand." } else { "Wrong menu for this week?" }
            }
            Stack { axis: Axis::Horizontal, gap: Space::Sm,
                Button {
                    label: format!("Use the {} menu", other.label().to_lowercase()),
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| state.pin_week(week_of, other),
                }
                if pinned {
                    Button {
                        label: "Reset to automatic",
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| state.clear_pin(),
                    }
                }
            }
        }
    }
}
