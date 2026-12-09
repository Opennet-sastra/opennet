//! Pure hostel-log helpers.

use std::collections::BTreeMap;

use super::model::{HostelLogEntry, HostelStatus, MonthCounts, MonthGroup};

/// Maps a portal label ("P", "Present", "A", "Absent", "Permission", ...) to a status.
/// "In" (a check-in) counts as present.
pub fn parse_status(label: &str) -> HostelStatus {
    match label.trim().to_ascii_lowercase().as_str() {
        "p" | "present" | "in" => HostelStatus::Present,
        "a" | "absent" => HostelStatus::Absent,
        l if l.starts_with("perm") || l.contains("leave") || l.contains("outing") => {
            HostelStatus::Permission
        }
        _ => HostelStatus::Other,
    }
}

/// Groups entries by (year, month), months newest first, entries newest first
/// (date then log_time), using numeric keys, not string concatenation.
pub fn group_by_month(entries: &[HostelLogEntry]) -> Vec<MonthGroup> {
    let mut groups: BTreeMap<(i32, u8), Vec<HostelLogEntry>> = BTreeMap::new();
    for e in entries {
        groups
            .entry((e.date.year, e.date.month))
            .or_default()
            .push(e.clone());
    }
    groups
        .into_iter()
        .rev()
        .map(|((year, month), mut entries)| {
            entries.sort_by(|a, b| (b.date, &b.log_time).cmp(&(a.date, &a.log_time)));
            MonthGroup {
                year: u16::try_from(year).unwrap_or(0),
                month,
                entries,
            }
        })
        .collect()
}

/// Present / absent / permission counts for one month.
pub fn month_counts(group: &MonthGroup) -> MonthCounts {
    let mut counts = MonthCounts::default();
    for e in &group.entries {
        match e.status {
            HostelStatus::Present => counts.present += 1,
            HostelStatus::Absent => counts.absent += 1,
            HostelStatus::Permission => counts.permission += 1,
            HostelStatus::Other => {}
        }
    }
    counts
}

/// "Nov" style short month name; "?" for an invalid month.
pub fn month_short(month: u8) -> &'static str {
    const NAMES: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    NAMES
        .get(usize::from(month).saturating_sub(1))
        .copied()
        .unwrap_or("?")
}

/// "21:42" -> "9:42 PM". Anything that is not "HH:MM" is returned unchanged.
pub fn format_time_12h(log_time: &str) -> String {
    let parsed = log_time.split_once(':').and_then(|(h, m)| {
        let h: u8 = h.trim().parse().ok()?;
        let m: u8 = m.trim().parse().ok()?;
        (h < 24 && m < 60).then_some((h, m))
    });
    match parsed {
        Some((h, m)) => {
            let hour = if h % 12 == 0 { 12 } else { h % 12 };
            let suffix = if h < 12 { "AM" } else { "PM" };
            format!("{hour}:{m:02} {suffix}")
        }
        None => log_time.to_string(),
    }
}

/// "November 2026" style title.
pub fn month_title(year: u16, month: u8) -> String {
    const NAMES: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let name = NAMES
        .get(usize::from(month).saturating_sub(1))
        .copied()
        .unwrap_or("Unknown");
    format!("{name} {year}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::attendance::model::LocalDate;

    #[test]
    fn parses_portal_labels() {
        assert_eq!(parse_status(" Present "), HostelStatus::Present);
        assert_eq!(parse_status("A"), HostelStatus::Absent);
        assert_eq!(parse_status("Permission"), HostelStatus::Permission);
        assert_eq!(parse_status("On Leave"), HostelStatus::Permission);
        assert_eq!(parse_status("OUT"), HostelStatus::Other);
        assert_eq!(parse_status("In"), HostelStatus::Present);
    }

    fn entry(y: i32, m: u8, d: u8, time: &str, status: HostelStatus) -> HostelLogEntry {
        HostelLogEntry {
            date: LocalDate {
                year: y,
                month: m,
                day: d,
            },
            log_time: time.into(),
            status,
            raw_status: String::new(),
        }
    }

    #[test]
    fn groups_months_numerically_newest_first() {
        let entries = vec![
            entry(2026, 11, 29, "20:51", HostelStatus::Present),
            entry(2026, 12, 1, "", HostelStatus::Absent),
            entry(2025, 12, 31, "21:00", HostelStatus::Present),
            entry(2026, 12, 3, "20:55", HostelStatus::Present),
            entry(2026, 12, 3, "09:10", HostelStatus::Permission),
            entry(2026, 2, 1, "21:00", HostelStatus::Other),
        ];
        let groups = group_by_month(&entries);
        let keys: Vec<_> = groups.iter().map(|g| (g.year, g.month)).collect();
        assert_eq!(keys, [(2026, 12), (2026, 11), (2026, 2), (2025, 12)]);
        let dec = &groups[0].entries;
        assert_eq!(dec[0].log_time, "20:55");
        assert_eq!(dec[1].log_time, "09:10");
        assert_eq!(dec[2].date.day, 1);
        let c = month_counts(&groups[0]);
        assert_eq!((c.present, c.absent, c.permission), (1, 1, 1));
    }

    #[test]
    fn twelve_hour_times() {
        assert_eq!(format_time_12h("21:42"), "9:42 PM");
        assert_eq!(format_time_12h("00:05"), "12:05 AM");
        assert_eq!(format_time_12h("12:00"), "12:00 PM");
        assert_eq!(format_time_12h(""), "");
    }

    #[test]
    fn month_titles() {
        assert_eq!(month_title(2026, 11), "November 2026");
        assert_eq!(month_title(2026, 13), "Unknown 2026");
    }
}
