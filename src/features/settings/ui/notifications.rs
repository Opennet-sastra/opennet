use dioxus::prelude::*;

use super::super::state::SettingsState;
use super::campus_check::CampusCheck;
use crate::background::prefs::{self, BackgroundPrefs, RollCall};
use crate::features::account::use_account;
use crate::features::friends::switch;
use crate::features::student_details::{model::StudentDetails, use_details};
use crate::ui::layout::Route;
use crate::ui::primitives::{Card, ListRow, Section, Switch};
use crate::ui::theme::Tone;
use crate::ui::IconName;

/// Notifications that arrive while the app is closed (Android): hostel
/// roll-call reminders, the evening attendance summary, exam reminders, and campus presence
/// for friends. Each change is saved, handed to Android and, the first time,
/// asks for the permission it needs.
#[component]
pub fn NotificationsSection(state: SettingsState) -> Element {
    let account = use_account();
    let details = use_details();
    let for_student = details
        .get()
        .and_then(|d| RollCall::for_student(d.residence, d.gender));
    let mut bg = use_signal(prefs::load);
    let toast = state.toast;
    let mut update = move |change: &dyn Fn(&mut BackgroundPrefs)| {
        let before = *bg.peek();
        let mut next = before;
        change(&mut next);
        let next = next.resolve(for_student);
        if let Err(e) = prefs::save(next) {
            toast.show(e, Tone::Danger);
            return;
        }
        bg.set(next);
        switch::follow(next.friends_live);
        prefs::request_permissions(next);
        prefs::push_schedule(next, account.signed_in());
        // Either sharing switch turned off: friends stop seeing my last place
        // at once, not when it expires.
        let hidden = (before.friends_live && !next.friends_live)
            || (before.campus_presence && !next.campus_presence);
        if hidden && account.signed_in() {
            // Not tied to this screen: leaving it must not cancel the delete.
            dioxus::core::spawn_forever(
                crate::features::campus_map::presence_server::stop_sharing(account),
            );
        }
    };
    let current = bg();
    let signed_in = account.signed_in();

    rsx! {
        Section { title: "Reminders",
            Card { padded: false,
                ListRow {
                    title: "Hostel roll call",
                    subtitle: rollcall_note(details.get().as_ref(), for_student),
                    leading: IconName::Building,
                    trailing: rsx! {
                        Switch {
                            checked: current.rollcall_reminders && for_student.is_some(),
                            label: "Hostel roll call",
                            disabled: for_student.is_none(),
                            onchange: move |v: bool| update(&|p| p.rollcall_reminders = v),
                        }
                    },
                }
                ListRow {
                    title: "Daily attendance",
                    subtitle: "The day's summary, by 6 PM",
                    leading: IconName::Bell,
                    trailing: rsx! {
                        Switch {
                            checked: current.daily_summary,
                            label: "Daily attendance",
                            onchange: move |v: bool| update(&|p| p.daily_summary = v),
                        }
                    },
                }
                ListRow {
                    title: "Exam reminders",
                    subtitle: "3 days ahead and the evening before",
                    leading: IconName::Clipboard,
                    trailing: rsx! {
                        Switch {
                            checked: current.exam_reminders,
                            label: "Exam reminders",
                            onchange: move |v: bool| update(&|p| p.exam_reminders = v),
                        }
                    },
                }
                ListRow {
                    title: "Fee reminders",
                    subtitle: "Due within 2 days, or overdue",
                    leading: IconName::Alert,
                    trailing: rsx! {
                        Switch {
                            checked: current.fee_reminders,
                            label: "Fee reminders",
                            onchange: move |v: bool| update(&|p| p.fee_reminders = v),
                        }
                    },
                }
            }
        }
        Section { title: "Campus sharing",
            Card { padded: false,
                ListRow {
                    title: "Friends and live map",
                    subtitle: "Off: your place is deleted and the app stops contacting the map server. The campus map still works offline.",
                    leading: IconName::Users,
                    trailing: rsx! {
                        Switch {
                            checked: current.friends_live,
                            label: "Friends and live map",
                            onchange: move |v: bool| update(&|p| p.friends_live = v),
                        }
                    },
                }
                if current.friends_live {
                    if signed_in {
                        ListRow {
                            title: "Share my building on campus",
                            subtitle: "Friends see your approximate location, even with the app closed.",
                            leading: IconName::Map,
                            trailing: rsx! {
                                Switch {
                                    checked: current.campus_presence,
                                    label: "Share my building on campus",
                                    onchange: move |v: bool| update(&|p| p.campus_presence = v),
                                }
                            },
                        }
                    } else {
                        ListRow {
                            title: "Share my building on campus",
                            subtitle: if current.campus_presence {
                                "On, but paused. It starts again when you sign in with Google."
                            } else {
                                "Sign in with Google in Account first"
                            },
                            leading: IconName::Map,
                            onclick: move |_| { navigator().push(Route::Account {}); },
                        }
                    }
                    if current.campus_presence && signed_in {
                        CampusCheck {}
                    }
                }
            }
        }
    }
}

/// What the roll-call reminder does, or why its switch is off. Missing
/// details are asked for by `DetailsPrompt`, which covers this screen.
fn rollcall_note(details: Option<&StudentDetails>, roll_call: Option<RollCall>) -> String {
    match (details, roll_call) {
        (_, Some(rc)) => format!(
            "Before the {} roll call ({}), if you aren't checked in",
            rc.label(),
            if rc == RollCall::Girls {
                "girls' hostels"
            } else {
                "boys' hostels"
            }
        ),
        (Some(d), None) if d.residence == Some(sastrakit::Residence::DayScholar) => {
            "Day scholars have no roll call".to_owned()
        }
        _ => "Needs your hostel and gender, in Account".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roll_call_row_says_why_it_is_off() {
        let mut d = StudentDetails::default();
        assert!(rollcall_note(None, None).contains("in Account"));
        assert!(rollcall_note(Some(&d), None).contains("in Account"));
        d.residence = Some(sastrakit::Residence::DayScholar);
        assert!(rollcall_note(Some(&d), None).starts_with("Day scholars"));
        let boys = rollcall_note(Some(&d), Some(RollCall::Boys));
        assert!(boys.contains(RollCall::Boys.label()) && boys.contains("boys' hostels"));
    }
}
