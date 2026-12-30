//! One friend's timetable: read-only day tabs + day list (same pipeline as
//! the user's own), "Free together" with you today, refresh and remove.

use dioxus::prelude::*;

use super::{age, now_unix, FriendsStore, STALE_DAYS};
use crate::features::friends::logic::{free_together, to_timetable};
use crate::features::friends::model::Friend;
use crate::features::friends::service::fetch_timetable;
use crate::features::timetable::logic::{build_week, default_tab, format_range, today_schedule};
use crate::features::timetable::model::{DaySchedule, UserEdits, Weekday};
use crate::features::timetable::state::{use_timetable_state, LoadState};
use crate::features::timetable::ui::day_tabs::DayTabs;
use crate::features::timetable::ui::day_view::DayView;
use crate::ui::theme::Space;
use crate::ui::{
    Align, Axis, Banner, Button, ButtonVariant, Card, CardVariant, ConfirmDialog, IconName, Stack,
    Text, TextVariant, Tone,
};

#[component]
pub fn FriendDetail(store: FriendsStore, friend: Friend, on_back: EventHandler<()>) -> Element {
    let state = use_timetable_state();
    let now = *state.now.read();
    let mut selected = use_signal(|| default_tab(now.date));
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut confirm_remove = use_signal(|| false);

    let bell = state.bell.read().clone();
    let calendar = state.calendar.read().clone();
    let edits = UserEdits::default();
    let tt = to_timetable(&friend);
    let week = build_week(&bell, &tt, &edits, &calendar, *state.week_start.read());
    let day: Option<DaySchedule> = week.days.iter().find(|d| d.weekday == selected()).cloned();
    let today_tab = week
        .days
        .iter()
        .find(|d| d.date == now.date)
        .map(|d| d.weekday);

    // Free together today: needs your own timetable loaded.
    let together = match &*state.load.read() {
        LoadState::Ready { data, .. } => {
            let mine = today_schedule(&bell, data, &state.edits.read(), &calendar, now.date);
            let theirs = today_schedule(&bell, &tt, &edits, &calendar, now.date);
            let ranges = free_together(&bell, &[&mine, &theirs]);
            Some(if ranges.is_empty() {
                "No common free time today.".to_string()
            } else {
                ranges
                    .iter()
                    .map(|(s, e)| format_range(*s, *e))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
        }
        _ => None,
    };

    let fetched_at = friend.timetable.fetched_at;
    let stale = (now_unix() - fetched_at) / 86_400 >= STALE_DAYS;
    let reg = friend.reg_no.clone();
    let refresh = {
        let friend = friend.clone();
        move |_| {
            if busy() {
                return;
            }
            let friend = friend.clone();
            let Ok(dob) = chrono::NaiveDate::parse_from_str(&friend.dob, "%Y-%m-%d") else {
                error.set(Some(
                    "Saved date of birth is unreadable. Remove and add this friend again.".into(),
                ));
                return;
            };
            busy.set(true);
            error.set(None);
            spawn(async move {
                match fetch_timetable(&friend.reg_no, dob, now_unix()).await {
                    Ok(timetable) => store.upsert(Friend {
                        timetable,
                        ..friend
                    }),
                    // The saved timetable stays visible.
                    Err(e) => error.set(Some(e.message())),
                }
                busy.set(false);
            });
        }
    };

    rsx! {
        Stack { gap: Space::Md,
            Stack { axis: Axis::Horizontal, gap: Space::Sm, align: Align::Center,
                Button {
                    icon: IconName::Back,
                    aria_label: "Back to friends",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| on_back.call(()),
                }
                Stack { gap: Space::Xs,
                    Text { variant: TextVariant::Heading, "{friend.nickname}" }
                    Text { variant: TextVariant::Caption, "Updated {age(fetched_at)}" }
                }
            }
            if stale {
                Banner { tone: Tone::Warning, message: "This timetable is over two weeks old. Refresh it to be sure." }
            }
            if let Some(e) = error() {
                Banner { tone: Tone::Danger, message: e }
            }
            if let Some(line) = together {
                Card { variant: CardVariant::Main,
                    Stack { gap: Space::Xs,
                        Text { variant: TextVariant::Caption, "Free together today" }
                        Text { variant: TextVariant::Headline, "{line}" }
                    }
                }
            }
            DayTabs {
                selected: selected(),
                today: today_tab,
                on_select: move |d: Weekday| selected.set(d),
            }
            if let Some(day) = day {
                DayView { day, now }
            }
            Stack { axis: Axis::Horizontal, gap: Space::Md, align: Align::Stretch,
                Button {
                    label: if busy() { "Refreshing…" } else { "Refresh" },
                    variant: ButtonVariant::Secondary,
                    full_width: true,
                    loading: busy(),
                    onclick: refresh,
                }
                Button {
                    label: "Remove",
                    variant: ButtonVariant::Ghost,
                    full_width: true,
                    disabled: busy(),
                    onclick: move |_| confirm_remove.set(true),
                }
            }
        }
        ConfirmDialog {
                open: confirm_remove(),
                title: format!("Remove {}?", friend.nickname),
                message: "Their timetable and date of birth are deleted from this phone.".to_string(),
                confirm_label: "Remove".to_string(),
                destructive: true,
                on_confirm: move |()| {
                    store.remove(&reg);
                    confirm_remove.set(false);
                    on_back.call(());
                },
                on_cancel: move |()| confirm_remove.set(false),
        }
    }
}
