//! Internal marks screen: `Screen` with pull-to-refresh, one `CourseCard` per course,
//! `MarksEmpty` before the first sync; calls `state::mark_seen` on mount.

use dioxus::prelude::*;
use sastrakit::{Freshness, Resource, Sastrakit};

use super::course_card::CourseCard;
use super::empty::MarksEmpty;
use crate::features::auth::use_auth;
use crate::features::internal_marks::state::{mark_seen, refresh, use_marks_state};
use crate::ui::layout::{Screen, TopBar};
use crate::ui::{Banner, Card, EmptyState, IconName, Skeleton, Space, Stack, Tone};

/// Sastrakit handle as a prop. The router is keyed per account, so a handle
/// never changes under a mounted screen and equality can be constant.
#[derive(Clone)]
struct KitHandle(Sastrakit);

impl PartialEq for KitHandle {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// Route target for Home's internal-marks quick link.
#[component]
pub fn InternalMarksScreen() -> Element {
    let auth = use_auth();
    match auth.kit() {
        Some(kit) => rsx! { MarksLoaded { kit: KitHandle(kit) } },
        None => rsx! {
            Screen {
                header: rsx! { TopBar { title: "Internal marks", back: true } },
                EmptyState {
                    icon: IconName::Alert,
                    title: "Sign in to see marks",
                    message: "Your portal session isn't available.",
                    tone: Tone::Danger,
                }
            }
        },
    }
}

/// Source freshness of the marks table.
fn freshness(kit: &Sastrakit) -> Option<Freshness> {
    kit.sync_status()
        .ok()?
        .into_iter()
        .find(|s| s.resource == Resource::InternalMarks)
        .map(|s| s.freshness)
}

#[component]
fn MarksLoaded(kit: KitHandle) -> Element {
    let kit = kit.0;
    let state = use_marks_state(kit.clone());
    use_context_provider(|| state);
    let mut refreshing = use_signal(|| false);

    // Badges stay for this visit; the shared set is cleared once shown.
    let new_here = use_hook(|| state.unseen.peek().clone());
    use_effect(move || mark_seen(state.unseen));

    let courses = state.courses.read().clone();
    let _ = (state.version)();
    let status = freshness(&kit);
    let failed = status == Some(Freshness::Failed);

    let retry_kit = kit.clone();
    let mut sync = move |portal: Sastrakit| {
        if *refreshing.peek() {
            return;
        }
        refreshing.set(true);
        spawn(async move {
            refresh(portal).await;
            refreshing.set(false);
        });
    };

    let expanded = (state.expanded)();
    let unseen_now = state.unseen.read().clone();

    let body = if courses.is_empty() && (refreshing() || status == Some(Freshness::Never)) {
        rsx! {
            Stack { gap: Space::Md,
                Card { Skeleton { height: 20, lines: 4 } }
                Card { Skeleton { height: 20, lines: 4 } }
            }
        }
    } else if courses.is_empty() {
        rsx! {
            MarksEmpty { failed, on_retry: move |()| sync(retry_kit.clone()) }
        }
    } else {
        let mut open = state.expanded;
        rsx! {
            Stack { gap: Space::Md,
                if failed {
                    Banner {
                        tone: Tone::Warning,
                        message: "Couldn't refresh marks. Showing the last saved copy.",
                    }
                }
                for c in courses {
                    CourseCard {
                        key: "{c.code}",
                        is_new: new_here.contains(&c.code) || unseen_now.contains(&c.code),
                        expanded: expanded.as_deref() == Some(c.code.as_str()),
                        course: c,
                        on_toggle: move |code: String| {
                            let next = if open.peek().as_deref() == Some(code.as_str()) {
                                None
                            } else {
                                Some(code)
                            };
                            open.set(next);
                        },
                    }
                }
            }
        }
    };

    let pull_kit = kit.clone();
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Internal marks", back: true } },
            refreshing: refreshing(),
            on_refresh: move |()| sync(pull_kit.clone()),
            {body}
        }
    }
}
