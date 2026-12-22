//! Notices above the content.

use dioxus::prelude::*;

use crate::features::fees::model::DemandStatus;
use crate::features::fees::service::FeeError;
use crate::features::fees::state::use_fees;
use crate::ui::layout::Route;
use crate::ui::primitives::{Banner, IconName};
use crate::ui::theme::Tone;

/// "03 Dec, 14:05" in local time.
fn when(unix: i64) -> String {
    chrono::DateTime::from_timestamp(unix, 0).map_or_else(
        || "an earlier sync".to_string(),
        |t| {
            t.with_timezone(&chrono::Local)
                .format("%d %b, %H:%M")
                .to_string()
        },
    )
}

/// Fees due within two days or overdue (`fees::reminder`): Danger when
/// overdue, else Warning. `link`: adds a "View fees" action (Home).
#[component]
pub fn FeeReminderBanner(#[props(default)] link: bool) -> Element {
    let (state, _) = use_fees();
    let reminder = state.snapshot.read().as_ref().and_then(|s| {
        crate::features::fees::reminder::reminder(s, crate::features::fees::service::today_ist())
    });
    let Some(r) = reminder else {
        return rsx! {};
    };
    let message = format!("{}. {}", r.title, r.body);
    let tone = if r.overdue {
        Tone::Danger
    } else {
        Tone::Warning
    };
    rsx! {
        if link {
            Banner {
                tone,
                icon: IconName::Alert,
                message,
                action_label: "View fees",
                on_action: move |()| {
                    navigator().push(Route::Fees {});
                },
            }
        } else {
            Banner { tone, icon: IconName::Alert, message }
        }
    }
}

/// Banner per condition: NotSupportedYet (Info), SessionExpired (Danger,
/// "Log in"), Offline/Parse with cache shown (Warning, "Showing data from
/// <time>"), any Processing demand (Info, "Payment being verified").
#[component]
pub fn FeeBanners() -> Element {
    let (state, _) = use_fees();
    let error = state.stale_error.read().clone();
    let (processing, fetched_at) = state.snapshot.read().as_ref().map_or((false, 0), |s| {
        (
            s.demands
                .iter()
                .any(|d| d.status == DemandStatus::Processing),
            s.fetched_at_unix,
        )
    });
    rsx! {
        match error {
            Some(FeeError::NotSupportedYet) => rsx! {
                Banner {
                    tone: Tone::Info,
                    icon: IconName::Info,
                    message: "Fee details are not available for your account yet.",
                }
            },
            Some(FeeError::SessionExpired) => rsx! {
                Banner {
                    tone: Tone::Danger,
                    icon: IconName::Alert,
                    message: "Your portal session expired. Showing saved fee data.",
                    action_label: "Log in",
                    on_action: move |()| {
                        navigator().push(Route::Login {});
                    },
                }
            },
            Some(FeeError::Offline | FeeError::Parse(_)) => rsx! {
                Banner {
                    tone: Tone::Warning,
                    icon: IconName::Alert,
                    message: format!("Couldn't refresh. Showing data from {}.", when(fetched_at)),
                }
            },
            None => rsx! {},
        }
        if processing {
            Banner {
                tone: Tone::Info,
                icon: IconName::Info,
                message: "Payment being verified. It will clear once the bank confirms.",
            }
        }
    }
}
