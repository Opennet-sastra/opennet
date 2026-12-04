//! Pure fee math: due states, totals, grouping, formatting, home tile value.
//! `today` is always passed in (IST local date) so everything is testable.

use super::model::{DemandStatus, FeeCategory, FeeDate, FeeDemand, FeeSnapshot, Paise, Receipt};

/// A demand is "due soon" when due within this many days (inclusive).
pub const DUE_SOON_DAYS: i32 = 7;

/// Derived urgency of one demand on `today`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DueState {
    /// Processing or waived: never overdue, excluded from "due".
    NotPayable,
    NoDate,
    Upcoming {
        days_left: i32,
    },
    DueSoon {
        days_left: i32,
    },
    DueToday,
    Overdue {
        days_late: i32,
    },
}

/// Headline numbers for the balance card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FeeTotals {
    /// Sum of Pending demands.
    pub due: Paise,
    /// Part of `due` that is past its due date.
    pub overdue: Paise,
    /// Sum of Processing demands (paid, awaiting verification).
    pub processing: Paise,
    /// Sum of all receipts in the snapshot.
    pub paid: Paise,
    /// Earliest due date among Pending demands with a date (past or future).
    pub next_due: Option<FeeDate>,
}

/// Days since 1970-01-01 for a civil date (proleptic Gregorian).
fn day_number(d: FeeDate) -> i32 {
    let y = i32::from(d.year) - i32::from(d.month <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let m = i32::from(d.month);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i32::from(d.day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Days from `a` to `b` (negative if `b` is earlier).
pub fn days_between(a: FeeDate, b: FeeDate) -> i32 {
    day_number(b) - day_number(a)
}

/// Urgency of one demand on `today`.
pub fn due_state(demand: &FeeDemand, today: FeeDate) -> DueState {
    if demand.status != DemandStatus::Pending {
        return DueState::NotPayable;
    }
    let Some(due) = demand.due else {
        return DueState::NoDate;
    };
    let left = days_between(today, due);
    match left {
        i32::MIN..=-1 => DueState::Overdue { days_late: -left },
        0 => DueState::DueToday,
        1..=DUE_SOON_DAYS => DueState::DueSoon { days_left: left },
        _ => DueState::Upcoming { days_left: left },
    }
}

/// Saturating sum of amounts.
pub fn sum(amounts: impl IntoIterator<Item = Paise>) -> Paise {
    Paise(
        amounts
            .into_iter()
            .fold(0_i64, |acc, p| acc.saturating_add(p.0)),
    )
}

/// Totals over the snapshot on `today`. Integer sums only; saturating.
pub fn totals(snapshot: &FeeSnapshot, today: FeeDate) -> FeeTotals {
    let mut t = FeeTotals::default();
    for d in &snapshot.demands {
        match d.status {
            DemandStatus::Pending => {
                t.due = Paise(t.due.0.saturating_add(d.amount.0));
                if matches!(due_state(d, today), DueState::Overdue { .. }) {
                    t.overdue = Paise(t.overdue.0.saturating_add(d.amount.0));
                }
                if let Some(due) = d.due {
                    t.next_due = Some(t.next_due.map_or(due, |n| n.min(due)));
                }
            }
            DemandStatus::Processing => {
                t.processing = Paise(t.processing.0.saturating_add(d.amount.0));
            }
            DemandStatus::Waived => {}
        }
    }
    t.paid = sum(snapshot.receipts.iter().map(|r| r.amount));
    t
}

/// Position of a category in display order.
fn category_rank(c: FeeCategory) -> u8 {
    match c {
        FeeCategory::Tuition => 0,
        FeeCategory::Hostel => 1,
        FeeCategory::Mess => 2,
        FeeCategory::Exam => 3,
        FeeCategory::Other => 4,
    }
}

/// Display name of a category.
pub fn category_name(c: FeeCategory) -> &'static str {
    match c {
        FeeCategory::Tuition => "Tuition",
        FeeCategory::Hostel => "Hostel",
        FeeCategory::Mess => "Mess",
        FeeCategory::Exam => "Exam",
        FeeCategory::Other => "Other",
    }
}

/// Every category, in display order.
pub const CATEGORIES: [FeeCategory; 5] = [
    FeeCategory::Tuition,
    FeeCategory::Hostel,
    FeeCategory::Mess,
    FeeCategory::Exam,
    FeeCategory::Other,
];

/// Lower is more urgent.
fn urgency(state: DueState) -> u8 {
    match state {
        DueState::Overdue { .. } => 0,
        DueState::DueToday => 1,
        DueState::DueSoon { .. } => 2,
        DueState::Upcoming { .. } => 3,
        DueState::NoDate => 4,
        DueState::NotPayable => 5,
    }
}

/// Demands grouped by category, each group sorted overdue-first then by due date
/// (undated last). Groups ordered by highest urgency. Every demand is listed;
/// a Processing item never hides its siblings.
pub fn group_demands(demands: &[FeeDemand], today: FeeDate) -> Vec<(FeeCategory, Vec<FeeDemand>)> {
    let mut groups: Vec<(FeeCategory, Vec<FeeDemand>)> = Vec::new();
    for d in demands {
        match groups.iter_mut().find(|(c, _)| *c == d.category) {
            Some((_, items)) => items.push(d.clone()),
            None => groups.push((d.category, vec![d.clone()])),
        }
    }
    let not_overdue = |d: &FeeDemand| !matches!(due_state(d, today), DueState::Overdue { .. });
    for (_, items) in &mut groups {
        items.sort_by(|a, b| {
            (not_overdue(a), a.due.is_none(), a.due, &a.id).cmp(&(
                not_overdue(b),
                b.due.is_none(),
                b.due,
                &b.id,
            ))
        });
    }
    let top = |items: &[FeeDemand]| {
        items
            .iter()
            .map(|d| urgency(due_state(d, today)))
            .min()
            .unwrap_or(u8::MAX)
    };
    groups.sort_by_key(|(c, items)| (top(items), category_rank(*c)));
    groups
}

/// Receipts newest first; undated receipts last, ties by receipt id.
pub fn sort_receipts(receipts: &[Receipt]) -> Vec<Receipt> {
    let mut out = receipts.to_vec();
    out.sort_by(|a, b| {
        (a.date.is_none(), std::cmp::Reverse(a.date), &a.id).cmp(&(
            b.date.is_none(),
            std::cmp::Reverse(b.date),
            &b.id,
        ))
    });
    out
}

/// Receipts filtered to the selected categories (empty selection = all).
pub fn filter_receipts(receipts: &[Receipt], selected: &[FeeCategory]) -> Vec<Receipt> {
    receipts
        .iter()
        .filter(|r| selected.is_empty() || selected.contains(&r.category))
        .cloned()
        .collect()
}

/// "₹1,23,456" (Indian grouping); shows paise only when non-zero ("₹1,234.50").
pub fn format_inr(amount: Paise) -> String {
    let abs = amount.0.unsigned_abs();
    let (rupees, paise) = (abs / 100, abs % 100);
    let digits = rupees.to_string();
    let (head, tail) = digits.split_at(digits.len().saturating_sub(3));
    let mut parts: Vec<&str> = Vec::new();
    let mut rest = head;
    while rest.len() > 2 {
        let (r, g) = rest.split_at(rest.len() - 2);
        parts.push(g);
        rest = r;
    }
    if !rest.is_empty() {
        parts.push(rest);
    }
    parts.reverse();
    parts.push(tail);
    let sign = if amount.0 < 0 { "-" } else { "" };
    let grouped = parts.join(",");
    if paise == 0 {
        format!("{sign}₹{grouped}")
    } else {
        format!("{sign}₹{grouped}.{paise:02}")
    }
}

/// "15 Dec 2026" (year omitted when equal to `today`'s year).
pub fn format_date(date: FeeDate, today: FeeDate) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let month = MONTHS
        .get(usize::from(date.month).saturating_sub(1))
        .copied()
        .unwrap_or("?");
    if date.year == today.year {
        format!("{} {month}", date.day)
    } else {
        format!("{} {month} {}", date.day, date.year)
    }
}

/// "1 day" / "3 days".
fn days(n: i32) -> String {
    if n == 1 {
        "1 day".to_string()
    } else {
        format!("{n} days")
    }
}

/// Short relative label: "Due today", "Due in 3 days", "Overdue by 2 days".
pub fn due_label(state: DueState) -> Option<String> {
    match state {
        DueState::NotPayable | DueState::NoDate => None,
        DueState::DueToday => Some("Due today".to_string()),
        DueState::Upcoming { days_left } | DueState::DueSoon { days_left } => {
            Some(format!("Due in {}", days(days_left)))
        }
        DueState::Overdue { days_late } => Some(format!("Overdue by {}", days(days_late))),
    }
}

/// Value for home's `StatTiles::fee_due_inr`: whole rupees, rounded UP so a
/// due amount is never shown as 0. `None` when no snapshot exists yet.
pub fn home_fee_due_inr(snapshot: Option<&FeeSnapshot>) -> Option<u64> {
    let s = snapshot?;
    let due = sum(s
        .demands
        .iter()
        .filter(|d| d.status == DemandStatus::Pending)
        .map(|d| d.amount));
    let paise = u64::try_from(due.0).unwrap_or(0);
    Some(paise / 100 + u64::from(paise % 100 != 0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::fees::model::{FeeId, FeeSource, ReceiptId};

    fn d(y: u16, m: u8, day: u8) -> FeeDate {
        FeeDate {
            year: y,
            month: m,
            day,
        }
    }

    fn demand(id: &str, amount: i64, due: Option<FeeDate>, status: DemandStatus) -> FeeDemand {
        FeeDemand {
            id: FeeId(id.into()),
            source: FeeSource::Campus,
            category: FeeCategory::Tuition,
            title: id.into(),
            amount: Paise(amount),
            due,
            status,
        }
    }

    fn rcpt(id: &str, date: Option<FeeDate>, cat: FeeCategory, amount: i64) -> Receipt {
        Receipt {
            id: ReceiptId(id.into()),
            date,
            particulars: id.into(),
            category: cat,
            amount: Paise(amount),
        }
    }

    #[test]
    fn days_between_crosses_months_and_leap_years() {
        assert_eq!(days_between(d(2026, 12, 1), d(2026, 12, 8)), 7);
        assert_eq!(days_between(d(2028, 2, 28), d(2028, 3, 1)), 2);
        assert_eq!(days_between(d(2026, 12, 31), d(2027, 1, 1)), 1);
        assert_eq!(days_between(d(2026, 12, 5), d(2026, 12, 3)), -2);
    }

    #[test]
    fn due_soon_boundary_is_seven_days() {
        let today = d(2026, 12, 1);
        let at = |day| demand("a", 1, Some(d(2026, 12, day)), DemandStatus::Pending);
        assert_eq!(due_state(&at(1), today), DueState::DueToday);
        assert_eq!(due_state(&at(8), today), DueState::DueSoon { days_left: 7 });
        assert_eq!(
            due_state(&at(9), today),
            DueState::Upcoming { days_left: 8 }
        );
        let late = demand("a", 1, Some(d(2026, 11, 29)), DemandStatus::Pending);
        assert_eq!(due_state(&late, today), DueState::Overdue { days_late: 2 });
        let undated = demand("a", 1, None, DemandStatus::Pending);
        assert_eq!(due_state(&undated, today), DueState::NoDate);
    }

    #[test]
    fn processing_is_never_overdue() {
        let today = d(2026, 12, 1);
        let p = demand("a", 500, Some(d(2026, 11, 1)), DemandStatus::Processing);
        assert_eq!(due_state(&p, today), DueState::NotPayable);
        let snap = FeeSnapshot {
            demands: vec![
                p,
                demand("b", 300, Some(d(2026, 11, 20)), DemandStatus::Pending),
                demand("c", 200, Some(d(2026, 12, 20)), DemandStatus::Pending),
            ],
            receipts: vec![rcpt("r", None, FeeCategory::Tuition, 700)],
            ..Default::default()
        };
        let t = totals(&snap, today);
        assert_eq!(t.due, Paise(500));
        assert_eq!(t.overdue, Paise(300));
        assert_eq!(t.processing, Paise(500));
        assert_eq!(t.paid, Paise(700));
        assert_eq!(t.next_due, Some(d(2026, 11, 20)));
    }

    #[test]
    fn home_tile_rounds_up() {
        assert_eq!(home_fee_due_inr(None), None);
        let snap = |p| FeeSnapshot {
            demands: vec![demand("a", p, None, DemandStatus::Pending)],
            ..Default::default()
        };
        assert_eq!(home_fee_due_inr(Some(&snap(50))), Some(1));
        assert_eq!(home_fee_due_inr(Some(&snap(10_000))), Some(100));
        assert_eq!(home_fee_due_inr(Some(&FeeSnapshot::default())), Some(0));
    }

    #[test]
    fn indian_grouping() {
        assert_eq!(format_inr(Paise(0)), "₹0");
        assert_eq!(format_inr(Paise(99_900)), "₹999");
        assert_eq!(format_inr(Paise(12_345_600)), "₹1,23,456");
        assert_eq!(format_inr(Paise(123_450)), "₹1,234.50");
        assert_eq!(format_inr(Paise(4_500_000)), "₹45,000");
        assert_eq!(format_inr(Paise(5)), "₹0.05");
    }

    #[test]
    fn date_year_only_when_different() {
        let today = d(2026, 12, 1);
        assert_eq!(format_date(d(2026, 12, 15), today), "15 Dec");
        assert_eq!(format_date(d(2027, 1, 5), today), "5 Jan 2027");
    }

    #[test]
    fn labels() {
        assert_eq!(due_label(DueState::DueToday).as_deref(), Some("Due today"));
        assert_eq!(
            due_label(DueState::DueSoon { days_left: 3 }).as_deref(),
            Some("Due in 3 days")
        );
        assert_eq!(
            due_label(DueState::Overdue { days_late: 1 }).as_deref(),
            Some("Overdue by 1 day")
        );
        assert_eq!(due_label(DueState::NoDate), None);
    }

    #[test]
    fn grouping_orders_by_urgency_and_keeps_every_demand() {
        let today = d(2026, 12, 1);
        let mut mess = demand("m", 1, Some(d(2026, 11, 1)), DemandStatus::Pending);
        mess.category = FeeCategory::Mess;
        let items = vec![
            demand("t-late", 1, Some(d(2027, 1, 1)), DemandStatus::Pending),
            demand("t-proc", 1, None, DemandStatus::Processing),
            demand("t-over", 1, Some(d(2026, 12, 20)), DemandStatus::Pending),
            mess,
        ];
        let g = group_demands(&items, today);
        assert_eq!(g[0].0, FeeCategory::Mess);
        assert_eq!(g[1].1.len(), 3);
        assert_eq!(g[1].1[0].id.0, "t-over");
        assert_eq!(g[1].1[2].id.0, "t-proc");
    }

    #[test]
    fn receipts_sort_and_filter() {
        let rs = vec![
            rcpt("1", None, FeeCategory::Mess, 1),
            rcpt("2", Some(d(2026, 1, 1)), FeeCategory::Tuition, 1),
            rcpt("3", Some(d(2026, 3, 1)), FeeCategory::Mess, 1),
        ];
        let ids: Vec<_> = sort_receipts(&rs).into_iter().map(|r| r.id.0).collect();
        assert_eq!(ids, ["3", "2", "1"]);
        assert_eq!(filter_receipts(&rs, &[]).len(), 3);
        assert_eq!(filter_receipts(&rs, &[FeeCategory::Mess]).len(), 2);
    }
}
