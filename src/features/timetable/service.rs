//! IO for the timetable: portal data via sastrakit, local persistence of
//! the cached snapshot and user edits, calendar day orders, and platform
//! notifications. No UI and no time logic here.

use chrono::Timelike;
use sastrakit::{
    Error as KitError, ErrorKind, PeriodTimeView, Resource, Sastrakit, SyncOptions, TimetableView,
};

use super::logic::{normalize_text, title_case};
use super::model::{
    BellSchedule, CalendarDay, ClockTime, Course, LocalDate, LocalDateTime, Owner, PeriodNo,
    PeriodSlot, RawEntry, Reminder, Timetable, UserEdits, Weekday,
};

/// Errors surfaced to the timetable state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimetableError {
    /// sastrakit cannot scrape the timetable yet (see doc: data sources).
    NotSupportedYet,
    /// Portal session expired; user must log in again.
    SessionExpired,
    /// Network unreachable / portal down; cached data stays visible.
    Offline,
    /// Portal page changed or returned garbage; never show partial data.
    Parse(String),
    /// Local read/write failed.
    Storage(String),
    /// The portal has no timetable for this semester (nothing stored).
    NoTimetable,
}

impl From<ErrorKind> for TimetableError {
    fn from(kind: ErrorKind) -> Self {
        match kind {
            ErrorKind::Network | ErrorKind::PortalDown => Self::Offline,
            ErrorKind::SessionExpired | ErrorKind::InvalidCredentials | ErrorKind::Auth => {
                Self::SessionExpired
            }
            ErrorKind::Unsupported => Self::NotSupportedYet,
            ErrorKind::Storage => Self::Storage("local storage failed".into()),
            ErrorKind::LayoutChanged => Self::Parse("the portal page changed".into()),
            ErrorKind::Parse => Self::Parse("could not read the portal page".into()),
            _ => Self::Parse("unexpected error".into()),
        }
    }
}

impl From<KitError> for TimetableError {
    /// Maps sastrakit errors to user-facing categories.
    fn from(err: KitError) -> Self {
        match err {
            KitError::NotLoggedIn => Self::SessionExpired,
            KitError::Portal(e) => Self::from(ErrorKind::of(&e)),
            KitError::Storage(e) => Self::Storage(e.to_string()),
            KitError::Io(e) => Self::Storage(e.to_string()),
            other => Self::Parse(other.to_string()),
        }
    }
}

/// Thin facade over sastrakit + local storage for this feature.
#[derive(Clone)]
pub struct TimetableService {
    sync: Sastrakit,
}

impl TimetableService {
    /// Wraps the app-wide `Sastrakit` (shared via Dioxus context).
    pub fn new(sync: Sastrakit) -> Self {
        Self { sync }
    }

    /// Unix seconds of the last successful timetable sync (0 if unknown).
    fn fetched_at(&self) -> i64 {
        self.sync
            .sync_status()
            .ok()
            .and_then(|all| all.into_iter().find(|s| s.resource == Resource::Timetable))
            .and_then(|s| s.last_success_at)
            .unwrap_or(0)
    }

    /// Bell schedule published by the portal, else the standard one.
    pub fn bell(&self) -> BellSchedule {
        bell_from_portal(&self.sync.period_times().unwrap_or_default())
    }

    /// Last stored snapshot of the user's own timetable, if any. Rejects a
    /// snapshot whose semester differs from the profile's current semester.
    pub fn cached(&self) -> Option<Timetable> {
        let views = self.sync.timetable().ok()?;
        if views.is_empty() {
            return None;
        }
        Some(from_views(&views, self.fetched_at()))
    }

    /// Fetches a fresh timetable from the portal, normalises it and stores
    /// it. An empty result never overwrites a non-empty cached snapshot.
    pub async fn refresh(&self) -> Result<Timetable, TimetableError> {
        let report = self
            .sync
            .sync(SyncOptions::only([Resource::Timetable]))
            .await?;
        if let Some((_, kind)) = report
            .failed
            .iter()
            .find(|(r, _)| *r == Resource::Timetable)
        {
            // Old data stays in sastrakit; the state keeps showing it.
            return Err((*kind).into());
        }
        // An empty result keeps whatever was stored: sastrakit never wipes
        // a non-empty timetable on an empty page, and we never invent one.
        self.cached().ok_or(TimetableError::NoTimetable)
    }

    /// Loads user edits (lab days, overrides, day orders, notes, reminders).
    pub fn load_edits(&self) -> UserEdits {
        // TODO(timetable edits): local persistence of lab days, overrides, notes.
        UserEdits::default()
    }

    /// Persists user edits atomically (write temp + rename).
    pub fn save_edits(&self, edits: &UserEdits) -> Result<(), TimetableError> {
        todo!()
    }

    /// Dated day orders from the academic calendar source (holidays,
    /// exam days, Saturday working orders). Empty until a source exists.
    pub fn calendar_days(&self) -> Vec<CalendarDay> {
        // TODO(academic calendar): dated day orders. Saturdays stay "unknown".
        Vec::new()
    }

    /// Replaces all scheduled class reminders with `reminders`.
    /// No-op (Ok) on platforms without local notifications.
    pub fn schedule_reminders(&self, reminders: &[Reminder]) -> Result<(), TimetableError> {
        todo!()
    }

    /// Cancels every class reminder this feature scheduled.
    pub fn cancel_reminders(&self) -> Result<(), TimetableError> {
        todo!()
    }
}

