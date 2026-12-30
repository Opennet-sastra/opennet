//! Friends tab of the timetable screen: who is free now, one row per
//! friend with what they're doing (free ones first), and Add friend (mockup 18-friends).

use dioxus::prelude::*;

use super::add_sheet::AddFriendSheet;
use super::detail::FriendDetail;
use super::{use_friends_store, FriendsStore};
use crate::features::friends::logic::{status_at, to_timetable};
use crate::features::friends::model::{Friend, FriendNow};
use crate::features::timetable::logic::{format_clock, today_schedule};
use crate::features::timetable::model::{ClockTime, UserEdits};
use crate::features::timetable::state::use_timetable_state;
use crate::ui::layout::{use_toast, Route};
use crate::ui::theme::Space;
use crate::ui::{
    Banner, Button, ButtonVariant, Card, CardVariant, EmptyState, IconName, ListRow, Stack, Text,
    TextVariant, Tone,
};

fn clock(min: u16) -> String {
    format_clock(ClockTime(min))
}

/// Row subtitle + trailing label + tone for a friend's status.
fn status_text(now: &FriendNow) -> (String, &'static str, Option<Tone>) {
    match now {
        FriendNow::InClass {
            course,
            room,
            until,
        } => {
            let place = room.as_ref().map_or_default(|r| format!(" · {r}"));
            (
                format!("In {course}{place} till {}", clock(*until)),
                "Busy",
                None,
            )
        }
        FriendNow::Free { until: Some(t) } => (
            format!("Free till {}", clock(*t)),
            "Free",
            Some(Tone::Success),
        ),
        FriendNow::Free { until: None } => (
            "Free for the rest of the day".into(),
            "Free",
            Some(Tone::Success),
        ),
        FriendNow::NoClasses => ("No classes today".into(), "Free", Some(Tone::Success)),
        FriendNow::Unknown => ("Day order unknown today".into(), "—", None),
    }
}

/// "Nobody is free right now", "Asha is free now", "3 friends are free now".
fn free_line(free: &[&str]) -> String {
    match free {
        [] => "Nobody is free right now".to_owned(),
        [one] => format!("{one} is free now"),
        many => format!("{} friends are free now", many.len()),
    }
}

/// A friend (reg no) to open when the tab next mounts: set by the Friends
/// screen's "Timetable" row before it navigates here.
pub static OPEN_FRIEND: GlobalSignal<Option<String>> = Signal::global(|| None);

/// The tab body. Owns which friend is open. A friend's timetable is added
/// right here; requests and the map are on the Friends screen.
#[component]
pub fn FriendsTab() -> Element {
    let store = use_friends_store();
    let mut open = use_signal(|| OPEN_FRIEND.write().take());
    let mut adding = use_signal(|| false);
    let toast = use_toast();

    let friend = open.read().as_ref().and_then(|reg| {
        store
            .friends
            .read()
            .iter()
            .find(|f| &f.reg_no == reg)
            .cloned()
    });
    if let Some(friend) = friend {
        return rsx! {
            FriendDetail { store, friend, on_back: move |()| open.set(None) }
        };
    }
    rsx! {
        FriendsList {
            store,
            on_open: move |reg: String| open.set(Some(reg)),
            on_add: move |()| adding.set(true),
            on_manage: move |()| { navigator().push(Route::Friends {}); },
        }
        if adding() {
            AddFriendSheet {
                store,
                on_added: move |name: String| {
                    toast.show(format!("{name}'s timetable added"), Tone::Success);
                },
                on_close: move |()| adding.set(false),
            }
        }
    }
}

#[component]
fn FriendsList(
    store: FriendsStore,
    on_open: EventHandler<String>,
    on_add: EventHandler<()>,
    on_manage: EventHandler<()>,
) -> Element {
    let state = use_timetable_state();
    let now = *state.now.read();
    let friends: Vec<Friend> = store.friends.read().clone();
    if friends.is_empty() {
        return rsx! {
            EmptyState {
                icon: IconName::Users,
                title: "See when friends are free",
                message: "Add a friend with their reg no and date of birth. This phone reads their timetable from SASTRA's parent portal and keeps it only here.",
                action_label: "Add a friend",
                on_action: move |()| on_add.call(()),
            }
        };
    }
    let bell = state.bell.read().clone();
    let calendar = state.calendar.read().clone();
    let edits = UserEdits::default();
    let mut rows: Vec<(Friend, FriendNow)> = friends
        .into_iter()
        .map(|f| {
            let today = today_schedule(&bell, &to_timetable(&f), &edits, &calendar, now.date);
            let status = status_at(&today, now);
            (f, status)
        })
        .collect();
    // Free friends first; otherwise in the order they were added.
    rows.sort_by_key(|(_, s)| !s.is_free());
    let free: Vec<&str> = rows
        .iter()
        .filter(|(_, s)| s.is_free())
        .map(|(f, _)| f.nickname.as_str())
        .collect();
    let headline = free_line(&free);
    let of_total = match rows.len() {
        1 => "1 friend · from their timetable".to_owned(),
        n => format!("{n} friends · from their timetables"),
    };
    rsx! {
        Stack { gap: Space::Md,
            if let Some(e) = store.error.read().clone() {
                Banner { tone: Tone::Danger, message: e }
            }
            Card { variant: CardVariant::Main,
                Stack { gap: Space::Xs,
                    Text { variant: TextVariant::Headline, "{headline}" }
                    Text { variant: TextVariant::Caption, "{of_total}" }
                }
            }
            Card { padded: false,
                for (friend, status) in rows {
                    {
                        let (subtitle, value, tone) = status_text(&status);
                        let reg = friend.reg_no.clone();
                        let initial = friend.nickname.chars().next().map(|c| c.to_uppercase().to_string());
                        rsx! {
                            ListRow {
                                key: "{friend.reg_no}",
                                initial,
                                title: friend.nickname.clone(),
                                subtitle,
                                value: value.to_string(),
                                status_tone: tone,
                                chevron: true,
                                onclick: move |_| on_open.call(reg.clone()),
                            }
                        }
                    }
                }
            }
            Button {
                label: "Add a friend",
                icon: IconName::Plus,
                variant: ButtonVariant::Secondary,
                full_width: true,
                onclick: move |_| on_add.call(()),
            }
            Button {
                label: "Manage friends",
                icon: IconName::Users,
                variant: ButtonVariant::Ghost,
                full_width: true,
                onclick: move |_| on_manage.call(()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headline_names_a_single_free_friend() {
        assert_eq!(free_line(&[]), "Nobody is free right now");
        assert_eq!(free_line(&["Asha"]), "Asha is free now");
        assert_eq!(free_line(&["Asha", "Ravi"]), "2 friends are free now");
    }
}
