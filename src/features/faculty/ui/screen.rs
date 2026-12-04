//! Faculty screen: search field + directory list.

use dioxus::prelude::*;

use crate::features::faculty::service::{self, Faculty};
use crate::ui::layout::{use_toast, Screen, TopBar};
use crate::ui::primitives::{
    Card, EmptyState, FieldKind, IconName, ListRow, Skeleton, Stack, TextField,
};
use crate::ui::theme::{Space, Tone};

/// Most rows rendered at once; searching narrows the rest.
const MAX_ROWS: usize = 150;

/// Fetches the directory when opened (once per session), then filters it as
/// the user types. Tapping a row with an email opens the mail app.
/// States: Loading (Skeleton), Failed (EmptyState + Retry), no match
/// (EmptyState), Ready.
#[component]
pub fn FacultyScreen() -> Element {
    let toast = use_toast();
    let mut all = use_signal(|| service::cached().map(|c| c.as_ref().clone()));
    let mut loading = use_signal(|| all.peek().is_none());
    let mut error = use_signal(|| None::<String>);
    let mut query = use_signal(String::new);

    let mut load = move |force: bool| {
        loading.set(true);
        error.set(None);
        spawn(async move {
            match service::load(force).await {
                Ok(list) => all.set(Some(list.as_ref().clone())),
                Err(e) => error.set(Some(e)),
            }
            loading.set(false);
        });
    };
    use_hook(move || {
        if all.peek().is_none() {
            load(false);
        }
    });

    let body = if let Some(list) = all.read().as_ref() {
        let matches = service::search(list, &query.read());
        if matches.is_empty() {
            rsx! {
                EmptyState {
                    icon: IconName::Search,
                    title: "No matches",
                    message: "Try a different name or school.",
                }
            }
        } else {
            let shown: Vec<Faculty> = matches.into_iter().take(MAX_ROWS).collect();
            rsx! {
                Card { padded: false,
                    for m in shown {
                        {
                            let mail = m.email.clone();
                            rsx! {
                                ListRow {
                                    key: "{m.id}",
                                    title: m.name.clone(),
                                    subtitle: service::subtitle(&m),
                                    initial: m.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default(),
                                    chevron: mail.is_some(),
                                    onclick: move |_| {
                                        if let Some(addr) = &mail {
                                            if webbrowser::open(&format!("mailto:{addr}")).is_err() {
                                                toast.show("Couldn't open your mail app", Tone::Danger);
                                            }
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    } else if loading() {
        rsx! {
            Card { Skeleton { height: 48, lines: 6 } }
        }
    } else {
        rsx! {
            EmptyState {
                icon: IconName::Users,
                title: "Couldn't load the directory",
                message: error().unwrap_or_else(|| "Check your connection and try again.".into()),
                tone: Tone::Danger,
                action_label: "Retry",
                on_action: move |()| load(true),
            }
        }
    };

    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Faculty", back: true } },
            Stack { gap: Space::Md,
                TextField {
                    placeholder: "Search by name or school",
                    value: query(),
                    kind: FieldKind::Text,
                    oninput: move |v: String| query.set(v),
                }
                {body}
            }
        }
    }
}
