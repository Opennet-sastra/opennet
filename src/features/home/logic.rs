//! Pure helpers for the home dashboard (no IO, no clock): text and number
//! formatting derived from cached sastrakit rows. Unit-tested.

use sastrakit::{FeesView, MealView, SemesterResultView};

use crate::features::timetable::model::{DayOrder, NoClassReason};

/// First word of the portal name, title-cased ("PUNITH KUMAR" -> "Punith").
pub fn first_name(full: &str) -> Option<String> {
    let word = full.split_whitespace().next()?;
    let mut chars = word.chars();
    let head = chars.next()?;
    Some(
        head.to_uppercase()
            .chain(chars.flat_map(char::to_lowercase))
            .collect(),
    )
}

/// Latest published CGPA ("8.42"); `None` before any result is stored.
pub fn latest_cgpa(results: &[SemesterResultView]) -> Option<String> {
    results
        .iter()
        .filter(|r| r.cgpa.is_some())
        .max_by_key(|r| r.semester_no)
        .and_then(|r| r.cgpa)
        .map(|c| format!("{c:.2}"))
}

/// Outstanding fee in whole rupees. `None` when sastrakit holds no fee data
/// at all (so "₹0" is never shown for "unknown").
pub fn fee_due_inr(fees: &FeesView) -> Option<u64> {
    if fees.dues.is_empty() && fees.receipts.is_empty() {
        return None;
    }
    let paise: i64 = fees
        .dues
        .iter()
        .map(|d| (d.amount_paise - d.paid_paise.unwrap_or(0)).max(0))
        .sum();
    Some(u64::try_from(paise / 100).unwrap_or(0))
}

/// Indian digit grouping with the rupee sign: 125000 -> "₹1,25,000".
pub fn format_inr(amount: u64) -> String {
    let digits = amount.to_string();
    let (head, tail) = digits.split_at(digits.len().saturating_sub(3));
    let mut groups: Vec<&str> = Vec::new();
    let mut rest = head;
    while rest.len() > 2 {
        let (a, b) = rest.split_at(rest.len() - 2);
        groups.push(b);
        rest = a;
    }
    if !rest.is_empty() {
        groups.push(rest);
    }
    groups.reverse();
    groups.push(tail);
    format!("₹{}", groups.join(","))
}

/// Value and hint for the "day type" stat tile.
pub fn day_type(order: &DayOrder, has_classes: bool) -> &'static str {
    match order {
        DayOrder::NoClasses(NoClassReason::Sunday) => "Sunday",
        DayOrder::NoClasses(NoClassReason::Holiday(_)) => "Holiday",
        DayOrder::NoClasses(NoClassReason::Exams(_)) => "Exam day",
        DayOrder::NoClasses(NoClassReason::Event(_)) => "No classes",
        DayOrder::Follows(_) | DayOrder::Unknown if has_classes => "Class day",
        _ => "No classes",
    }
}

/// Why there are no classes, for the empty state message.
pub fn no_class_message(order: &DayOrder) -> String {
    match order {
        DayOrder::NoClasses(NoClassReason::Sunday) => "It's Sunday. Enjoy the day off.".into(),
        DayOrder::NoClasses(
            NoClassReason::Holiday(n) | NoClassReason::Exams(n) | NoClassReason::Event(n),
        ) if !n.is_empty() => n.clone(),
        _ => "Nothing is scheduled for today.".into(),
    }
}

/// The meal to show at `hour` (0-23): breakfast until 10, lunch until 15,
/// snacks until 18, dinner after. Falls back to the first meal with items.
pub fn pick_meal(meals: &[MealView], hour: u32) -> Option<&MealView> {
    let want = match hour {
        0..=9 => "breakfast",
        10..=14 => "lunch",
        15..=17 => "snacks",
        _ => "dinner",
    };
    meals
        .iter()
        .find(|m| m.meal.eq_ignore_ascii_case(want) && !m.items.is_empty())
        .or_else(|| meals.iter().find(|m| !m.items.is_empty()))
}

/// "Sambar · Rasam · Poriyal · Curd +3 more" (at most four items shown).
pub fn items_line(items: &[String]) -> String {
    const SHOWN: usize = 4;
    let head = items
        .iter()
        .take(SHOWN)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(" · ");
    match items.len().saturating_sub(SHOWN) {
        0 => head,
        n => format!("{head} +{n} more"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sastrakit::FeeDueView;

    fn due(amount: i64, paid: Option<i64>) -> FeeDueView {
        FeeDueView {
            demand_key: "k".into(),
            source: None,
            category: None,
            fee_type: "Tuition".into(),
            academic_year: None,
            amount_paise: amount,
            paid_paise: paid,
            due_date: None,
            status: None,
            semester: None,
        }
    }

    fn meal(name: &str, items: &[&str]) -> MealView {
        MealView {
            meal: name.into(),
            items: items.iter().map(|s| (*s).into()).collect(),
        }
    }

    #[test]
    fn first_name_title_cases() {
        assert_eq!(first_name("PUNITH KUMAR").as_deref(), Some("Punith"));
        assert_eq!(first_name("  "), None);
    }

    #[test]
    fn cgpa_takes_latest_semester_with_value() {
        let r = |s, c| SemesterResultView {
            semester_no: s,
            sgpa: None,
            cgpa: c,
        };
        assert_eq!(
            latest_cgpa(&[r(1, Some(8.0)), r(3, Some(8.416)), r(4, None)]).as_deref(),
            Some("8.42")
        );
        assert_eq!(latest_cgpa(&[]), None);
    }

    #[test]
    fn fee_due_sums_outstanding_only() {
        assert_eq!(fee_due_inr(&FeesView::default()), None);
        let fees = FeesView {
            dues: vec![due(1_000_00, Some(400_00)), due(500_00, Some(900_00))],
            receipts: vec![],
        };
        assert_eq!(fee_due_inr(&fees), Some(600));
    }

    #[test]
    fn inr_uses_indian_grouping() {
        assert_eq!(format_inr(0), "₹0");
        assert_eq!(format_inr(999), "₹999");
        assert_eq!(format_inr(1000), "₹1,000");
        assert_eq!(format_inr(125_000), "₹1,25,000");
        assert_eq!(format_inr(12_345_678), "₹1,23,45,678");
    }

    #[test]
    fn day_type_labels() {
        assert_eq!(
            day_type(&DayOrder::NoClasses(NoClassReason::Sunday), false),
            "Sunday"
        );
        assert_eq!(day_type(&DayOrder::Unknown, true), "Class day");
        assert_eq!(day_type(&DayOrder::Unknown, false), "No classes");
    }

    #[test]
    fn meal_follows_the_clock_with_fallback() {
        let meals = [
            meal("Breakfast", &["Idli"]),
            meal("Lunch", &["Rice", "Dal"]),
            meal("Dinner", &[]),
        ];
        assert_eq!(pick_meal(&meals, 12).unwrap().meal, "Lunch");
        assert_eq!(pick_meal(&meals, 20).unwrap().meal, "Breakfast");
        assert!(pick_meal(&[], 12).is_none());
    }

    #[test]
    fn items_line_truncates() {
        let items: Vec<String> = ["A", "B", "C", "D", "E", "F"]
            .iter()
            .map(|s| (*s).into())
            .collect();
        assert_eq!(items_line(&items), "A · B · C · D +2 more");
        assert_eq!(items_line(&items[..2]), "A · B");
    }
}
