//! Hostel roll call: does the hostel log suggest the student still has to
//! put their biometric?
//!
//! The portal's "Hostel Attendance" page is a log of biometric punches
//! (date, time, a raw status such as `IN` / `OUT`). A wrong "you haven't
//! marked it" message feels bad, so the rules only remind when the log
//! points that way and stay quiet when it is unclear:
//!
//! - latest punch today is IN, or any leave / permission today: no reminder;
//! - no punch at all in the last [`AWAY_AFTER_DAYS`] days: the student is
//!   probably home (vacation, weekend), no reminder;
//! - latest punch today is OUT: both reminders, saying the log shows OUT;
//! - no punch today, or the log could not be read: one gentle reminder (the
//!   first alarm only), never claiming anything about the log.

use super::notice::{Channel, Notice, ROLLCALL_ID};
use super::prefs::RollCall;
use crate::features::attendance::hostel::model::HostelLogEntry;
use crate::features::attendance::model::LocalDate;

/// No punch for this many days (today included) = away from the hostel.
pub const AWAY_AFTER_DAYS: i64 = 3;

/// Within this many minutes of roll call an alarm is the "last call" (the
/// second reminder), which only goes out when the log shows OUT.
const LAST_CALL_MIN: u16 = 15;

/// What the hostel log says about today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogState {
    /// Latest punch today is IN.
    In,
    /// Latest punch today is OUT.
    Out,
    /// Leave or permission today.
    Leave,
    /// Punches in the last few days, none today.
    NoneToday,
    /// No punches in the last [`AWAY_AFTER_DAYS`] days.
    Away,
    /// The log could not be fetched.
    Unknown,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Punch {
    In,
    Out,
    Leave,
    Other,
}

/// Raw portal status -> punch. Unknown labels are ignored rather than guessed.
fn punch(raw: &str) -> Punch {
    let s = raw.trim().to_ascii_lowercase();
    if s.contains("leave") || s.starts_with("perm") || s.contains("outing") {
        Punch::Leave
    } else if s.starts_with("out") || s == "o" || s == "a" || s == "absent" {
        Punch::Out
    } else if s.starts_with("in") || s == "i" || s == "p" || s == "present" {
        Punch::In
    } else {
        Punch::Other
    }
}

