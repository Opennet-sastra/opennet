//! One hostel check-in row.

use dioxus::prelude::*;

use crate::features::attendance::hostel::logic::{format_time_12h, month_short};
use crate::features::attendance::hostel::model::{HostelLogEntry, HostelStatus};
use crate::ui::primitives::ListRow;
use crate::ui::theme::Tone;

/// Label and tone of a status: In (success), Absent (danger), Permission
/// (info), or the portal's own label in neutral.
pub fn status_label(entry: &HostelLogEntry) -> (String, Tone) {
    match entry.status {
        HostelStatus::Present => ("In".to_string(), Tone::Success),
        HostelStatus::Absent => ("Absent".to_string(), Tone::Danger),
        HostelStatus::Permission => ("Permission".to_string(), Tone::Info),
        HostelStatus::Other => (entry.raw_status.clone(), Tone::Neutral),
    }
}

/// Date, log time and the status (success / danger / info for Permission / neutral).
#[component]
pub fn HostelLogRow(entry: HostelLogEntry) -> Element {
    let (label, tone) = status_label(&entry);
    let title = format!("{:02} {}", entry.date.day, month_short(entry.date.month));
    let subtitle = if entry.log_time.is_empty() {
        "—".to_string()
    } else {
        format_time_12h(&entry.log_time)
    };
    rsx! {
        ListRow {
            title,
            subtitle,
            value: label,
            status_tone: tone,
        }
    }
}
