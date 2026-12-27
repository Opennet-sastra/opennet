//! Settings → Notifications → Check campus sharing: the checklist from
//! `background::campus_health`, each failed item with a button that fixes it.

use std::time::Duration;

use dioxus::prelude::*;

use crate::background::campus;
use crate::background::campus_health::{self, Action, Level, Report};
use crate::ui::primitives::{IconName, ListRow};
use crate::ui::theme::Tone;

fn tone(level: Level) -> Tone {
    match level {
        Level::Ok => Tone::Success,
        Level::Info => Tone::Info,
        Level::Warn => Tone::Warning,
        Level::Fail => Tone::Danger,
    }
}

/// Rows inside the notifications card: one status row and, only when
/// something is wrong, a row with a fix for each problem. The checks run
/// when the card opens and again each time the app comes back to the
/// front (after the user fixed something in Android settings).
#[component]
pub fn CampusCheck() -> Element {
    let mut report = use_signal(|| None::<Result<Report, String>>);
    let load = move || {
        spawn(async move {
            let result = campus_health::read_status().await.map(|s| {
                campus_health::diagnose(
                    &s,
                    campus::last_sent().as_ref(),
                    campus::last_error().as_ref(),
                )
            });
            report.set(Some(result));
        });
    };
    use_hook(move || load());
    // Back from Android settings or the permission prompt: check again.
    use_future(move || async move {
        let mut resumed = document::eval(
            "const f = () => { if (!document.hidden) dioxus.send(1); };
             document.addEventListener('visibilitychange', f);
             window.addEventListener('focus', f);",
        );
        while resumed.recv::<i32>().await.is_ok() {
            load();
        }
    });
    let mut act = move |action: Action| {
        campus_health::run_action(action);
        if action == Action::Retry {
            // Registering takes a moment; then show the result.
            spawn(async move {
                tokio::time::sleep(Duration::from_secs(3)).await;
                load();
            });
        }
    };

    match report() {
        None => rsx! {
            ListRow { title: "Campus sharing", value: "Checking…", leading: IconName::Map }
        },
        Some(Err(message)) => rsx! {
            ListRow {
                title: "Campus sharing",
                subtitle: message,
                value: "Unknown",
                status_tone: Tone::Warning,
                leading: IconName::Alert,
            }
        },
        Some(Ok(r)) => rsx! { ReportRows { report: r, on_action: move |a| act(a) } },
    }
}

/// One status row ("Working" / "Needs attention"), then a row for each check
/// that is not OK, with the button that fixes it. Checks that are fine are
/// not listed.
#[component]
pub(crate) fn ReportRows(report: Report, on_action: EventHandler<Action>) -> Element {
    let fine = !report.needs_attention();
    rsx! {
        ListRow {
            title: "Campus sharing",
            value: if fine { "Working" } else { "Needs attention" },
            status_tone: if fine { Tone::Success } else { Tone::Warning },
            leading: if fine { IconName::Check } else { IconName::Alert },
        }
        for c in report.problems() {
            if let Some(action) = c.action {
                ListRow {
                    key: "{c.title}",
                    title: c.title.clone(),
                    subtitle: c.detail.clone(),
                    status_tone: tone(c.level),
                    value: action.label(),
                    chevron: true,
                    onclick: move |_| on_action.call(action),
                }
            } else {
                ListRow {
                    key: "{c.title}",
                    title: c.title.clone(),
                    subtitle: c.detail.clone(),
                    status_tone: tone(c.level),
                    value: "Problem",
                }
            }
        }
    }
}
