//! Hostel attendance screen: last check-in, then month sections; pull to refresh.

use dioxus::prelude::*;

use super::details_header::HostelHeader;
use super::month_section::HostelMonthSection;
use crate::features::attendance::hostel::logic::{group_by_month, latest};
use crate::features::attendance::hostel::state::{refresh, use_hostel_state};
use crate::features::attendance::semester_progress::service::today;
use crate::features::attendance::state::LoadState;
use crate::features::student_details::use_details;
use crate::ui::layout::{Screen, TopBar};
use crate::ui::primitives::{Banner, Card, EmptyState, IconName, Skeleton, Stack};
use crate::ui::theme::{Space, Tone};

/// Route target from Home. Loading -> Skeleton rows; empty -> EmptyState
/// ("No hostel check-ins yet"); day scholar (no details) -> EmptyState.
#[component]
pub fn HostelAttendanceScreen() -> Element {
    let details_pref = use_details();
    let state = use_hostel_state();
    let residence_known_day = details_pref
        .get()
        .and_then(|d| d.residence)
        .is_some_and(|r| r == sastrakit::Residence::DayScholar);
    let hostel = (state.details)();
    let is_day_scholar = hostel.is_none() && residence_known_day;
    let load = (state.load)();
    let log = (state.log)();
    let groups = group_by_month(&log);
    let refreshing = matches!(load, LoadState::Loading | LoadState::Refreshing) && !log.is_empty();

    let body = if is_day_scholar {
        rsx! {
            EmptyState {
                icon: IconName::Building,
                title: "No hostel record",
                message: "Hostel attendance is only for hostel residents. You are set as a day scholar in Account.",
            }
        }
    } else if log.is_empty() && matches!(load, LoadState::Loading | LoadState::Idle) {
        rsx! {
            Stack { gap: Space::Md,
                Card { Skeleton { height: 20, lines: 2 } }
                Card { Skeleton { height: 20, lines: 4 } }
            }
        }
    } else if log.is_empty() {
        let failed = matches!(load, LoadState::Failed(_));
        let (title, message) = if failed {
            (
                "Couldn't load hostel attendance",
                "Check your connection and try again.",
            )
        } else {
            (
                "No hostel check-ins yet",
                "Check-ins appear here once the hostel posts them.",
            )
        };
        rsx! {
            Stack { gap: Space::Md,
                HostelHeader { details: hostel.clone(), today: today() }
                EmptyState {
                    icon: IconName::Building,
                    title,
                    message,
                    tone: if failed { Tone::Danger } else { Tone::Neutral },
                    action_label: "Retry",
                    on_action: move |()| {
                        spawn(refresh(state));
                    },
                }
            }
        }
    } else {
        rsx! {
            Stack { gap: Space::Md,
                if (state.log_error)().is_some() {
                    Banner {
                        tone: Tone::Warning,
                        icon: IconName::Alert,
                        message: "Couldn't refresh. Showing the last saved check-ins.",
                        action_label: "Retry",
                        on_action: move |()| {
                            spawn(refresh(state));
                        },
                    }
                }
                HostelHeader { details: hostel.clone(), latest: latest(&log, today()).cloned(), today: today() }
                for group in groups {
                    HostelMonthSection {
                        key: "{group.year}-{group.month}",
                        group,
                        today: today(),
                    }
                }
            }
        }
    };

    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Hostel attendance", back: true } },
            refreshing,
            on_refresh: move |()| {
                if !matches!((state.load)(), LoadState::Loading | LoadState::Refreshing) {
                    spawn(refresh(state));
                }
            },
            {body}
        }
    }
}
