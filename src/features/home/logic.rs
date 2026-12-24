//! Pure helpers for the home dashboard (no IO, no clock): text and number
//! formatting derived from cached sastrakit rows. Unit-tested.

use sastrakit::{FeesView, MealView, SemesterResultView};

use crate::features::timetable::logic::{
    add_days, format_hm, short_date_label, weekday_of, weekday_short,
};
use crate::features::timetable::model::{
    DayOrder, LocalDate, NoClassReason, NowStatus, SlotKind, UpcomingClass, Weekday,
};
use crate::features::timetable::ui::day_note::weekday_name;
use crate::features::timetable::ui::now_banner::{now_text, NowText};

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

/// How old the shown attendance is; `None` before the first sync.
pub fn synced_line(last_success: Option<i64>, now: i64) -> Option<String> {
    let sync = last_success.filter(|t| *t > 0)?;
    Some(match now.saturating_sub(sync) / 60 {
        ..=0 => "Updated just now".to_owned(),
        m @ 1..=59 => format!("Updated {m} min ago"),
        m @ 60..=1439 => format!("Updated {} h ago", m / 60),
        m @ 1440..=2879 => "Updated 1 day ago".to_owned(),
        m => format!("Updated {} days ago", m / 1440),
    })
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

/// Short rupee amount for a half-width tile: below ₹1 lakh the exact amount
/// (`format_inr`), above it lakhs or crores to two decimals, trailing zeros
/// dropped: 125000 -> "₹1.25 L", 150000 -> "₹1.5 L", 12345678 -> "₹1.23 Cr".
pub fn compact_inr(amount: u64) -> String {
    const LAKH: u64 = 100_000;
    const CRORE: u64 = 10_000_000;
    // Hundredths of the unit, rounded half up.
    let hundredths = |unit: u64| (amount * 100 + unit / 2) / unit;
    let (h, unit) = if amount < LAKH {
        return format_inr(amount);
    } else if amount < CRORE && hundredths(LAKH) < 10_000 {
        (hundredths(LAKH), "L")
    } else {
        (hundredths(CRORE), "Cr")
    };
    let (whole, frac) = (h / 100, h % 100);
    match frac {
        0 => format!("₹{whole} {unit}"),
        f if f % 10 == 0 => format!("₹{whole}.{} {unit}", f / 10),
        f => format!("₹{whole}.{f:02} {unit}"),
    }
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

/// Value and hint for the Today tile. `weekday` is today's real weekday,
/// `classes` the number of classes today's schedule holds.
/// "5 classes" / "Follows Mon's order" (a swapped day), "Holiday" / "Pongal",
/// "Exam day" / "CIA II", "Sunday".
pub fn today_tile(order: &DayOrder, weekday: Weekday, classes: usize) -> (String, Option<String>) {
    // The calendar often names a day just "No classes": say it once.
    let named = |value: &str, n: &str| {
        let n = n.trim();
        let hint = (!n.is_empty() && !n.eq_ignore_ascii_case(value)).then(|| n.to_string());
        (value.to_string(), hint)
    };
    match order {
        DayOrder::NoClasses(NoClassReason::Sunday) => ("Sunday".into(), None),
        DayOrder::NoClasses(NoClassReason::Holiday(n)) => named("Holiday", n),
        DayOrder::NoClasses(NoClassReason::Exams(n)) => named("Exam day", n),
        DayOrder::NoClasses(NoClassReason::Event(n)) => named("No classes", n),
        DayOrder::Follows(_) | DayOrder::Unknown => {
            let value = match classes {
                0 => "No classes".to_string(),
                1 => "1 class".to_string(),
                n => format!("{n} classes"),
            };
            let hint = match order {
                DayOrder::Follows(wd) if *wd != weekday => {
                    Some(format!("Follows {}'s order", weekday_short(*wd)))
                }
                _ => None,
            };
            (value, hint)
        }
    }
}

/// "Tomorrow: Physics at 8:45", "Monday: …", or a date a week or more away.
pub fn upcoming_line(next: &UpcomingClass, today: LocalDate) -> Option<String> {
    let SlotKind::Class(class) = &next.slot.kind else {
        return None;
    };
    let day = (1..7)
        .find(|n| add_days(today, *n) == next.date)
        .map_or_else(
            || short_date_label(next.date),
            |n| match n {
                1 => "Tomorrow".to_string(),
                _ => weekday_name(weekday_of(next.date)).to_string(),
            },
        );
    Some(format!(
        "{day}: {} at {}",
        class.course.name,
        format_hm(next.slot.period.start)
    ))
}

/// Home's first card: the class running now or coming next, or what kind of
/// day it is. `classes` is `None` before the timetable was ever loaded;
/// `upcoming` is the line for the next teaching day, when it is known.
pub fn now_card(
    status: Option<&NowStatus>,
    order: &DayOrder,
    weekday: Weekday,
    classes: Option<usize>,
    upcoming: Option<String>,
) -> NowText {
    let teaching = matches!(order, DayOrder::Follows(_) | DayOrder::Unknown);
    let today = |title: String, details: Vec<String>| NowText {
        when: Some("Today".to_string()),
        title,
        details,
    };
    // A teaching day before the first load: don't say "No classes".
    if teaching && classes.is_none() {
        return today(
            "Class day".into(),
            vec!["Open Timetable to see your classes".into()],
        );
    }
    let (value, hint) = today_tile(order, weekday, classes.unwrap_or(0));
    // "Follows Mon's order" -> "5 classes today · Mon's order" on a swapped day.
    let swapped = hint
        .as_deref()
        .and_then(|h| h.strip_prefix("Follows "))
        .map_or_else(String::new, |o| format!(" · {o}"));
    if teaching && classes.is_some_and(|n| n > 0) {
        match status {
            Some(NowStatus::DoneForDay) => {
                // "Mon's order" still explains a swapped day once it is over.
                let order = swapped.strip_prefix(" · ").map(str::to_string);
                return today(
                    "Done for today".into(),
                    order.into_iter().chain(upcoming).collect(),
                );
            }
            Some(live) => {
                if let Some(mut text) = now_text(live) {
                    text.details.push(format!("{value} today{swapped}"));
                    return text;
                }
            }
            None => {}
        }
    }
    today(value, hint.into_iter().chain(upcoming).collect())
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

    #[test]
    fn compact_inr_uses_lakhs_and_crores() {
        assert_eq!(compact_inr(0), "₹0");
        assert_eq!(compact_inr(99_999), "₹99,999");
        assert_eq!(compact_inr(100_000), "₹1 L");
        assert_eq!(compact_inr(125_000), "₹1.25 L");
        assert_eq!(compact_inr(150_000), "₹1.5 L");
        assert_eq!(compact_inr(123_456), "₹1.23 L");
        assert_eq!(compact_inr(9_999_999), "₹1 Cr");
        assert_eq!(compact_inr(12_345_678), "₹1.23 Cr");
        assert_eq!(compact_inr(1_234_567_890), "₹123.46 Cr");
    }

    use super::*;
    use crate::features::timetable::model::{
        ClassInfo, ClockTime, Course, PeriodNo, PeriodSlot, ResolvedSlot, SlotSource,
    };
    use sastrakit::FeeDueView;

    fn class(name: &str, start: u16) -> ResolvedSlot {
        ResolvedSlot {
            period: PeriodSlot {
                no: PeriodNo(1),
                start: ClockTime(start),
                end: ClockTime(start + 50),
            },
            kind: SlotKind::Class(ClassInfo {
                course: Course {
                    name: name.into(),
                    ..Course::default()
                },
                room: None,
                faculty: None,
                is_lab: false,
                note: None,
                color_index: 0,
                source: SlotSource::Portal,
            }),
        }
    }

    #[test]
    fn now_card_leads_with_the_class() {
        let status = NowStatus::Break {
            next: class("Physics", 660),
            starts_in_min: 25,
        };
        let text = now_card(
            Some(&status),
            &DayOrder::Follows(Weekday::Mon),
            Weekday::Sat,
            Some(5),
            None,
        );
        assert_eq!(text.when.as_deref(), Some("Next class · in 25 min"));
        assert_eq!(text.title, "Physics");
        assert_eq!(text.details, ["11:00", "5 classes today · Mon's order"]);
    }

    #[test]
    fn now_card_is_true_on_days_without_a_class_to_name() {
        let monday = DayOrder::Follows(Weekday::Mon);
        let later = || Some("Tomorrow: Physics at 8:45".to_string());
        let card = |status: Option<&NowStatus>, order: &DayOrder, classes, upcoming| {
            let text = now_card(status, order, Weekday::Mon, classes, upcoming);
            assert_eq!(text.when.as_deref(), Some("Today"));
            (text.title, text.details)
        };
        let done = NowStatus::DoneForDay;
        assert_eq!(
            card(Some(&done), &monday, Some(5), later()),
            ("Done for today".into(), vec![later().unwrap()])
        );
        let friday = DayOrder::Follows(Weekday::Fri);
        assert_eq!(
            card(Some(&done), &friday, Some(5), None),
            ("Done for today".into(), vec!["Fri's order".into()])
        );
        // No classes at all is not "done".
        assert_eq!(
            card(Some(&done), &monday, Some(0), None),
            ("No classes".into(), vec![])
        );
        assert_eq!(
            card(None, &monday, None, None),
            (
                "Class day".into(),
                vec!["Open Timetable to see your classes".into()]
            )
        );
        let pongal = DayOrder::NoClasses(NoClassReason::Holiday("Pongal".into()));
        assert_eq!(
            card(None, &pongal, None, None),
            ("Holiday".into(), vec!["Pongal".into()])
        );
        let sunday = DayOrder::NoClasses(NoClassReason::Sunday);
        assert_eq!(
            card(None, &sunday, Some(0), later()),
            ("Sunday".into(), vec![later().unwrap()])
        );
    }

    #[test]
    fn upcoming_line_names_the_day() {
        let today = LocalDate {
            year: 2026,
            month: 9,
            day: 4, // a Friday
        };
        let on = |days| {
            let next = UpcomingClass {
                date: add_days(today, days),
                slot: class("Physics", 525),
            };
            upcoming_line(&next, today).unwrap()
        };
        assert_eq!(on(1), "Tomorrow: Physics at 8:45");
        assert_eq!(on(3), "Monday: Physics at 8:45");
        assert_eq!(on(10), "Mon, 14 Sep: Physics at 8:45");
    }

    #[test]
    fn today_tile_says_no_classes_once() {
        let order = DayOrder::NoClasses(NoClassReason::Event(" No Classes ".into()));
        let tile = today_tile(&order, Weekday::Thu, 0);
        assert_eq!(tile, ("No classes".to_string(), None));
    }

    #[test]
    fn today_tile_names_the_day() {
        use NoClassReason::{Event, Exams, Holiday, Sunday};
        let tile = |order, wd, n| today_tile(&order, wd, n);
        assert_eq!(
            tile(DayOrder::Follows(Weekday::Tue), Weekday::Tue, 5),
            ("5 classes".into(), None)
        );
        assert_eq!(
            tile(DayOrder::Follows(Weekday::Mon), Weekday::Sat, 1),
            ("1 class".into(), Some("Follows Mon's order".into()))
        );
        assert_eq!(
            tile(DayOrder::Follows(Weekday::Wed), Weekday::Wed, 0),
            ("No classes".into(), None)
        );
        assert_eq!(
            tile(
                DayOrder::NoClasses(Holiday("Pongal".into())),
                Weekday::Thu,
                0
            ),
            ("Holiday".into(), Some("Pongal".into()))
        );
        assert_eq!(
            tile(DayOrder::NoClasses(Exams("CIA II".into())), Weekday::Mon, 0),
            ("Exam day".into(), Some("CIA II".into()))
        );
        assert_eq!(
            tile(DayOrder::NoClasses(Event(" ".into())), Weekday::Fri, 0),
            ("No classes".into(), None)
        );
        assert_eq!(
            tile(DayOrder::NoClasses(Sunday), Weekday::Sun, 0),
            ("Sunday".into(), None)
        );
        assert_eq!(
            tile(DayOrder::Unknown, Weekday::Sat, 0),
            ("No classes".into(), None)
        );
    }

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
    fn synced_line_gives_the_age_once_there_is_one() {
        assert_eq!(synced_line(None, 100), None);
        assert_eq!(synced_line(Some(0), 100), None);
        let at = |now: i64| synced_line(Some(1_000), 1_000 + now).unwrap_or_default();
        assert_eq!(at(-50), "Updated just now");
        assert_eq!(at(59), "Updated just now");
        assert_eq!(at(300), "Updated 5 min ago");
        assert_eq!(at(7_200), "Updated 2 h ago");
        assert_eq!(at(90_000), "Updated 1 day ago");
        assert_eq!(at(200_000), "Updated 2 days ago");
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
