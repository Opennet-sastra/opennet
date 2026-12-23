//! Made-up cards for trying the home-screen widgets without portal data
//! (Settings → Developer tools → "Sample data in home widgets"). Dev and debug
//! builds only: [`super::super::widget_samples_enabled`] is always false in
//! the official app.

use super::{class::ClassCard, list, long_date, mess::MessCard, Attendance};
use crate::features::timetable::model::LocalDateTime;

pub fn attendance() -> Attendance {
    Attendance {
        percent: "86.42%".into(),
        absent: 11,
        updated: "Sample data".into(),
    }
}

pub fn class(now: LocalDateTime) -> ClassCard {
    ClassCard {
        header: long_date(now.date),
        title: "Operating Systems".into(),
        time: "9:45 AM - 10:45 AM".into(),
        venue: "VKJ 204".into(),
        next: "Next: Computer Networks @ 11:00 AM".into(),
        tone: "accent",
    }
}

pub fn list(now: LocalDateTime) -> list::ListCard {
    let row = |start: &str, end: &str, title: &str, detail: &str| list::Row {
        start: start.into(),
        end: end.into(),
        title: title.into(),
        detail: detail.into(),
    };
    list::ListCard {
        header: long_date(list::target_date(now)),
        rows: vec![
            row("08:45", "09:45", "Database Management Systems", "VKJ 204"),
            row("09:45", "10:45", "Operating Systems", "VKJ 204"),
            row("11:00", "12:00", "Computer Networks", "VKJ 112"),
            row("12:00", "01:00", "🍽️ Lunch Break", ""),
            row("01:00", "02:00", "🆓 Free Hour", ""),
            row(
                "02:00",
                "03:00",
                "Design and Analysis of Algorithms",
                "LTC 3",
            ),
            row("03:15", "04:15", "Networks Lab", "CSE Lab 2"),
        ],
        empty: None,
    }
}

/// Twelve dishes, more than most card sizes show, to try scrolling.
pub fn mess() -> MessCard {
    let items = [
        "Chappathi",
        "Veg Salna",
        "White Rice",
        "Milagu Kozhambu",
        "Paruppu Rasam",
        "Cabbage Poriyal",
        "Appalam",
        "Curd",
        "Pickle",
        "Banana",
        "Buttermilk",
        "Payasam",
    ];
    MessCard {
        state: "ready",
        title: "Lunch".into(),
        items: items.iter().map(|s| (*s).to_string()).collect(),
        special: "Special: Payasam".into(),
        message: String::new(),
        tap: "home".into(),
    }
}
