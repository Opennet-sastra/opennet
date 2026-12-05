//! Course syllabus list: my current courses, then any other portal rows.

use dioxus::prelude::*;

use super::course_row::CourseRow;
use crate::features::syllabus::model::OfflineStatus;
use crate::features::syllabus::state::{use_syllabus, LoadState};
use crate::ui::layout::{use_toast, Screen, TopBar};
use crate::ui::primitives::{Banner, Card, EmptyState, IconName, Section, Skeleton, Stack};
use crate::ui::theme::{Space, Tone};

/// `Screen` + `TopBar` ("Syllabus"), a state switch over `LoadState`
/// (Skeleton rows / EmptyState "No syllabus listed"), then a `Section` of
/// `CourseRow`s. Tapping a stored row opens the file in the system viewer;
/// a missing file toasts "Not downloaded yet" (or downloads when online).
#[component]
pub fn SyllabusScreen() -> Element {
    let state = use_syllabus();
    let toast = use_toast();

    let rows = state.rows.read().clone();
    let (mine, other): (Vec<_>, Vec<_>) = rows.into_iter().partition(|r| r.is_current);
    let load = state.load.read().clone();
    let refreshing = matches!(
        load,
        LoadState::Ready {
            refreshing: true,
            ..
        }
    );

    let render = |list: Vec<crate::features::syllabus::model::SyllabusRow>| {
        rsx! {
            Card { padded: false,
                for row in list {
                    {
                        let open_key = row.key.clone();
                        let dl_key = row.key.clone();
                        let stored = matches!(
                            row.status,
                            OfflineStatus::Ready | OfflineStatus::UpdateAvailable
                        );
                        rsx! {
                            CourseRow {
                                key: "{row.key.0}",
                                row,
                                on_open: move |()| {
                                    if stored {
                                        let key = open_key.clone();
                                        spawn(async move {
                                            match state.open(key).await {
                                                Ok(t) => {
                                                    if webbrowser::open(&t.path.to_string_lossy()).is_err() {
                                                        toast.show("Couldn't open the file", Tone::Danger);
                                                    }
                                                }
                                                Err(_) => toast.show("Couldn't open the syllabus", Tone::Danger),
                                            }
                                        });
                                    } else {
                                        toast.show("Not downloaded yet", Tone::Neutral);
                                    }
                                },
                                on_download: move |()| state.download(dl_key.clone()),
                            }
                        }
                    }
                }
            }
        }
    };

    let body = match load {
        LoadState::Loading => rsx! {
            Card { Skeleton { height: 48, lines: 5 } }
        },
        LoadState::Failed(e) => rsx! {
            EmptyState {
                icon: IconName::Book,
                title: "Couldn't load syllabi",
                pull_hint: true,
                message: format!("Connect once to download syllabi. ({e:?})"),
                tone: Tone::Danger,
                action_label: "Retry",
                on_action: move |()| state.refresh(),
            }
        },
        LoadState::Ready { last_error, .. } => {
            if mine.is_empty() && other.is_empty() {
                rsx! {
                    EmptyState {
                        icon: IconName::Book,
                        title: "No syllabus listed",
                        pull_hint: true,
                        message: "The portal hasn't published syllabi for this semester yet.",
                        action_label: "Refresh",
                        on_action: move |()| state.refresh(),
                    }
                }
            } else {
                rsx! {
                    Stack { gap: Space::Md,
                        if last_error.is_some() {
                            Banner {
                                tone: Tone::Warning,
                                message: "Couldn't refresh · showing saved syllabi",
                                action_label: "Retry",
                                on_action: move |()| state.refresh(),
                            }
                        }
                        if !mine.is_empty() {
                            Section { title: "This semester", {render(mine)} }
                        }
                        if !other.is_empty() {
                            Section { title: "Other", {render(other)} }
                        }
                    }
                }
            }
        }
    };

    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Syllabus", back: true } },
            refreshing,
            on_refresh: move |()| state.refresh(),
            {body}
        }
    }
}
