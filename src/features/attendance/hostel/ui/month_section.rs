//! One month of the hostel log.

use dioxus::prelude::*;

use super::log_row::HostelLogRow;
use crate::features::attendance::hostel::logic::{month_counts, month_title};
use crate::features::attendance::hostel::model::MonthGroup;
use crate::ui::primitives::Axis;
use crate::ui::primitives::{Badge, Card, Section, Stack};
use crate::ui::theme::{Space, Tone};

/// Month title with present/absent/permission Badges, then LogRows.
#[component]
pub fn HostelMonthSection(group: MonthGroup) -> Element {
    let counts = month_counts(&group);
    let title = month_title(group.year, group.month);
    let badges = rsx! {
        Stack { axis: Axis::Horizontal, gap: Space::Xs,
            if counts.present > 0 {
                Badge { label: format!("{} in", counts.present), tone: Tone::Success }
            }
            if counts.absent > 0 {
                Badge { label: format!("{} absent", counts.absent), tone: Tone::Danger }
            }
            if counts.permission > 0 {
                Badge { label: format!("{} permission", counts.permission), tone: Tone::Info }
            }
        }
    };
    rsx! {
        Section { title, action: badges,
            Card { padded: false,
                for entry in group.entries.iter() {
                    HostelLogRow {
                        key: "{entry.date.year}-{entry.date.month}-{entry.date.day}-{entry.log_time}",
                        entry: entry.clone(),
                    }
                }
            }
        }
    }
}
