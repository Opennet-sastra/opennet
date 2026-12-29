//! One friend: where they are on campus, their timetable, whether they see
//! my spot, and Remove. Opened from the Friends screen.

use dioxus::prelude::*;

use super::add_sheet::{AddFriendSheet, Known};
use super::FriendsStore;
use crate::features::account::state::use_account;
use crate::features::campus_map::grid::SharedPlace;
use crate::features::campus_map::presence;
use crate::features::campus_map::SHOW_FRIEND;
use crate::features::friends::remote::{self, RemoteFriend};
use crate::features::friends::state::Person;
use crate::ui::layout::{use_toast, Route};
use crate::ui::theme::{Space, Tone};
use crate::ui::{
    Button, ButtonVariant, Card, ConfirmDialog, IconName, ListRow, Sheet, Stack, Switch, Text,
    TextVariant,
};

/// "Library · 5 min ago", "Location hidden", or a pointer to the map, which is
/// what asks the presence server for places.
pub(super) fn spot_line(f: &RemoteFriend, now: i64) -> String {
    let place = f
        .zone_id
        .as_deref()
        .and_then(|code| SharedPlace::from_code(crate::background::campus::index(), code))
        .map(|p| p.label().to_owned());
    match (place, f.updated_at) {
        (Some(p), Some(t)) => format!("{p} · {}", presence::ago(t, now)),
        (Some(p), None) => p,
        (None, _) if f.ghost => "Location hidden".to_owned(),
        (None, _) => "Tap to see them on the map".to_owned(),
    }
}

#[component]
pub fn PersonSheet(store: FriendsStore, person: Person, on_close: EventHandler<()>) -> Element {
    let account = use_account();
    let toast = use_toast();
    let mut confirm = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut adding = use_signal(|| false);
    let now = chrono::Utc::now().timestamp();
    let name = person.name.clone();
    let reg = person.reg_no().map(str::to_owned);

    let remove = {
        let person = person.clone();
        move |()| {
            let person = person.clone();
            busy.set(true);
            spawn(async move {
                let mut failed = None;
                if let Some(a) = &person.account {
                    match remote::remove_friend(account, &a.id).await {
                        Ok(()) => {
                            let mut remote_list = store.remote;
                            remote_list.write().retain(|r| r.id != a.id);
                        }
                        Err(e) => failed = Some(e.message()),
                    }
                }
                if failed.is_none() {
                    if let Some(t) = &person.timetable {
                        store.remove(&t.reg_no);
                    }
                }
                busy.set(false);
                confirm.set(false);
                if let Some(e) = failed {
                    toast.show(e, Tone::Danger);
                } else {
                    toast.show(format!("Removed {}", person.name), Tone::Success);
                    on_close.call(());
                }
            });
        }
    };

    let share_toggle = person.account.clone().map(|a| {
        let label = format!("Show my spot to {}", person.name);
        let on = a.i_share_zone;
        rsx! {
            ListRow {
                title: label.clone(),
                subtitle: if on {
                    "They see your approximate location, and your last one for a day".to_owned()
                } else {
                    "Hidden from them, still shown to other friends".to_owned()
                },
                trailing: rsx! {
                    Switch {
                        checked: on,
                        label,
                        disabled: busy(),
                        onchange: move |share: bool| {
                            let id = a.id.clone();
                            busy.set(true);
                            spawn(async move {
                                match remote::set_share_zone(account, &id, share).await {
                                    Ok(()) => {
                                        let mut remote_list = store.remote;
                                        let mut list = remote_list.write();
                                        if let Some(r) = list.iter_mut().find(|r| r.id == id) {
                                            r.i_share_zone = share;
                                        }
                                    }
                                    Err(e) => toast.show(e.message(), Tone::Danger),
                                }
                                busy.set(false);
                            });
                        },
                    }
                },
            }
        }
    });

    let removes = match (&person.account, &person.timetable) {
        (Some(_), Some(_)) => "You'll stop seeing each other on the map, and their timetable is deleted from this phone.",
        (Some(_), None) => "You'll stop seeing each other on the map.",
        _ => "Their timetable is deleted from this phone.",
    };
    let account_id = person.account.as_ref().map(|a| a.id.clone());
    let open_reg = person.timetable.as_ref().map(|t| t.reg_no.clone());
    // On the map only, and we know who they are: their DOB is all it takes.
    let known = reg
        .clone()
        .filter(|_| person.timetable.is_none())
        .map(|reg_no| Known {
            reg_no,
            name: name.clone(),
            account_id: account_id.clone(),
        });
    let can_add = known.is_some();

    rsx! {
        Sheet {
            open: true,
            on_close,
            title: name.clone(),
            Stack { gap: Space::Md,
                if let Some(r) = &reg {
                    Text { variant: TextVariant::Caption, muted: true, "Reg no {r}" }
                }
                Card { padded: false,
                    ListRow {
                        title: "On the map",
                        leading: IconName::Map,
                        plain: true,
                        subtitle: match &person.account {
                            Some(a) => spot_line(a, now),
                            None => "Not friends on the map. Send them a request to add it.".to_owned(),
                        },
                        onclick: move |_| {
                            SHOW_FRIEND.write().clone_from(&account_id);
                            on_close.call(());
                            navigator().push(Route::CampusMap {});
                        },
                    }
                    ListRow {
                        title: "Timetable",
                        leading: IconName::Clock,
                        plain: true,
                        subtitle: if person.timetable.is_some() {
                            "See their week and when you're both free".to_owned()
                        } else if can_add {
                            "Add it with their date of birth".to_owned()
                        } else {
                            "No timetable yet. Add it with their reg no and date of birth.".to_owned()
                        },
                        disabled: person.timetable.is_none() && !can_add,
                        onclick: move |_| {
                            if let Some(reg) = open_reg.clone() {
                                *super::list::OPEN_FRIEND.write() = Some(reg);
                                on_close.call(());
                                navigator().push(Route::TimetableFriends {});
                            } else if can_add {
                                adding.set(true);
                            }
                        },
                    }
                }
                if let Some(toggle) = share_toggle {
                    Card { padded: false, {toggle} }
                }
                Button {
                    label: "Remove friend",
                    variant: ButtonVariant::Ghost,
                    full_width: true,
                    onclick: move |_| confirm.set(true),
                }
            }
        }
        // Closes on its own once added: the row above then opens the timetable.
        if let Some(known) = known.filter(|_| adding()) {
            AddFriendSheet {
                store,
                known,
                on_added: move |name: String| {
                    toast.show(format!("{name}'s timetable added"), Tone::Success);
                },
                on_close: move |()| adding.set(false),
            }
        }
        ConfirmDialog {
            open: confirm(),
            title: "Remove {name}?",
            message: removes.to_owned(),
            confirm_label: "Remove",
            destructive: true,
            busy: busy(),
            on_confirm: remove,
            on_cancel: move |()| confirm.set(false),
        }
    }
}
