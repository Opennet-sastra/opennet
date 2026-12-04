//! Notices above the table: "Couldn't refresh" (Warning) and session
//! expired (Danger, "Log in").

use dioxus::prelude::*;

use crate::features::exam_schedule::service::ExamScheduleError;
use crate::features::exam_schedule::state::{refresh, use_exam_schedule};
use crate::ui::layout::Route;
use crate::ui::{Banner, Tone};

/// Renders zero or one `Banner` from `stale_error`.
#[component]
pub fn ExamBanners() -> Element {
    let (state, _) = use_exam_schedule();
    match (state.stale_error)() {
        None => rsx! {},
        Some(ExamScheduleError::NoSession) => rsx! {
            Banner {
                tone: Tone::Danger,
                message: "Your session expired. Log in to refresh the schedule.",
                action_label: "Log in",
                on_action: move |()| {
                    navigator().push(Route::Login {});
                },
            }
        },
        Some(_) => rsx! {
            Banner {
                tone: Tone::Warning,
                message: "Couldn't refresh. Showing the last saved schedule.",
                action_label: "Retry",
                on_action: move |()| {
                    spawn(refresh(state));
                },
            }
        },
    }
}
