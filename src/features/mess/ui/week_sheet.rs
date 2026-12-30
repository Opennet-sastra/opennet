//! Full-week view: bottom sheet with a Mon..Sun day picker (option A in
//! the doc). Opened from the home card; never a screen of its own.

use dioxus::prelude::*;

use super::meal_look::{Dishes, MealBadge, MealIcon, CSS as LOOK_CSS};
use crate::features::mess::logic::{
    current_or_next, day_menu, format_window, parity_on, uses_holiday_timing, week_dates,
    windows_for,
};
use crate::features::mess::model::{
    AnchorSource, DayMenu, LocalDate, MealKind, MealPhase, MealWindow, WeekParity,
};
use crate::features::mess::state::use_mess;
use crate::features::timetable::logic::{add_days, weekday_of, weekday_short};
use crate::ui::layout::use_toast;
use crate::ui::theme::Space;
use crate::ui::{
    Button, ButtonSize, ButtonVariant, EmptyState, IconName, Sheet, Stack, Text, TextVariant, Tone,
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

/// "Tuesday".
fn weekday_name(d: LocalDate) -> &'static str {
    let idx = weekday_short(weekday_of(d));
    WEEKDAY_NAMES
        .iter()
        .find(|n| n.starts_with(idx))
        .copied()
        .unwrap_or(idx)
}

/// "Tuesday, 9 Dec".
fn long(d: LocalDate) -> String {
    format!("{}, {}", weekday_name(d), short(d))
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
    let toast = use_toast();
    let mut shown = use_signal(|| opened);
    let date = shown();
    let menu = state.menu.read().clone();
    let prefs = state.prefs.read().clone();
    let cal = state.calendar.read().clone();
    let now = *state.now.read();
    let mess_name = state
        .chosen()
        .map(|id| state.mess_name(&id))
        .unwrap_or_default();
    let Some(menu) = menu else {
        return rsx! {};
    };
    let (parity, source) = parity_on(date, prefs.pin.as_ref(), menu.anchors.as_ref());
    let holiday = |d| uses_holiday_timing(cal.as_ref(), d);
    // Which meal is on or next, on the day it belongs to (same rule as the card).
    let (slot, phase) = current_or_next(now, &menu.timings, &holiday, &|_| WeekParity::Odd);
    let highlight = (slot.date == date).then_some((slot.window.kind, phase));
    let day = day_menu(&menu, parity, weekday_of(date)).cloned();
    let windows = windows_for(&menu.timings, holiday(date)).to_vec();
    rsx! {
        Sheet {
            open: true,
            on_close: move |()| state.sheet.set(None),
            title: "Mess menu",
            subtitle: mess_name.clone(),
            WeekView {
                date,
                today: now.date,
                parity,
                pinned: source == AnchorSource::UserPin,
                mess_name,
                day,
                windows,
                highlight,
                on_date: move |d| shown.set(d),
                on_change_mess: move |()| {
                    // The picker belongs to the card, under this pop-up.
                    state.sheet.set(None);
                    state.picker.set(true);
                },
                on_parity: move |pick: Option<WeekParity>| {
                    match pick {
                        Some(p) => {
                            state.pin_week(date, p);
                            toast.show(format!("This is now an {}", p.label().to_lowercase()), Tone::Success);
                        }
                        None => {
                            state.clear_pin();
                            toast.show("Weeks are set automatically again", Tone::Success);
                        }
                    }
                },
            }
        }
    }
}

