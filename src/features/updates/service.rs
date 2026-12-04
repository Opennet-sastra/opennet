//! Cache-first reads of the announcements feed, plus small pure helpers.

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
    kit.sync_status().ok().is_some_and(|rows| {
        rows.into_iter()
            .any(|s| s.resource == Resource::Announcements && s.freshness == Freshness::Failed)
    })
}

/// Forces a refresh of the feeds (public site, no login needed).
pub async fn refresh(kit: &Sastrakit) -> Result<(), String> {
    let report = kit
        .sync(SyncOptions::only([Resource::Announcements]))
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
    items.sort_by(|a, b| b.published_on.cmp(&a.published_on));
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

/// First letter of a title for the row circle.
pub fn initial(title: &str) -> String {
    title
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default()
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
}
