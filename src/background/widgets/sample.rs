//! Made-up cards for trying the home-screen widgets without portal data
//! (Settings → Developer tools → "Sample data in home widgets"). Dev and debug
//! builds only: [`super::super::widget_samples_enabled`] is always false in
//! the official app.

use super::{class::ClassCard, list, long_date, mess::MessCard, Attendance};
use crate::features::timetable::model::LocalDateTime;

pub fn attendance() -> Attendance {
    Attendance {
        percent: "86.42%".into(),
        fill: 86.42,
        target: 75,
        below: false,
        absent: 11,
        updated: "Sample data".into(),
    }
}

pub fn class(now: LocalDateTime) -> ClassCard {
    ClassCard {
        header: long_date(now.date),
        label: "Now",
        title: "Operating Systems".into(),
        time: "9:45 - 10:45 AM".into(),
        venue: "VKJ 204".into(),
        note: "",
        next: "Computer Networks".into(),
        next_at: "11:00 AM".into(),
    }
}

pub fn list(now: LocalDateTime) -> list::ListCard {
    let row = |state, start: &str, end: &str, title: &str, detail: &str| list::Row {
        start: start.into(),
        end: end.into(),
        title: title.into(),
        detail: detail.into(),
        state,
        pause: detail.is_empty(),
    };
    list::ListCard {
        day: "Today",
        header: long_date(now.date),
        rows: vec![
            row(
                "past",
                "08:45",
                "09:45",
                "Database Management Systems",
                "VKJ 204",
            ),
            row("now", "09:45", "10:45", "Operating Systems", "VKJ 204"),
            row("later", "11:00", "12:00", "Computer Networks", "VKJ 112"),
            row("later", "12:00", "01:00", "Lunch", ""),
            row("later", "01:00", "02:00", "Free", ""),
            row(
                "later",
                "02:00",
                "03:00",
                "Design and Analysis of Algorithms",
                "LTC 3",
            ),
            row("later", "03:15", "04:15", "Networks Lab", "CSE Lab 2"),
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
        place: "Sample mess".into(),
        items: items.iter().map(|s| (*s).to_string()).collect(),
        special: "Special: Payasam".into(),
        message: String::new(),
        tap: "home".into(),
    }
}
