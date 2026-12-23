//! Full-week view: bottom sheet with a Mon..Sun day picker (option A in
//! the doc). Opened from the home card; never a screen of its own.

use dioxus::prelude::*;

use crate::features::mess::logic::{
    current_or_next, day_menu, format_window, parity_on, uses_holiday_timing, week_dates,
    windows_for,
};
use crate::features::mess::model::{
    AnchorSource, DayMenu, LocalDate, MealPhase, MealTimings, WeekParity,
};
use crate::features::mess::model::{Diet, MenuItem};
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

const WEEKDAY_NAMES: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// "Tuesday, 9 Dec".
fn long(d: LocalDate) -> String {
    let idx = crate::features::timetable::logic::weekday_short(weekday_of(d));
    let name = WEEKDAY_NAMES
        .iter()
        .find(|n| n.starts_with(idx))
        .copied()
        .unwrap_or(idx);
    format!("{name}, {}", short(d))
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
    let day = day_menu(&menu, parity, weekday_of(date)).cloned();
    let subtitle = format!("Week of {} · {}", short(days[0]), parity.label());
    rsx! {
        Sheet {
            open: true,
            on_close: move |()| state.sheet.set(None),
            title: "Mess menu",
            subtitle: name,
            style { "{CSS}" }
            Stack { gap: Space::Md,
                Stack { axis: Axis::Horizontal, align: Align::Between, gap: Space::Sm,
                    Button {
                        icon: IconName::Back,
                        aria_label: "Previous week",
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| shown.set(add_days(date, -7)),
                    }
                    Text { variant: TextVariant::Caption, muted: true, "{subtitle}" }
                    Button {
                        icon: IconName::ChevronRight,
                        aria_label: "Next week",
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| shown.set(add_days(date, 7)),
                    }
                }
                div { class: "mw-strip", role: "tablist",
                    for d in days.iter().copied() {
                        button {
                            key: "{key(d)}",
                            class: if d == date { "mw-day mw-day--on" } else if d == today { "mw-day mw-day--today" } else { "mw-day" },
                            role: "tab",
                            "aria-selected": if d == date { "true" } else { "false" },
                            onclick: move |_| shown.set(d),
                            span { class: "mw-day__wd ui-fit", "{weekday_short(weekday_of(d))}" }
                            span { class: "mw-day__num ui-fit", "{d.day}" }
                        }
                    }
                }
                div { class: "mw-date",
                    span { "{long(date)}" }
                    if date == today {
                        Badge { label: "Today", tone: Tone::Primary }
                    }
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
        div { class: "mw-meals",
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
                    let class = if badge.is_some() { "mw-meal mw-meal--now" } else { "mw-meal" };
                    rsx! {
                        section { key: "{window.kind.label()}", class,
                            div { class: "mw-meal__head",
                                span { class: "mw-meal__name", "{window.kind.label()}" }
                                span { class: "mw-meal__time", "{format_window(&window)}" }
                                if let Some((label, tone)) = badge {
                                    Badge { label, tone }
                                }
                            }
                            ItemList { items }
                        }
                    }
                }
            }
        }
    }
}

/// One item per line, larger text, with a veg / egg / non-veg dot.
#[component]
fn ItemList(items: Vec<MenuItem>) -> Element {
    if items.is_empty() {
        return rsx! {
            p { class: "mw-empty", "Not listed" }
        };
    }
    rsx! {
        ul { class: "mw-items",
            for (i, item) in items.into_iter().enumerate() {
                li { key: "{i}", class: "mw-item",
                    span { class: "mw-dot", style: "background:{diet_color(item.diet)}" }
                    "{item.name}"
                }
            }
        }
    }
}

fn diet_color(diet: Diet) -> &'static str {
    match diet {
        Diet::Veg => Tone::Success.var(),
        Diet::Egg => Tone::Warning.var(),
        Diet::NonVeg => Tone::Danger.var(),
        Diet::Unknown => "transparent",
    }
}

pub(crate) const CSS: &str = "\
.mw-strip{display:grid;grid-template-columns:repeat(7,minmax(0,1fr));gap:var(--space-xs)}\
.mw-day{display:flex;flex-direction:column;align-items:center;gap:2px;padding:8px 0;border:1px solid var(--c-border);border-radius:var(--radius-md);background:var(--c-surface);color:var(--c-text);font:inherit;cursor:pointer}\
.mw-day--today{border-color:var(--c-primary)}\
.mw-day--on{background:var(--c-primary);border-color:var(--c-primary);color:var(--c-on-primary)}\
.mw-day__wd{font-size:calc(var(--fs-xs) * var(--fit,1));font-weight:700;text-transform:uppercase;letter-spacing:.04em;opacity:.8}\
.mw-day__num{font-size:calc(var(--fs-lg) * var(--fit,1));font-weight:800;line-height:1.1}\
.mw-date{display:flex;flex-wrap:wrap;align-items:center;gap:var(--space-sm);font-size:var(--fs-title);font-weight:800}\
.mw-meals{display:flex;flex-direction:column;gap:var(--space-md)}\
.mw-meal{border-radius:var(--radius-md);background:var(--c-surface-alt);padding:var(--space-md) var(--space-lg);border-left:4px solid var(--c-border)}\
.mw-meal--now{border-left-color:var(--c-primary);background:var(--c-primary-tint)}\
.mw-meal__head{display:flex;align-items:baseline;flex-wrap:wrap;gap:var(--space-sm);margin-bottom:var(--space-sm)}\
.mw-meal__name{font-size:var(--fs-lg);font-weight:800}\
.mw-meal__time{font-size:var(--fs-sm);color:var(--c-text-secondary);flex:1}\
.mw-items{list-style:none;margin:0;padding:0;display:flex;flex-direction:column}\
.mw-item{display:flex;align-items:center;gap:var(--space-sm);font-size:var(--fs-row);line-height:1.35;padding:var(--space-sm) 0;border-top:1px solid var(--c-border)}\
.mw-item:first-child{border-top:none}\
.mw-dot{width:10px;height:10px;border-radius:50%;flex:none}\
.mw-empty{margin:0;font-size:var(--fs-md);color:var(--c-text-secondary)}";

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
