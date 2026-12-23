//! Cache-first reads of the announcements feed, plus small pure helpers.

use std::collections::HashSet;

use chrono::{Datelike, NaiveDate};
use sastrakit::{AnnouncementView, Freshness, Resource, Sastrakit, SyncOptions};

/// Stored `kind` of the "Academic Updates" feed.
pub const KIND_ACADEMIC: &str = "academic_update";

/// Which feed a tab shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Feed {
    #[default]
    Academic,
    News,
}

impl Feed {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Academic => "academic",
            Self::News => "news",
        }
    }

    pub fn from_key(key: &str) -> Self {
        if key == "news" {
            Self::News
        } else {
            Self::Academic
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Academic => "Academic",
            Self::News => "News and events",
        }
    }
}

/// Stored announcements (no network).
pub fn read(kit: &Sastrakit) -> Result<Vec<AnnouncementView>, String> {
    kit.announcements().map_err(|e| e.to_string())
}

/// Whether the latest announcements sync attempt failed.
pub fn last_failed(kit: &Sastrakit) -> bool {
    kit.sync_status().is_ok_and(|rows| {
        rows.into_iter()
            .any(|s| s.resource == Resource::Announcements && s.freshness == Freshness::Failed)
    })
}

/// Forces a refresh of the feeds (public site, no login needed).
pub async fn refresh(kit: &Sastrakit) -> Result<(), String> {
    let report = crate::core::sync_worker::sync(kit, SyncOptions::only([Resource::Announcements]))
        .await
        .map_err(|e| e.to_string())?;
    match report
        .failed
        .iter()
        .find(|(r, _)| *r == Resource::Announcements)
    {
        Some((_, kind)) => Err(format!("{kind:?}")),
        None => Ok(()),
    }
}

/// Items of one feed, newest first (undated last), titles untouched.
pub fn for_feed(all: &[AnnouncementView], feed: Feed) -> Vec<AnnouncementView> {
    let mut items: Vec<AnnouncementView> = all
        .iter()
        .filter(|a| (a.kind == KIND_ACADEMIC) == (feed == Feed::Academic))
        .cloned()
        .collect();
    items.sort_by_key(|a| std::cmp::Reverse(a.published_on));
    items
}

/// "Today", "Yesterday", "28 Nov" (with the year when it isn't this year),
/// or "Undated".
pub fn date_label(date: Option<NaiveDate>, today: NaiveDate) -> String {
    let Some(d) = date else {
        return "Undated".to_string();
    };
    match (today - d).num_days() {
        0 => "Today".to_string(),
        1 => "Yesterday".to_string(),
        _ if d.year() == today.year() => d.format("%-d %b").to_string(),
        _ => d.format("%-d %b %Y").to_string(),
    }
}

/// Links of the announcements already seen, one per line.
const SEEN_FILE: &str = "updates-seen";

/// Links in a saved seen file (blank lines ignored).
fn parse_seen(text: &str) -> HashSet<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

/// How many of `all` are not in `seen` (pure).
pub fn unseen(all: &[AnnouncementView], seen: &HashSet<String>) -> usize {
    all.iter().filter(|a| !seen.contains(&a.url)).count()
}

/// Saved seen links; `None` before the first baseline was written.
fn load_seen() -> Option<HashSet<String>> {
    let dir = crate::ui::theme::prefs::data_dir()?;
    let text = std::fs::read_to_string(dir.join(SEEN_FILE)).ok()?;
    Some(parse_seen(&text))
}

/// Replaces the seen set with the links of `all` (temp file + rename).
fn save_seen(all: &[AnnouncementView]) {
    let Some(dir) = crate::ui::theme::prefs::data_dir() else {
        return;
    };
    let path = dir.join(SEEN_FILE);
    let tmp = path.with_extension("tmp");
    let text = all
        .iter()
        .map(|a| a.url.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let result = std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&tmp, text))
        .and_then(|()| std::fs::rename(&tmp, &path));
    if let Err(e) = result {
        log::warn!("updates: could not save seen updates: {e}");
    }
}

/// Unread count for the Home bell. The first time there are stored items,
/// they all become the baseline, so a new install starts at 0.
pub fn unread_count(kit: &Sastrakit) -> u32 {
    let Ok(all) = read(kit) else { return 0 };
    if let Some(seen) = load_seen() {
        u32::try_from(unseen(&all, &seen)).unwrap_or(u32::MAX)
    } else {
        if !all.is_empty() {
            save_seen(&all);
        }
        0
    }
}

/// Marks every stored item as seen (the Updates screen is open). An empty
/// list never overwrites the saved set.
pub fn mark_seen(all: &[AnnouncementView]) {
    if !all.is_empty() {
        save_seen(all);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn item(kind: &str, title: &str, date: Option<NaiveDate>) -> AnnouncementView {
        AnnouncementView {
            kind: kind.into(),
            title: title.into(),
            url: format!("https://x/{title}"),
            published_on: date,
        }
    }

    #[test]
    fn labels() {
        let today = d(2026, 12, 4);
        assert_eq!(date_label(Some(today), today), "Today");
        assert_eq!(date_label(Some(d(2026, 12, 3)), today), "Yesterday");
        assert_eq!(date_label(Some(d(2026, 11, 28)), today), "28 Nov");
        assert_eq!(date_label(Some(d(2025, 11, 28)), today), "28 Nov 2025");
        assert_eq!(date_label(None, today), "Undated");
    }

    #[test]
    fn feed_filters_and_sorts() {
        let all = vec![
            item("academic_update", "old", Some(d(2026, 1, 1))),
            item("news_event", "news", Some(d(2026, 5, 1))),
            item("academic_update", "new", Some(d(2026, 6, 1))),
            item("academic_update", "undated", None),
        ];
        let titles: Vec<_> = for_feed(&all, Feed::Academic)
            .into_iter()
            .map(|a| a.title)
            .collect();
        assert_eq!(titles, ["new", "old", "undated"]);
        assert_eq!(for_feed(&all, Feed::News).len(), 1);
    }

    #[test]
    fn seen_file_round_trips_and_skips_blanks() {
        let seen = parse_seen("https://x/a\n\n  https://x/b  \n");
        assert_eq!(seen.len(), 2);
        assert!(seen.contains("https://x/a") && seen.contains("https://x/b"));
        assert!(parse_seen("").is_empty());
    }

    #[test]
    fn unseen_counts_new_links_only() {
        let all = vec![
            item("academic_update", "a", None),
            item("news_event", "b", Some(d(2026, 5, 1))),
            item("academic_update", "c", Some(d(2026, 6, 1))),
        ];
        let seen = parse_seen("https://x/a\nhttps://x/gone");
        assert_eq!(unseen(&all, &seen), 2);
        assert_eq!(
            unseen(&all, &parse_seen("https://x/a\nhttps://x/b\nhttps://x/c")),
            0
        );
        assert_eq!(unseen(&[], &seen), 0);
    }
}
