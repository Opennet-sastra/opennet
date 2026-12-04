//! One course: `ListRow` title = course name, subtitle = code, kind when
//! known, trailing offline badge.

use dioxus::prelude::*;

use crate::features::syllabus::model::{CourseKind, OfflineStatus, Retention, SyllabusRow};
use crate::ui::primitives::{Badge, Button, ButtonSize, ButtonVariant, ListRow, ProgressRing};
use crate::ui::theme::Tone;

/// Trailing element by status: Ready → "Offline" (Success tone, "Kept" when
/// pinned); NotDownloaded → Download button; Downloading → `ProgressRing`;
/// UpdateAvailable → "Update" (Info); Failed → Retry; Unavailable →
/// disabled row "Not on portal".
#[component]
pub fn CourseRow(
    row: SyllabusRow,
    on_open: EventHandler<()>,
    on_download: EventHandler<()>,
) -> Element {
    let kind = match row.kind {
        Some(CourseKind::Theory) => Some("Theory"),
        Some(CourseKind::Lab) => Some("Lab"),
        None => None,
    };
    let subtitle = [
        Some(row.course.code.as_str()).filter(|c| !c.is_empty()),
        kind,
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ");
    let kept = row.retention == Some(Retention::Pinned);
    let title = row.course.name.clone();
    let initial = title
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default();

    let (trailing, disabled) = match &row.status {
        OfflineStatus::Ready => (
            rsx! {
                Badge { label: if kept { "Kept" } else { "Offline" }, tone: Tone::Success }
            },
            false,
        ),
        OfflineStatus::UpdateAvailable => (
            rsx! {
                Badge { label: "Update", tone: Tone::Info }
            },
            false,
        ),
        OfflineStatus::NotDownloaded => (
            rsx! {
                Button {
                    label: "Download",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |e: MouseEvent| {
                        e.stop_propagation();
                        on_download.call(());
                    },
                }
            },
            false,
        ),
        OfflineStatus::Downloading { received, total } => {
            #[allow(clippy::cast_precision_loss)]
            let value = total.filter(|t| *t > 0).map_or(0.0, |t| {
                (*received as f32 / t as f32 * 100.0).clamp(0.0, 100.0)
            });
            (
                rsx! {
                    ProgressRing { value, size: 32, {rsx! {}} }
                },
                false,
            )
        }
        OfflineStatus::Failed { .. } => (
            rsx! {
                Button {
                    label: "Retry",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |e: MouseEvent| {
                        e.stop_propagation();
                        on_download.call(());
                    },
                }
            },
            false,
        ),
        OfflineStatus::Unavailable => (
            rsx! {
                Badge { label: "Not on portal", tone: Tone::Neutral }
            },
            true,
        ),
    };

    rsx! {
        ListRow {
            title,
            subtitle,
            initial,
            trailing,
            chevron: false,
            disabled,
            onclick: move |_| on_open.call(()),
        }
    }
}
