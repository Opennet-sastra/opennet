//! Fee reminders: pending fees due within [`REMIND_DAYS`] days, or overdue.
//! Shown as a banner on Home and on the Fees screen, and as an evening
//! notification (`background::jobs`, Settings → Fee reminders). Pure.

use super::logic::{category_name, due_state, format_date, format_inr, sum, DueState};
use super::model::{FeeDate, FeeDemand, FeeSnapshot};

/// Remind when a fee is due within this many days (today included), or overdue.
pub const REMIND_DAYS: i32 = 2;

/// One reminder covering every urgent fee.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeeReminder {
    pub title: String,
    pub body: String,
    /// At least one of the fees is past its due date.
    pub overdue: bool,
}

/// Pending fees due within [`REMIND_DAYS`] days or overdue, most urgent first.
pub fn urgent(snapshot: &FeeSnapshot, today: FeeDate) -> Vec<(&FeeDemand, DueState)> {
    let mut out: Vec<(&FeeDemand, DueState)> = snapshot
        .demands
        .iter()
        .map(|d| (d, due_state(d, today)))
        .filter(|(_, s)| match s {
            DueState::Overdue { .. } | DueState::DueToday => true,
            DueState::DueSoon { days_left } | DueState::Upcoming { days_left } => {
                *days_left <= REMIND_DAYS
            }
            DueState::NotPayable | DueState::NoDate => false,
        })
        .collect();
    out.sort_by_key(|(d, _)| d.due);
    out
}

fn name(d: &FeeDemand) -> String {
    let t = d.title.trim();
    if t.is_empty() {
        format!("{} fee", category_name(d.category))
    } else {
        t.to_owned()
    }
}

fn days(n: i32) -> String {
    if n == 1 {
        "1 day".to_owned()
    } else {
        format!("{n} days")
    }
}

/// "overdue by 3 days", "due today", "due tomorrow", "due in 2 days".
fn when(state: DueState) -> String {
    match state {
        DueState::Overdue { days_late } => format!("overdue by {}", days(days_late)),
        DueState::DueSoon { days_left: 1 } | DueState::Upcoming { days_left: 1 } => {
            "due tomorrow".to_owned()
        }
        DueState::DueSoon { days_left } | DueState::Upcoming { days_left } => {
            format!("due in {}", days(days_left))
        }
        DueState::DueToday | DueState::NotPayable | DueState::NoDate => "due today".to_owned(),
    }
}

/// The reminder for `today`, if any fee is due within two days or overdue.
pub fn reminder(snapshot: &FeeSnapshot, today: FeeDate) -> Option<FeeReminder> {
    let urgent = urgent(snapshot, today);
    let overdue = urgent
        .iter()
        .any(|(_, s)| matches!(s, DueState::Overdue { .. }));
    let (title, body) = match urgent.as_slice() {
        [] => return None,
        [(d, s)] => {
            let date = d.due.map(|due| format_date(due, today)).unwrap_or_default();
            let headline = match s {
                DueState::Overdue { .. } => "Fee overdue",
                DueState::DueSoon { days_left: 1 } | DueState::Upcoming { days_left: 1 } => {
                    "Fee due tomorrow"
                }
                DueState::DueSoon { .. } | DueState::Upcoming { .. } => "Fee due soon",
                _ => "Fee due today",
            };
            (
                format!("{headline}: {}", name(d)),
                format!("{} \u{b7} {} ({date})", format_inr(d.amount), when(*s)),
            )
        }
        many => {
            let total = sum(many.iter().map(|(d, _)| d.amount));
            let list = many
                .iter()
                .map(|(d, s)| format!("{} ({})", name(d), when(*s)))
                .collect::<Vec<_>>()
                .join(", ");
            let title = if overdue {
                format!("{} fees overdue or due soon", many.len())
            } else {
                format!("{} fees due soon", many.len())
            };
            (
                title,
                format!("{} in total \u{b7} {list}", format_inr(total)),
            )
        }
    };
    Some(FeeReminder {
        title,
        body,
        overdue,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::fees::model::{DemandStatus, FeeCategory, FeeId, FeeSource, Paise};

    fn d(y: u16, m: u8, day: u8) -> FeeDate {
        FeeDate {
            year: y,
            month: m,
            day,
        }
    }

    fn demand(title: &str, rupees: i64, due: FeeDate, status: DemandStatus) -> FeeDemand {
        FeeDemand {
            id: FeeId(title.into()),
            source: FeeSource::Campus,
            category: FeeCategory::Hostel,
            title: title.into(),
            amount: Paise(rupees * 100),
            due: Some(due),
            status,
        }
    }

    fn snap(demands: Vec<FeeDemand>) -> FeeSnapshot {
        FeeSnapshot {
            demands,
            ..FeeSnapshot::default()
        }
    }

    const TODAY: FeeDate = FeeDate {
        year: 2026,
        month: 12,
        day: 20,
    };

    #[test]
    fn nothing_when_far_off_paid_or_waived() {
        let s = snap(vec![
            demand("Tuition", 1000, d(2026, 12, 23), DemandStatus::Pending),
            demand("Hostel", 1000, d(2026, 12, 10), DemandStatus::Processing),
            demand("Mess", 1000, d(2026, 12, 10), DemandStatus::Waived),
        ]);
        assert_eq!(reminder(&s, TODAY), None);
    }

    #[test]
    fn due_in_two_days_tomorrow_and_today() {
        let r = reminder(
            &snap(vec![demand(
                "Hostel",
                45000,
                d(2026, 12, 22),
                DemandStatus::Pending,
            )]),
            TODAY,
        )
        .unwrap();
        assert_eq!(r.title, "Fee due soon: Hostel");
        assert_eq!(r.body, "₹45,000 \u{b7} due in 2 days (22 Dec)");
        assert!(!r.overdue);
        let r = reminder(
            &snap(vec![demand(
                "Hostel",
                45000,
                d(2026, 12, 21),
                DemandStatus::Pending,
            )]),
            TODAY,
        )
        .unwrap();
        assert_eq!(r.title, "Fee due tomorrow: Hostel");
        let r = reminder(
            &snap(vec![demand("Hostel", 45000, TODAY, DemandStatus::Pending)]),
            TODAY,
        )
        .unwrap();
        assert_eq!(r.title, "Fee due today: Hostel");
    }

    #[test]
    fn overdue_and_several() {
        let r = reminder(
            &snap(vec![demand(
                "Tuition",
                120_000,
                d(2026, 12, 15),
                DemandStatus::Pending,
            )]),
            TODAY,
        )
        .unwrap();
        assert_eq!(r.title, "Fee overdue: Tuition");
        assert_eq!(r.body, "₹1,20,000 \u{b7} overdue by 5 days (15 Dec)");
        assert!(r.overdue);

        let r = reminder(
            &snap(vec![
                demand("Hostel", 45000, d(2026, 12, 21), DemandStatus::Pending),
                demand("Tuition", 120_000, d(2026, 12, 15), DemandStatus::Pending),
            ]),
            TODAY,
        )
        .unwrap();
        assert_eq!(r.title, "2 fees overdue or due soon");
        assert_eq!(
            r.body,
            "₹1,65,000 in total \u{b7} Tuition (overdue by 5 days), Hostel (due tomorrow)"
        );
    }

    #[test]
    fn untitled_fee_uses_its_category() {
        let r = reminder(
            &snap(vec![demand(
                "  ",
                500,
                d(2026, 12, 21),
                DemandStatus::Pending,
            )]),
            TODAY,
        )
        .unwrap();
        assert_eq!(r.title, "Fee due tomorrow: Hostel fee");
    }
}
