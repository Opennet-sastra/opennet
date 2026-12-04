//! Syllabus viewer. The design calls for bundled pdf.js behind a local asset
//! handler; that bundle is not in the repo yet, so this screen resolves the
//! stored file and hands it to the system viewer ("Open with…").

use dioxus::prelude::*;

use crate::features::syllabus::model::{Retention, SyllabusKey};
use crate::features::syllabus::service::{OpenTarget, SyllabusError};
use crate::features::syllabus::state::use_syllabus;
use crate::ui::layout::{use_toast, Screen, TopBar};
use crate::ui::primitives::{
    Banner, Button, Card, EmptyState, IconName, ListRow, Skeleton, Stack, Switch,
};
use crate::ui::theme::{Space, Tone};

/// Pushed screen. Resolves `SyllabusState::open(file_key)` (stored copy
/// first, download only if missing), offers "Keep offline" and "Open with…",
/// and shows an "Older copy" Banner when `OpenTarget.outdated`.
#[component]
pub fn SyllabusViewerScreen(file_key: String) -> Element {
    let state = use_syllabus();
    let toast = use_toast();
    let key = SyllabusKey(file_key);

    let mut target = use_signal(|| None::<Result<OpenTarget, SyllabusError>>);
    let load_key = key.clone();
    let mut load = move || {
        target.set(None);
        let key = load_key.clone();
        spawn(async move {
            target.set(Some(state.open(key).await));
        });
    };
    use_hook({
        let mut load = load.clone();
        move || load()
    });

    let pinned = state
        .rows
        .read()
        .iter()
        .any(|r| r.key == key && r.retention == Some(Retention::Pinned));

    let title = match target.read().as_ref() {
        Some(Ok(t)) => t.title.clone(),
        _ => "Syllabus".to_string(),
    };

    let body = match target.read().clone() {
        None => rsx! {
            Card { Skeleton { height: 48, lines: 3 } }
        },
        Some(Err(e)) => {
            let message = match e {
                SyllabusError::Offline => {
                    "Not downloaded yet. Connect once to fetch it.".to_string()
                }
                SyllabusError::NotListed => {
                    "The portal doesn't list a syllabus for this course.".to_string()
                }
                other => format!("{other:?}"),
            };
            rsx! {
                EmptyState {
                    icon: IconName::FileText,
                    title: "Couldn't open the syllabus",
                    message,
                    tone: Tone::Danger,
                    action_label: "Retry",
                    on_action: move |()| load(),
                }
            }
        }
        Some(Ok(t)) => {
            let path = t.path.to_string_lossy().to_string();
            let pin_key = key.clone();
            rsx! {
                Stack { gap: Space::Md,
                    if t.outdated {
                        Banner {
                            tone: Tone::Warning,
                            message: "Older copy — couldn't fetch the update",
                        }
                    }
                    Card { padded: false,
                        ListRow {
                            title: "Keep offline",
                            subtitle: "Never removed from this device",
                            trailing: rsx! {
                                Switch {
                                    checked: pinned,
                                    label: "Keep offline",
                                    onchange: move |on| state.set_pinned(pin_key.clone(), on),
                                }
                            },
                        }
                    }
                    Button {
                        label: "Open with…",
                        full_width: true,
                        onclick: move |_| {
                            if webbrowser::open(&path).is_err() {
                                toast.show("No app found to open PDFs", Tone::Danger);
                            }
                        },
                    }
                }
            }
        }
    };

    rsx! {
        Screen {
            header: rsx! { TopBar { title, back: true } },
            {body}
        }
    }
}
