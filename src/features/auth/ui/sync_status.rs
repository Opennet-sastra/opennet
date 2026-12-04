//! Debug screen: what the last sync stored, per resource.

use dioxus::prelude::*;
use sastrakit::Sastrakit;

use crate::features::auth::{timing, use_auth};
use crate::ui::layout::{Screen, TopBar};
use crate::ui::primitives::{
    Banner, Button, ButtonVariant, Card, EmptyState, IconName, ListRow, Stack,
};
use crate::ui::theme::{Space, Tone};

/// One resource: name, last status, stored row count.
#[derive(Clone, PartialEq)]
struct StatusRow {
    resource: String,
    status: String,
    rows: String,
}

fn status_rows(kit: &Sastrakit) -> Vec<StatusRow> {
    kit.sync_status().map_or_else(
        |_| Vec::new(),
        |rows| {
            rows.into_iter()
                .map(|s| StatusRow {
                    resource: s.resource.as_str().to_string(),
                    status: s.last_status.unwrap_or_else(|| "never".into()),
                    rows: s.row_count.map_or_else(|| "-".into(), |n| n.to_string()),
                })
                .collect()
        },
    )
}

/// Reached from Settings. Shows the shared handle's `sync_status` and can run
/// a sync by hand.
#[component]
pub fn SyncStatus() -> Element {
    let auth = use_auth();
    let mut rows = use_signal(Vec::<StatusRow>::new);
    let mut message = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut timing = use_signal(timing::report);

    use_hook(move || {
        if let Some(kit) = auth.kit() {
            rows.set(status_rows(&kit));
        }
    });

    let sync_now = move |_| {
        let Some(kit) = auth.kit() else { return };
        busy.set(true);
        message.set(None);
        spawn(async move {
            let text = match kit
                .sync(crate::features::auth::service::general_sync(&kit, true))
                .await
            {
                Ok(r) => format!(
                    "Sync done: {} updated, {} failed, {} skipped",
                    r.updated.len(),
                    r.failed.len(),
                    r.skipped.len()
                ),
                Err(e) => format!("Sync failed: {e}"),
            };
            rows.set(status_rows(&kit));
            timing.set(timing::report());
            message.set(Some(text));
            busy.set(false);
        });
    };

    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Sync status", back: true } },
            Stack { gap: Space::Md,
                Button { label: "Sync now", full_width: true, loading: busy(), onclick: sync_now }
                if let Some(message) = message() {
                    Banner { tone: Tone::Info, message }
                }
                TimingCard { report: timing(), on_reload: move |()| timing.set(timing::report()) }
                if rows().is_empty() {
                    EmptyState {
                        icon: IconName::Info,
                        title: "Nothing synced yet",
                        message: "Sign in and run a sync to see stored resources.",
                    }
                } else {
                    Card { padded: false,
                        for row in rows() {
                            ListRow {
                                key: "{row.resource}",
                                title: row.resource.clone(),
                                subtitle: row.status.clone(),
                                value: row.rows.clone(),
                            }
                        }
                    }
                }
            }
        }
    }
}

fn secs(ms: u128) -> String {
    #[allow(clippy::cast_precision_loss)] // display only
    let s = ms as f64 / 1000.0;
    format!("{s:.1} s")
}

/// TEMPORARY (see `timing`): how long each item of the last sync took,
/// slowest first.
#[component]
fn TimingCard(report: timing::Report, on_reload: EventHandler<()>) -> Element {
    let mut entries = report.entries.clone();
    entries.sort_by_key(|e| std::cmp::Reverse(e.ms));
    let total = match (report.total_ms, entries.is_empty()) {
        (Some(ms), _) => format!("Total {}", secs(ms)),
        (None, false) => "Sync running…".to_owned(),
        (None, true) => "No sync timed yet. Tap Sync now.".to_owned(),
    };
    rsx! {
        Card { padded: false,
            ListRow { title: "Sync timing (temporary)", subtitle: total }
            if let Some(ms) = report.login_ms {
                ListRow { title: "Login + captcha", value: secs(ms) }
            }
            for e in entries {
                ListRow {
                    key: "{e.resource}",
                    title: e.resource.clone(),
                    subtitle: if e.ok { "ok" } else { "failed" },
                    value: secs(e.ms),
                }
            }
        }
        Button {
            label: "Reload timings",
            variant: ButtonVariant::Ghost,
            full_width: true,
            onclick: move |_| on_reload.call(()),
        }
    }
}