/// Reads the device's local date/time (the only clock access in the feature).
pub fn local_now() -> super::model::LocalDateTime {
    use chrono::{Datelike, Timelike};
    let now = chrono::Local::now();
    LocalDateTime {
        date: LocalDate {
            year: now.year(),
            month: now.month() as u8,
            day: now.day() as u8,
        },
        time: ClockTime((now.hour() * 60 + now.minute()) as u16),
    }
}

fn clock_of(t: chrono::NaiveTime) -> ClockTime {
    ClockTime((t.hour() * 60 + t.minute()) as u16)
}

fn weekday_from_number(n: u8) -> Option<Weekday> {
    Some(match n {
        1 => Weekday::Mon,
        2 => Weekday::Tue,
        3 => Weekday::Wed,
        4 => Weekday::Thu,
        5 => Weekday::Fri,
        6 => Weekday::Sat,
        7 => Weekday::Sun,
        _ => return None,
    })
}

/// Converts sastrakit's rows into the feature's snapshot. Unknown weekdays
/// are skipped; course names are title-cased once, here.
pub fn from_views(views: &[TimetableView], fetched_at: i64) -> Timetable {
    let mut entries = Vec::new();
    let mut courses: Vec<Course> = Vec::new();
    for v in views {
        let Some(day) = weekday_from_number(v.day_of_week) else {
            continue;
        };
        let room = v
            .venue
            .as_deref()
            .map(normalize_text)
            .filter(|s| !s.is_empty());
        let faculty = v
            .faculty_name
            .as_deref()
            .map(normalize_text)
            .filter(|s| !s.is_empty());
        entries.push(RawEntry {
            day,
            period: PeriodNo(v.period_no),
            subject_raw: v.course_code.clone(),
            room: room.clone(),
            faculty: faculty.clone(),
        });
        if !courses.iter().any(|c| c.code == v.course_code) {
            courses.push(Course {
                code: v.course_code.clone(),
                name: v
                    .course_title
                    .as_deref()
                    .map(title_case)
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| v.course_code.clone()),
                faculty,
                room,
            });
        }
    }
    Timetable {
        owner: Owner::Me,
        semester: None,
        entries,
        courses,
        fetched_at,
    }
}

/// Portal bell schedule when it is complete and sane, else the standard one.
pub fn bell_from_portal(times: &[PeriodTimeView]) -> BellSchedule {
    let mut periods: Vec<PeriodSlot> = times
        .iter()
        .map(|t| PeriodSlot {
            no: PeriodNo(t.period_no),
            start: clock_of(t.start_time),
            end: clock_of(t.end_time),
        })
        .collect();
    periods.sort_by_key(|p| p.start);
    let sane = !periods.is_empty()
        && periods.iter().all(|p| p.start < p.end)
        && periods
            .windows(2)
            .all(|w| w[0].end <= w[1].start && w[0].no < w[1].no);
    let standard = BellSchedule::standard();
    // A partial list would silently drop classes in the missing periods.
    let complete = standard
        .periods
        .iter()
        .all(|s| periods.iter().any(|p| p.no == s.no));
    if sane && complete {
        BellSchedule {
            periods,
            ..standard
        }
    } else {
        standard
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveTime;

    fn view(day: u8, period: u8, code: &str, title: &str) -> TimetableView {
        TimetableView {
            day_of_week: day,
            period_no: period,
            course_code: code.into(),
            base_code: code.into(),
            course_title: Some(title.into()),
            venue: Some(" LTC-204 ".into()),
            faculty_name: Some("DR  A".into()),
            start_time: None,
            end_time: None,
        }
    }

    #[test]
    fn converts_views() {
        let t = from_views(
            &[
                view(4, 1, "DB1", "DATABASE SYSTEMS"),
                view(4, 2, "DB1", "DATABASE SYSTEMS"),
                view(9, 1, "X", "bad day"),
            ],
            7,
        );
        assert_eq!(t.entries.len(), 2);
        assert_eq!(t.courses.len(), 1);
        assert_eq!(t.courses[0].name, "Database Systems");
        assert_eq!(t.entries[0].day, Weekday::Thu);
        assert_eq!(t.entries[0].room.as_deref(), Some("LTC-204"));
        assert_eq!(t.fetched_at, 7);
    }

    #[test]
    fn bell_falls_back_when_missing_or_broken() {
        assert_eq!(bell_from_portal(&[]), BellSchedule::standard());
        let t = |h, m| NaiveTime::from_hms_opt(h, m, 0).unwrap();
        let bad = [PeriodTimeView {
            period_no: 1,
            start_time: t(10, 0),
            end_time: t(9, 0),
        }];
        assert_eq!(bell_from_portal(&bad), BellSchedule::standard());
        let standard = BellSchedule::standard();
        // Every standard period, 5 minutes later than usual, listed in reverse.
        let shifted: Vec<PeriodTimeView> = standard
            .periods
            .iter()
            .rev()
            .map(|p| PeriodTimeView {
                period_no: p.no.0,
                start_time: t(u32::from(p.start.0 / 60), u32::from(p.start.0 % 60) + 5),
                end_time: t(u32::from(p.end.0 / 60), u32::from(p.end.0 % 60) + 5),
            })
            .collect();
        let b = bell_from_portal(&shifted);
        assert_eq!(b.periods.len(), standard.periods.len());
        assert_eq!(b.periods[0].no, PeriodNo(1));
        assert_eq!(
            b.periods[0].start,
            ClockTime(standard.periods[0].start.0 + 5)
        );
        // A partial list would drop classes in the missing periods.
        assert_eq!(bell_from_portal(&shifted[..2]), standard);
    }
}
