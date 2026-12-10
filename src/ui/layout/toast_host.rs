//! Toast queue context + the overlay that renders it.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::ui::primitives::Toast;
use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// Queued toast.
#[derive(Clone, Debug, PartialEq)]
pub struct ToastMsg {
    pub id: u64,
    pub message: String,
    pub tone: Tone,
}

/// Handle returned by `use_toast`.
#[derive(Clone, Copy, PartialEq)]
pub struct ToastHandle {
    queue: Signal<Vec<ToastMsg>>,
}

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

impl ToastHandle {
    /// Creates the queue; provided once by `AppRoot`.
    pub(crate) fn new() -> Self {
        Self {
            queue: Signal::new(Vec::new()),
        }
    }

    /// Enqueues a message; auto-dismissed after `DURATION_MS` (one at a time,
    /// so each toast's timer starts when it becomes visible).
    pub fn show(&self, message: impl Into<String>, tone: Tone) {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let mut queue = self.queue;
        queue.write().push(ToastMsg {
            id,
            message: message.into(),
            tone,
        });
    }

    /// Removes a toast early (tap).
    pub fn dismiss(&self, id: u64) {
        let mut queue = self.queue;
        queue.write().retain(|t| t.id != id);
    }
}

/// Visible time per toast.
pub const DURATION_MS: u64 = 2_500;
/// Warnings and errors carry a reason worth reading: a little longer.
pub const PROBLEM_DURATION_MS: u64 = 4_000;

/// Long messages stay up long enough to read (about 15 characters a
/// second), up to 10 seconds; a tap dismisses them sooner.
fn visible_ms(tone: Tone, message: &str) -> u64 {
    let base = match tone {
        Tone::Warning | Tone::Danger => PROBLEM_DURATION_MS,
        _ => DURATION_MS,
    };
    let reading = message.chars().count() as u64 * 65;
    base.max(reading).min(10_000)
}

/// Returns the toast handle from context.
pub fn use_toast() -> ToastHandle {
    use_context::<ToastHandle>()
}

/// Renders the oldest queued toast above the tab bar (one at a time,
/// `aria-live=polite`) and dismisses it after `DURATION_MS`.
#[component]
pub fn ToastHost() -> Element {
    let toasts = use_toast();
    let current = toasts.queue.read().first().cloned();
    let current_id = current.as_ref().map(|t| t.id);
    let duration = current
        .as_ref()
        .map_or(DURATION_MS, |t| visible_ms(t.tone, &t.message));

    // Restart the timer whenever the visible toast changes.
    use_effect(use_reactive!(|current_id, duration| {
        if let Some(id) = current_id {
            spawn(async move {
                tokio::time::sleep(Duration::from_millis(duration)).await;
                toasts.dismiss(id);
            });
        }
    }));

    rsx! {
        div { class: "ui-toast-host", "aria-live": "polite",
            if let Some(t) = current {
                Toast {
                    key: "{t.id}",
                    message: t.message.clone(),
                    tone: t.tone,
                    on_dismiss: move |()| toasts.dismiss(t.id),
                }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-toast-host{position:absolute;left:0;right:0;bottom:var(--m-toast-offset);display:flex;justify-content:center;pointer-events:none;z-index:20;padding:0 var(--space-lg)}\
.ui-shell--detail .ui-toast-host{bottom:calc(var(--space-lg) + var(--safe-bottom))}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_messages_stay_longer() {
        assert_eq!(visible_ms(Tone::Info, "Saved."), DURATION_MS);
        assert_eq!(
            visible_ms(Tone::Danger, "No internet."),
            PROBLEM_DURATION_MS
        );
        assert_eq!(visible_ms(Tone::Info, &"x".repeat(100)), 6_500);
        assert_eq!(visible_ms(Tone::Warning, &"x".repeat(400)), 10_000);
    }
}