/// "21:42" / "21:42:07" -> minutes since midnight.
fn minutes(hm: &str) -> Option<u16> {
    let (h, m) = hm.trim().split_once(':')?;
    let (h, m): (u16, u16) = (h.parse().ok()?, m.get(..2).unwrap_or(m).parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

fn days_between(a: LocalDate, b: LocalDate) -> Option<i64> {
    let d = |x: LocalDate| {
        chrono::NaiveDate::from_ymd_opt(x.year, u32::from(x.month), u32::from(x.day))
    };
    Some((d(b)? - d(a)?).num_days())
}

/// Reads today's state from the log (`entries` in any order).
pub fn state(entries: &[HostelLogEntry], today: LocalDate) -> LogState {
    let todays: Vec<(u16, Punch)> = entries
        .iter()
        .filter(|e| e.date == today)
        .map(|e| (minutes(&e.log_time).unwrap_or(0), punch(&e.raw_status)))
        .filter(|(_, p)| *p != Punch::Other)
        .collect();
    if todays.iter().any(|(_, p)| *p == Punch::Leave) {
        return LogState::Leave;
    }
    // Latest punch; on equal times OUT wins (the cautious reading).
    let latest = todays
        .iter()
        .max_by_key(|(m, p)| (*m, *p == Punch::Out))
        .map(|(_, p)| *p);
    match latest {
        Some(Punch::In) => LogState::In,
        Some(Punch::Out) => LogState::Out,
        _ => {
            let recent = entries.iter().any(|e| {
                days_between(e.date, today).is_some_and(|d| (0..AWAY_AFTER_DAYS).contains(&d))
            });
            if recent {
                LogState::NoneToday
            } else {
                LogState::Away
            }
        }
    }
}

/// What a log reading is worth when the refresh failed (`fresh == false`):
/// even a stale log proves IN or leave, and three quiet days in it mean away
/// (semester holidays: no "put your biometric" at home because the portal
/// is down). OUT or no punch yet today needs a fresh log.
pub fn trusted(state: LogState, fresh: bool) -> LogState {
    match state {
        LogState::In | LogState::Leave | LogState::Away => state,
        _ if fresh => state,
        _ => LogState::Unknown,
    }
}

/// The reminder to show at `now` (minutes since midnight), if any.
pub fn reminder(rollcall: RollCall, state: LogState, now: u16) -> Option<Notice> {
    let left = rollcall.minutes().checked_sub(now)?; // after roll call: too late to help
    let last_call = left <= LAST_CALL_MIN;
    let body = match state {
        LogState::In | LogState::Leave | LogState::Away => return None,
        LogState::Out => "The hostel log still shows you OUT (it can lag a few minutes).",
        LogState::NoneToday | LogState::Unknown if last_call => return None,
        LogState::NoneToday | LogState::Unknown => "Put your biometric if you haven't yet.",
    };
    let when = match left {
        0 => "now".to_owned(),
        1..=59 => format!("in {left} min"),
        _ => format!("at {}", rollcall.label()),
    };
    Some(Notice {
        id: ROLLCALL_ID,
        channel: Channel::Rollcall,
        title: format!("Hostel roll call {when} ({})", rollcall.label()),
        body: body.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: LocalDate = LocalDate {
        year: 2026,
        month: 12,
        day: 10,
    };

    fn entry(day: u8, time: &str, raw: &str) -> HostelLogEntry {
        HostelLogEntry {
            date: LocalDate { day, ..TODAY },
            log_time: time.into(),
            status: crate::features::attendance::hostel::logic::parse_status(raw),
            raw_status: raw.into(),
        }
    }

    #[test]
    fn latest_punch_decides() {
        let back_in = [entry(10, "08:10", "OUT"), entry(10, "17:05", "IN")];
        assert_eq!(state(&back_in, TODAY), LogState::In);
        let went_out = [entry(10, "17:05", "IN"), entry(10, "19:40:12", "OUT")];
        assert_eq!(state(&went_out, TODAY), LogState::Out);
    }

    #[test]
    fn leave_and_unknown_labels() {
        let leave = [entry(10, "18:00", "OUT"), entry(10, "18:01", "Permission")];
        assert_eq!(state(&leave, TODAY), LogState::Leave);
        let odd = [entry(10, "18:00", "???"), entry(9, "21:00", "IN")];
        assert_eq!(state(&odd, TODAY), LogState::NoneToday);
    }

    #[test]
    fn away_after_three_quiet_days() {
        assert_eq!(state(&[], TODAY), LogState::Away);
        assert_eq!(state(&[entry(7, "21:00", "IN")], TODAY), LogState::Away);
        assert_eq!(
            state(&[entry(8, "21:00", "IN")], TODAY),
            LogState::NoneToday
        );
    }

    #[test]
    fn semester_holiday_and_coming_back() {
        let first_call = |log: &[HostelLogEntry], fresh| {
            reminder(RollCall::Boys, trusted(state(log, TODAY), fresh), 21 * 60)
        };
        // At home: the last punch is from before the holidays (the 1st;
        // today is the 10th).
        let holiday = [entry(1, "08:10", "OUT")];
        assert!(first_call(&holiday, true).is_none());
        // ...also when the portal is down that evening.
        assert!(first_call(&holiday, false).is_none());
        // Back in the hostel and punched in: nothing to say.
        let back = [entry(1, "08:10", "OUT"), entry(10, "16:40", "IN")];
        assert!(first_call(&back, true).is_none());
        // Back but the log still shows the last semester's OUT and nothing
        // today: still "away", no reminder (a miss, never a false alarm).
        assert!(first_call(&holiday, true).is_none());
        // Mid-semester, portal down: yesterday's punches can't vouch for
        // tonight, so the gentle reminder goes out.
        let yesterday = [entry(9, "21:05", "IN")];
        let n = first_call(&yesterday, false).unwrap();
        assert!(n.body.contains("if you haven't yet"));
    }

    #[test]
    fn who_gets_reminded() {
        let at = |m| reminder(RollCall::Boys, m, 21 * 60);
        assert!(at(LogState::In).is_none());
        assert!(at(LogState::Leave).is_none());
        assert!(at(LogState::Away).is_none());
        let out = at(LogState::Out).unwrap();
        assert_eq!(out.title, "Hostel roll call in 30 min (9:30 PM)");
        assert!(out.body.contains("OUT"));
        assert!(at(LogState::NoneToday).is_some());
        assert!(at(LogState::Unknown).is_some());
    }

    #[test]
    fn last_call_only_when_log_shows_out() {
        let at = |m| reminder(RollCall::Girls, m, 18 * 60 + 20);
        assert!(at(LogState::Out).is_some());
        assert!(at(LogState::NoneToday).is_none());
        assert!(at(LogState::Unknown).is_none());
        // After roll call: nothing.
        assert!(reminder(RollCall::Girls, LogState::Out, 18 * 60 + 31).is_none());
    }

    #[test]
    fn parses_times() {
        assert_eq!(minutes("21:42"), Some(21 * 60 + 42));
        assert_eq!(minutes("09:05:33"), Some(9 * 60 + 5));
        assert_eq!(minutes("x"), None);
    }
}
