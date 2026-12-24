//! One month of the hostel log.

use dioxus::prelude::*;

use super::log_row::HostelLogRow;
use crate::features::attendance::hostel::logic::{counts_line, month_counts, month_title};
use crate::features::attendance::hostel::model::MonthGroup;
use crate::features::attendance::model::LocalDate;
use crate::ui::primitives::{Card, Section};

/// Month title with its counts under it, then the rows.
#[component]
pub fn HostelMonthSection(group: MonthGroup, today: LocalDate) -> Element {
    rsx! {
        Section {
            title: month_title(group.year, group.month),
            caption: counts_line(month_counts(&group, today)),
            Card { padded: false,
                for (i, entry) in group.entries.iter().enumerate() {
                    HostelLogRow {
                        key: "{entry.date.day}-{entry.log_time}-{i}",
                        entry: entry.clone(),
                    }
                }
            }
        }
    }
}
