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

impl StatusRow {
    fn is_ok(&self) -> bool {
        matches!(self.status.to_lowercase().as_str(), "ok" | "success")
    }

    fn badge(&self) -> String {
        if self.is_ok() {
            "OK".to_owned()
        } else if self.status == "never" {
            "Never".to_owned()
        } else {
            "Failed".to_owned()
        }
    }

    fn tone(&self) -> Tone {
        if self.is_ok() {
            Tone::Success
        } else if self.status == "never" {
            Tone::Neutral
        } else {
            Tone::Danger
        }
    }

    fn detail(&self) -> String {
        match (self.status.as_str(), self.rows.as_str()) {
            ("never", _) => "Not synced yet".to_owned(),
            (_, "-") => "Stored".to_owned(),
            (_, n) => format!("Stored, {n} rows"),
        }
    }
}

/// "`internal_marks`" -> "Internal marks".
fn label(resource: &str) -> String {
    let spaced = resource.replace(['_', '-'], " ");
    let mut chars = spaced.chars();
    chars.next().map_or_else(String::new, |c| {
        c.to_uppercase()
            .chain(chars.flat_map(char::to_lowercase))
            .collect()
    })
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

/// Reached from Developer tools. Shows the shared handle's `sync_status` and can run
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
            let options = crate::features::auth::service::general_sync(&kit, true);
            let text = match crate::core::sync_worker::sync(&kit, options).await {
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
                                title: label(&row.resource),
                                subtitle: row.detail(),
                                leading: if row.is_ok() { IconName::Check } else { IconName::Alert },
                                value: row.badge(),
                                status_tone: row.tone(),
                            }
                        }
                    }
                }
                TimingCard { report: timing(), on_reload: move |()| timing.set(timing::report()) }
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

#[cfg(test)]
mod tests {
    use super::label;

    #[test]
    fn labels_resources() {
        assert_eq!(label("internal_marks"), "Internal marks");
        assert_eq!(label("attendance"), "Attendance");
    }
}