/// The pop-up's content: week and day pickers, the day's meals (opened at the
/// one on now or next), then the two things a student may need to correct.
#[component]
pub(crate) fn WeekView(
    date: LocalDate,
    today: LocalDate,
    parity: WeekParity,
    pinned: bool,
    mess_name: String,
    day: Option<DayMenu>,
    windows: Vec<MealWindow>,
    highlight: Option<(MealKind, MealPhase)>,
    on_date: EventHandler<LocalDate>,
    on_change_mess: EventHandler<()>,
    on_parity: EventHandler<Option<WeekParity>>,
) -> Element {
    let days = week_dates(date);
    let other = parity.flip();
    let listed = day
        .iter()
        .flat_map(|d| &d.meals)
        .any(|m| !m.items.is_empty());
    rsx! {
        style { "{LOOK_CSS}{CSS}" }
        Stack { gap: Space::Lg,
            div { class: "mw-head",
                div { class: "mw-nav",
                    div { class: "mw-date",
                        span { class: "mw-date__day",
                            if date == today { "Today" } else { "{weekday_name(date)}" }
                        }
                        span { class: "mw-sub", "{short(date)} · {parity.label()}" }
                    }
                    if date != today {
                        Button {
                            label: "Today",
                            aria_label: "Go to today",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Secondary,
                            onclick: move |_| on_date.call(today),
                        }
                    }
                    div { class: "mw-arrows",
                        Button {
                            icon: IconName::Back,
                            aria_label: "Previous week",
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| on_date.call(add_days(date, -7)),
                        }
                        Button {
                            icon: IconName::ChevronRight,
                            aria_label: "Next week",
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| on_date.call(add_days(date, 7)),
                        }
                    }
                }
                div { class: "mw-strip", role: "group", "aria-label": "Day",
                    for d in days.iter().copied() {
                        button {
                            key: "{key(d)}",
                            class: match (d == date, d == today) {
                                (true, _) => "mw-day mw-day--on ui-press",
                                (_, true) => "mw-day mw-day--today ui-press",
                                _ => "mw-day ui-press",
                            },
                            "aria-label": "{long(d)}",
                            "aria-pressed": if d == date { "true" } else { "false" },
                            "aria-current": if d == today { "date" },
                            onclick: move |_| on_date.call(d),
                            span { class: "mw-day__wd ui-fit", "{weekday_short(weekday_of(d))}" }
                            span { class: "mw-day__num", "{d.day}" }
                        }
                    }
                }
            }
            if listed {
                div { class: "mw-meals",
                    for window in windows {
                        Meal {
                            key: "{window.kind.label()}{key(date)}",
                            window,
                            day: day.clone(),
                            phase: highlight.filter(|(kind, _)| *kind == window.kind).map(|(_, p)| p),
                        }
                    }
                }
            } else {
                EmptyState {
                    icon: IconName::Utensils,
                    title: "No menu for {weekday_name(date)}",
                    message: "The mess hasn't listed any dishes for this day.",
                }
            }
            div { class: "mw-foot",
                div { class: "mw-actions",
                    Button {
                        label: "Change mess",
                        aria_label: "Change mess, now {mess_name}",
                        variant: ButtonVariant::Secondary,
                        full_width: true,
                        onclick: move |_| on_change_mess.call(()),
                    }
                    Button {
                        label: "Use {other.label().to_lowercase()}",
                        variant: ButtonVariant::Secondary,
                        full_width: true,
                        onclick: move |_| on_parity.call(Some(other)),
                    }
                }
                if pinned {
                    Button {
                        label: "Back to automatic weeks",
                        variant: ButtonVariant::Ghost,
                        full_width: true,
                        onclick: move |_| on_parity.call(None),
                    }
                } else {
                    Text { variant: TextVariant::Caption,
                        "Wrong menu showing? Switch the week, and the ones after it follow in turn."
                    }
                }
            }
        }
    }
}

/// One meal of the day: its icon, name and hours, then the dishes. The one on now or next is tinted, and scrolled to when the
/// pop-up opens.
#[component]
fn Meal(window: MealWindow, day: Option<DayMenu>, phase: Option<MealPhase>) -> Element {
    let items = day
        .and_then(|d| d.meals.into_iter().find(|m| m.kind == window.kind))
        .map(|m| m.items)
        .unwrap_or_default();
    let marked = phase.is_some();
    rsx! {
        section {
            id: if marked { "mw-now" },
            class: if marked { "mw-meal mw-meal--now" } else { "mw-meal" },
            onmounted: move |_| {
                if marked {
                    document::eval(SHOW_MEAL);
                }
            },
            div { class: "mw-meal__head",
                MealIcon { kind: window.kind }
                div { class: "mw-meal__title",
                    span { class: "mw-meal__name", "{window.kind.label()}" }
                    span { class: "mw-sub", "{format_window(&window)}" }
                }
                if let Some(phase) = phase {
                    MealBadge { phase }
                }
            }
            Dishes { kind: window.kind, items }
        }
    }
}

