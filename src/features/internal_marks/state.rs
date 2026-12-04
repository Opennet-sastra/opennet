//! Reactive internal-marks state and the "new marks" toast hook.

use std::collections::{HashMap, HashSet};

use dioxus::prelude::*;
use sastrakit::{Event, Resource, Sastrakit};

use super::logic::changes;
use super::model::{CourseMarks, WhatIf};
use super::service;
use crate::features::auth::use_auth;
use crate::ui::layout::toast_host::use_toast;
use crate::ui::theme::Tone;

/// Handles the marks UI reads; `Copy` so sections can take it by value.
#[derive(Clone, Copy)]
pub struct MarksState {
    pub courses: Memo<Vec<CourseMarks>>, // recomputed when sastrakit syncs
    pub expanded: Signal<Option<String>>, // course code with its calculators open
    pub what_if: Signal<HashMap<String, WhatIf>>,
    pub cia_target: Signal<HashMap<String, u8>>, // per-course target internal for the planner
    pub unseen: Signal<HashSet<String>>,         // course codes with new marks not yet viewed
    pub version: Signal<u32>,                    // bumped after each marks sync
}

/// Create screen state from the shared portal signal.
pub fn use_marks_state(portal: Sastrakit) -> MarksState {
    // Bumped whenever a sync touches the marks, so the memo re-reads the cache.
    let mut version = use_signal(|| 0_u32);
    let listener = portal.clone();
    use_hook(move || {
        let mut events = listener.subscribe();
        spawn(async move {
            use tokio::sync::broadcast::error::RecvError;
            loop {
                match events.recv().await {
                    Ok(Event::ResourceUpdated {
                        resource: Resource::InternalMarks,
                        ..
                    }) => *version.write() += 1,
                    Ok(_) | Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => break,
                }
            }
        })
    });

    let reader = portal.clone();
    let courses = use_memo(move || {
        let _ = version();
        service::courses(&reader)
    });

    let what_if = use_signal(service::load_what_if);
    // Persist on every edit; the file is tiny.
    use_effect(move || service::save_what_if(&what_if.read()));

    // Shared set from `use_new_marks_toasts` when mounted; else a local one.
    let local = use_signal(HashSet::<String>::new);
    let unseen = try_use_context::<Signal<HashSet<String>>>().unwrap_or(local);

    MarksState {
        courses,
        expanded: use_signal(|| None),
        what_if,
        cia_target: use_signal(HashMap::new),
        unseen,
        version,
    }
}

/// App-level hook (mount once under the shell, not in the screen, so toasts fire on any tab):
/// subscribes via `service::subscribe_changes`, shows `logic::changes::toast_message` with
/// `crate::ui::layout::use_toast().show(msg, Tone::Info)`, and adds codes to the shared
/// `unseen` set provided through context. Drops the subscription on unmount.
pub fn use_new_marks_toasts() -> Signal<HashSet<String>> {
    let auth = use_auth();
    let toast = use_toast();
    let unseen = use_context_provider(|| Signal::new(HashSet::<String>::new()));

    use_hook(move || {
        let kit = auth.kit()?;
        let mut unseen = unseen;
        Some(std::rc::Rc::new(service::subscribe_changes(
            &kit,
            move |list| {
                if let Some(msg) = changes::toast_message(&list) {
                    toast.show(msg, Tone::Info);
                }
                unseen.write().extend(changes::unseen_courses(&list));
            },
        )))
    });
    unseen
}

/// Clear "new" badges once the marks screen has been shown.
pub fn mark_seen(mut unseen: Signal<HashSet<String>>) {
    if !unseen.peek().is_empty() {
        unseen.write().clear();
    }
}

/// Pull-to-refresh: ask sastrakit to sync marks now (it owns retries/priority).
pub async fn refresh(portal: Sastrakit) {
    service::sync_now(&portal).await;
}
