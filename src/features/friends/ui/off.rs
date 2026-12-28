//! What Friends shows while "Friends and live map" is off.

use dioxus::prelude::*;

use crate::features::account::state::use_account;
use crate::features::friends::switch;
use crate::ui::layout::{use_toast, Screen, TopBar};
use crate::ui::theme::Tone;
use crate::ui::{EmptyState, IconName};

/// The Friends screen while the switch is off: one line and a way back on.
#[component]
pub(crate) fn FriendsOffScreen() -> Element {
    let account = use_account();
    let toast = use_toast();
    rsx! {
        Screen { header: rsx! { TopBar { title: "Friends", back: true } },
            FriendsOff {
                on_turn_on: move |()| {
                    if let Err(e) = switch::set(true, account.signed_in()) {
                        toast.show(e, Tone::Danger);
                    }
                },
            }
        }
    }
}

#[component]
pub(crate) fn FriendsOff(on_turn_on: EventHandler<()>) -> Element {
    rsx! {
        EmptyState {
            icon: IconName::Users,
            title: "Friends and live map are off",
            message: "opennet isn't contacting the map server. The campus map still works offline, and so do friends' timetables: Timetable → Friends.",
            action_label: "Turn on",
            on_action: move |()| on_turn_on.call(()),
        }
    }
}