/// Moves only the pop-up's own scroller, so the entrance animation and the
/// page behind stay put. Breakfast is already in view, so it does nothing.
const SHOW_MEAL: &str = "(function(){var m=document.getElementById('mw-now');if(!m)return;\
var b=m.closest('.ui-sheet__body');if(!b)return;var h=b.querySelector('.mw-head');\
var over=m.getBoundingClientRect().bottom-b.getBoundingClientRect().bottom;\
if(over>0)b.scrollTop+=Math.min(over+16,m.getBoundingClientRect().top-b.getBoundingClientRect().top-(h?h.offsetHeight:0)-8);})();";

/// `.mw-head` sticks above the sheet body's top padding: at `top:0` it would
/// stop below it, and dishes would scroll past in the gap.
pub(crate) const CSS: &str = "\
.mw-head{position:sticky;top:calc(-1 * var(--space-lg));z-index:1;margin-top:calc(-1 * var(--space-lg));padding:var(--space-lg) 0 var(--space-sm);background:var(--c-surface);display:flex;flex-direction:column;gap:var(--space-sm)}\
.mw-sub{font:var(--type-caption);color:var(--c-text-secondary)}\
.mw-nav{display:flex;flex-wrap:wrap;align-items:center;gap:var(--space-xs) var(--space-sm)}\
.mw-arrows{flex:none;display:flex;margin-right:calc(-1 * var(--space-sm))}\
.mw-strip{display:grid;grid-template-columns:repeat(7,minmax(0,1fr))}\
.mw-day{min-width:0;display:flex;flex-direction:column;align-items:center;gap:var(--space-xs);padding:var(--space-xs) 0;border:0;background:none;color:var(--c-text);font:inherit;cursor:pointer}\
.mw-day--on .mw-day__wd{color:var(--c-text);font-weight:700}\
.mw-day--today .mw-day__num{border-color:var(--c-accent)}\
.mw-day--on .mw-day__num{background:var(--c-primary);color:var(--c-on-primary)}\
.mw-day__wd{font:var(--type-micro);font-weight:400;font-size:calc(min(var(--fs-xs),3.4vw) * var(--fit,1));color:var(--c-text-secondary)}\
.mw-day__num{box-sizing:border-box;width:min(100%,40px);aspect-ratio:1;display:flex;align-items:center;justify-content:center;border:2px solid transparent;border-radius:50%;font:var(--type-row);font-weight:700;line-height:1;font-size:min(var(--fs-row),5vw)}\
.mw-date{flex:1 1 6em;min-width:0;display:flex;flex-direction:column;line-height:1.3}\
.mw-date__day{font:var(--type-title);line-height:1.2}\
.mw-meals{display:flex;flex-direction:column;gap:var(--space-xl)}\
.mw-meal{display:flex;flex-direction:column;gap:var(--space-md)}\
.mw-meal--now{margin:0 calc(-1 * var(--space-md));padding:var(--space-md);border-radius:var(--radius-md);background:var(--c-primary-tint)}\
.mw-meal__head{display:flex;flex-wrap:wrap;align-items:center;gap:var(--space-xs) var(--space-md)}\
.mw-meal__title{flex:1 1 7em;min-width:0;display:flex;flex-direction:column;line-height:1.3}\
.mw-meal--now .ml-icon{background:var(--c-surface)!important}\
.mw-meal__name{font:var(--type-heading);line-height:1.3}\
.mw-foot{display:flex;flex-direction:column;gap:var(--space-sm);text-align:center}\
.mw-actions{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,9em),1fr));gap:var(--space-sm)}";
