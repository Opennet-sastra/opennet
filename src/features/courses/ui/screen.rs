//! Courses screen: this semester's registered courses in one card.

use dioxus::prelude::*;

use crate::features::auth::use_auth;
use crate::features::courses::service;
use crate::features::syllabus::service as syllabus;
use crate::ui::layout::{Route, Screen, TopBar};
use crate::ui::primitives::{
    Banner, Card, EmptyState, IconName, ListRow, Section, Skeleton, Stack,
};
use crate::ui::theme::{Space, Tone};

/// Reads the cached courses at once; syncs only when the cache is empty or
/// the user retries / pulls to refresh.
/// States: Loading (Skeleton), Ready, stale (content + warning Banner),
/// Failed with no cache (`EmptyState` + Retry), no rows (`EmptyState`).
#[component]
pub fn CoursesScreen() -> Element {
    let auth = use_auth();
    let mut rows = use_signal(Vec::new);
    let mut stored = use_signal(std::collections::HashMap::new);
    let mut syncing = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);

    let mut load = move |force: bool| {
        let Some(kit) = auth.kit() else {
            error.set(Some("Your portal session isn't available.".into()));
            return;
        };
        match service::read(&kit) {
            Ok(r) => rows.set(r),
            Err(e) => error.set(Some(e)),
        }
        stored.set(syllabus::index(&kit));
        if !force && !rows.peek().is_empty() {
            return;
        }
        syncing.set(true);
        spawn(async move {
            let result = service::refresh(&kit).await;
            if let Ok(r) = service::read(&kit) {
                rows.set(r);
            }
            // sastrakit downloads new syllabi right after a Courses sync.
            stored.set(syllabus::index(&kit));
            error.set(match result {
                Err(e) => Some(e),
                Ok(()) if service::last_failed(&kit) => Some("The last refresh failed.".into()),
                Ok(()) => None,
            });
            syncing.set(false);
        });
    };
    use_hook(move || load(false));

    let has_rows = !rows.read().is_empty();
    let body = if !has_rows && syncing() {
        rsx! {
            Card { Skeleton { height: 48, lines: 5 } }
        }
    } else if !has_rows {
        let failed = error().is_some();
        rsx! {
            EmptyState {
                icon: IconName::Book,
                title: if failed { "Couldn't load courses" } else { "No courses yet" },
                pull_hint: true,
                message: error().unwrap_or_else(|| "Your registered courses will show here once they are synced.".into()),
                tone: if failed { Tone::Danger } else { Tone::Neutral },
                action_label: "Retry",
                on_action: move |()| load(true),
            }
        }
    } else {
        rsx! {
            Stack { gap: Space::Md,
                if error().is_some() {
                    Banner {
                        tone: Tone::Warning,
                        message: "Couldn't refresh · showing saved courses",
                        action_label: "Retry",
                        on_action: move |()| load(true),
                    }
                }
                Section { title: "This semester",
                    Card { padded: false,
                        for c in rows.read().iter() {
                            ListRow {
                                key: "{c.course_code}",
                                title: c.course_title.clone().unwrap_or_else(|| c.course_code.clone()),
                                subtitle: service::subtitle(c),
                                initial: service::initial(c),
                                value: stored.read().contains_key(&c.course_code).then(|| "Syllabus".to_string()),
                                chevron: true,
                                onclick: {
                                    let code = c.course_code.clone();
                                    move |_| {
                                        navigator().push(Route::CourseSyllabus { code: code.clone() });
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
    };

    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Courses", back: true } },
            refreshing: syncing() && has_rows,
            on_refresh: move |()| {
                if !*syncing.peek() {
                    load(true);
                }
            },
            {body}
        }
    }
}
