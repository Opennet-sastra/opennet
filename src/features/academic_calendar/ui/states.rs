//! Non-data states: no track chosen, loading, failed, stale banner.

use dioxus::prelude::*;

use crate::features::academic_calendar::logic::format::ago_label;
use crate::features::academic_calendar::service::CalendarError;
use crate::ui::theme::Radius;
use crate::ui::{Banner, Card, EmptyState, Grid, IconName, Skeleton, Stack, Tone};

/// First run: "Choose your programme" + button opening the track sheet.
#[component]
pub fn NeedsTrack(on_pick: EventHandler<()>) -> Element {
    rsx! {
        EmptyState {
            icon: IconName::Calendar,
            title: "Choose your programme",
            message: "Each programme follows its own academic calendar.",
            action_label: "Choose programme",
            on_action: move |()| on_pick.call(()),
        }
    }
}

/// Grid-shaped skeleton (header row + 5 week rows) and two detail rows.
#[component]
pub fn CalendarLoading() -> Element {
    rsx! {
        Stack {
            Card {
                Grid { columns: 7, gap: crate::ui::Space::Xs,
                    for i in 0..42 {
                        Skeleton { key: "{i}", height: 40, radius: Radius::Full }
                    }
                }
            }
            Card {
                Skeleton { lines: 3 }
            }
        }
    }
}

/// Title, message and whether a retry can help.
fn failure_text(error: &CalendarError) -> (&'static str, &'static str, bool) {
    match error {
        CalendarError::NotConfigured => (
            "Calendar isn't available in this build",
            "This version of the app has no calendar service configured.",
            false,
        ),
        CalendarError::Offline => (
            "You're offline",
            "Connect to the internet to download the calendar.",
            true,
        ),
        CalendarError::Http(..) | CalendarError::Parse(_) | CalendarError::Storage(_) => (
            "Couldn't load the calendar",
            "Something went wrong while loading it. Try again in a moment.",
            true,
        ),
    }
}

/// No cache and the fetch failed: message per error kind + Retry.
#[component]
pub fn CalendarFailed(error: CalendarError, on_retry: EventHandler<()>) -> Element {
    let (title, message, can_retry) = failure_text(&error);
    rsx! {
        EmptyState {
            icon: IconName::Offline,
            tone: Tone::Danger,
            title,
            message,
            action_label: if can_retry { Some("Retry".to_string()) } else { None },
            on_action: if can_retry { Some(on_retry) } else { None },
        }
    }
}

/// Cached data shown but refresh failed: Warning banner with last update.
#[component]
pub fn StaleBanner(error: CalendarError, fetched_at: i64) -> Element {
    let _ = &error;
    let age = ago_label(fetched_at, chrono::Utc::now().timestamp());
    rsx! {
        Banner {
            tone: Tone::Warning,
            message: "Couldn't refresh · updated {age}",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_missing_config_has_no_retry() {
        assert!(!failure_text(&CalendarError::NotConfigured).2);
        assert!(failure_text(&CalendarError::Offline).2);
        assert!(failure_text(&CalendarError::Http(500, "x".into())).2);
        assert!(failure_text(&CalendarError::Storage("x".into())).2);
    }
}
