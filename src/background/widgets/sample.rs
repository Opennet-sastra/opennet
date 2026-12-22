//! Made-up cards for trying the home-screen widgets without portal data
//! (Settings → Developer tools → "Sample data in home widgets"). Dev and debug
//! builds only: [`super::super::widget_samples_enabled`] is always false in
//! the official app.

use super::{class::ClassCard, list, mess::MessCard, Attendance};
use crate::features::timetable::{logic::short_date_label, model::LocalDateTime};

pub fn attendance() -> Attendance {
    Attendance {
        percent: "86.42%".into(),
        absent: 11,
        updated: "Sample data".into(),
    }
}

pub fn class() -> ClassCard {
    ClassCard {
        label: "NOW".into(),
        title: "Operating Systems".into(),
        detail: "9:45–10:45 AM · VKJ 204".into(),
        next: "Next · 10:45–11:45 AM · Computer Networks".into(),
    }
}

pub fn list(now: LocalDateTime) -> list::ListCard {
    let shown = list::target_date(now);
    let label = if shown == now.date {
        "Today"
    } else {
        "Tomorrow"
    };
    let row = |start: &str, end: &str, title: &str, detail: &str, kind| list::Row {
        start: start.into(),
        end: end.into(),
        title: title.into(),
        detail: detail.into(),
        kind,
    };
    list::ListCard {
        header: format!("{label} · {}", short_date_label(shown)),
        rows: vec![
            row(
                "8:45",
                "9:45",
                "Database Management Systems",
                "VKJ 204",
                "class",
            ),
            row("9:45", "10:45", "Operating Systems", "VKJ 204", "class"),
            row("10:45", "11:45", "Computer Networks", "VKJ 112", "class"),
            row("11:45", "12:45", "Lunch", "", "lunch"),
            row("12:45", "1:45", "Free hour", "", "free"),
            row(
                "1:45",
                "2:45",
                "Design and Analysis of Algorithms",
                "LTC 3",
                "class",
            ),
            row("2:45", "4:45", "Networks Lab", "CSE Lab 2", "class"),
        ],
        empty: String::new(),
    }
}

/// Twelve dishes, more than any card size shows, to try the "+N more" line.
pub fn mess(now: LocalDateTime) -> MessCard {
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
        subtitle: format!("Sample Mess · Odd week · {}", short_date_label(now.date)),
        items: items.iter().map(|s| (*s).to_string()).collect(),
        special: "Special: Payasam".into(),
        message: String::new(),
        tap: "home".into(),
    }
}
