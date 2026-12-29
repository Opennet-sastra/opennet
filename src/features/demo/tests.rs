use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use chrono::{Datelike, NaiveDate, NaiveDateTime, Weekday};
use sastrakit::{HttpClient, HttpMethod, HttpRequest, SyncOptions};

use super::*;
use crate::features::academic_calendar::service::CalendarService;
use crate::features::account::service as account;
use crate::features::attendance::{self, semester_progress};
use crate::features::auth::{accounts, service as auth};
use crate::features::exam_schedule::service as exams;
use crate::features::fees::service as fees;
use crate::features::mess::{model::MessId, service::MessService};
use crate::features::timetable::service::TimetableService;

/// Stands in for the app's real data folder; removed on drop. The demo switch
/// is per thread in tests.
struct Real(PathBuf);

impl Real {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "opennet-demo-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("accounts.json"), "real accounts").unwrap();
        std::fs::write(dir.join("google-session.json"), "real session").unwrap();
        Self(dir)
    }

    fn enter(&self) -> PathBuf {
        create(&self.0, &prefs::Appearance::default()).unwrap()
    }
}

impl Drop for Real {
    fn drop(&mut self) {
        crate::core::demo::set(None);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn day(y: i32, m: u32, d: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(y, m, d)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap()
}

#[test]
fn the_demo_is_signed_in_and_every_screen_has_data() {
    let real = Real::new();
    real.enter();
    let registry = accounts::load();
    let kit = auth::open_kit(&registry.active).unwrap().kit;
    assert!(kit.is_logged_in());
    assert_eq!(registry.accounts.len(), 1);
    let me = kit.profile().unwrap().unwrap();
    assert_eq!(me.name.as_deref(), Some("Demo Student"));

    let courses = attendance::service::read_courses(&kit).unwrap();
    assert_eq!(courses.len(), 7);
    let percent = |c: &attendance::model::AttendanceRecord| {
        f64::from(c.present_hours) / f64::from(c.total_hours) * 100.0
    };
    let low = courses.iter().filter(|c| percent(c) < 75.0).count();
    assert_eq!(low, 1, "one course needs attention");
    assert_ne!(attendance::service::read_days(&kit).unwrap().len(), 0);
    assert_ne!(kit.internal_marks().unwrap().len(), 0);
    assert_eq!(kit.grades().unwrap().len(), 20);
    let results = kit.semester_results().unwrap();
    assert_eq!(results.len(), 4);
    assert!(results
        .iter()
        .all(|r| r.cgpa.is_some_and(|c| c > 7.0 && c < 10.0)));
    assert!(TimetableService::new(kit.clone()).cached().is_some());
    assert_eq!(exams::read_exams(&kit, &[]).len(), 10);
    let money = fees::read(&kit).unwrap();
    assert_eq!((money.demands.len(), money.receipts.len()), (2, 3));
    assert_ne!(kit.announcements().unwrap().len(), 0);
    assert_ne!(kit.hostel_logs().unwrap().len(), 0);

    let details = crate::features::student_details::service::load(&kit).unwrap();
    assert!(details.is_complete() && details.prompted);
    let today = semester_progress::service::today();
    let calendar = semester_progress::service::cached(&kit).unwrap();
    let progress = semester_progress::service::progress_from(&calendar, &kit, today).unwrap();
    assert!(progress.hours_total > 0);
    assert!(MessService::new()
        .unwrap()
        .cached(&MessId("boys_mess".into()))
        .is_some());
    assert!(crate::features::faculty::service::cached().is_some());
    forget_faculty();

    let session = account::load_session().unwrap();
    let reg = crate::features::friends::cloud::student_reg(&session.user.email);
    assert_eq!(reg.as_deref(), Some(me.reg_number.as_str()));
    let friends = crate::features::friends::store::load();
    assert_eq!(friends.len(), 2);
    assert!(friends.iter().all(|f| !f.timetable.slots.is_empty()));
}

fn forget_faculty() {
    crate::features::faculty::service::forget();
}

#[test]
fn it_fills_on_any_day_of_the_year() {
    let real = Real::new();
    let mut date = day(2026, 12, 28);
    for _ in 0..60 {
        let dir = real.0.join(format!("d{}", date.format("%m%d")));
        std::fs::create_dir_all(&dir).unwrap();
        crate::core::demo::set(Some(dir.clone()));
        seed::fill(date).unwrap();
        let track = crate::features::academic_calendar::model::TrackId("btech".into());
        let calendar = CalendarService::new().unwrap().cached(&track);
        assert!(calendar.is_some(), "{date}");
        let kit = auth::open_kit(&accounts::load().active).unwrap().kit;
        let exams = kit.exam_schedule().unwrap();
        assert!(
            exams
                .iter()
                .filter_map(|e| e.exam_date)
                .all(|d| d.weekday() != Weekday::Sun && d > date.date()),
            "{date}"
        );
        drop(kit);
        std::fs::remove_dir_all(&dir).unwrap();
        // Every weekday, in every part of the year.
        date += chrono::Duration::days(8);
    }
}

#[test]
fn real_files_are_never_touched_and_leaving_deletes_the_demo() {
    let real = Real::new();
    let dir = real.enter();
    assert!(dir.starts_with(real.0.join(FOLDER)));
    assert_eq!(prefs::data_dir().as_deref(), Some(dir.as_path()));
    // Writes land in the demo's folder.
    accounts::save(&accounts::load());
    account::clear_session();
    {
        let _kit = auth::open_kit(&accounts::load().active).unwrap();
    }
    crate::core::demo::set(None);
    delete(&dir);

    assert!(!real.0.join(FOLDER).exists());
    assert_ne!(prefs::data_dir().as_deref(), Some(dir.as_path()));
    let text_of = |name: &str| std::fs::read_to_string(real.0.join(name)).unwrap();
    assert_eq!(text_of("accounts.json"), "real accounts");
    assert_eq!(text_of("google-session.json"), "real session");
    assert_eq!(std::fs::read_dir(&real.0).unwrap().count(), 2);
}

#[test]
fn a_demo_that_cannot_start_leaves_nothing_on() {
    let real = Real::new();
    // A file where the demo's folder goes.
    std::fs::write(real.0.join(FOLDER), "").unwrap();
    assert!(create(&real.0, &prefs::Appearance::default()).is_err());
    assert!(!active());
}

#[tokio::test]
async fn nothing_can_reach_a_server() {
    let request = HttpRequest {
        method: HttpMethod::Get,
        url: "https://webstream.sastra.edu/".into(),
        headers: Vec::new(),
        form: Vec::new(),
    };
    assert!(kit::NoNetwork.send(request).await.is_err());

    let real = Real::new();
    real.enter();
    // The shared client, even for a host that exists on every machine.
    let answer = crate::core::supabase::http()
        .get("http://localhost/")
        .send()
        .await;
    assert!(answer.unwrap_err().is_connect());
    let config = crate::core::supabase::SupabaseConfig::from_build_env().unwrap();
    assert_eq!(config.url, "https://demo.invalid");
    assert_eq!(
        crate::features::campus_map::presence_server::url().as_deref(),
        Some("https://demo.invalid")
    );

    let kit = auth::open_kit(&accounts::load().active).unwrap().kit;
    let report = crate::core::sync_worker::sync(&kit, SyncOptions::default())
        .await
        .unwrap();
    assert!(report.failed.is_empty() && !report.updated.is_empty());
    assert!(kit.login("000000009", "x").await.is_err());
    assert!(crate::features::app_update::service::fetch_latest()
        .await
        .is_err());
    assert!(crate::features::friends::service::fetch_timetable(
        "000000009",
        day(2006, 1, 1).date(),
        0
    )
    .await
    .is_err());
}

#[test]
fn the_made_up_friends_answer_like_the_service() {
    server::reset();
    let get = || server::call(&reqwest::Method::GET, "/roster", None).unwrap();
    assert!(get().contains("demo-friend-1") && get().contains("demo-friend-2"));
    assert_eq!(server::places().as_array().unwrap().len(), 2);
    assert!(server::places()[0]["s"].is_i64());
    server::call(&reqwest::Method::DELETE, "/friends/000000002", None).unwrap();
    assert!(!get().contains("demo-friend-1"));
    assert_eq!(server::places().as_array().unwrap().len(), 1);
    assert!(server::call(&reqwest::Method::POST, "/requests", None).is_err());
    server::reset();
}

/// Two signed-in accounts: each has its own database, where the student is
/// row 1. A file saved for one must not show up for the other.
#[test]
fn two_accounts_keep_their_own_id_card() {
    use crate::core::student_files::{self, StudentFile};
    use crate::features::student_details::id_card;

    let real = Real::new();
    let base = real.enter();
    let sign_in = |reg: &str| {
        let dir = base.join("two-accounts").join(reg);
        let record = sastrakit::storage::StudentRecord {
            reg_number: reg.to_owned(),
            name: Some(reg.to_owned()),
            program: None,
            school: None,
            department: None,
            current_semester: None,
            residence: None,
        };
        open_kit(&dir)
            .unwrap()
            .store()
            .upsert_student(&record)
            .unwrap();
        // Opened again, now that a student is stored: signed in.
        open_kit(&dir).unwrap()
    };
    let (first, second) = (sign_in("127003001"), sign_in("127003002"));
    assert_eq!(first.student_id(), second.student_id());

    let card = StudentFile::IdCard.path(&first).unwrap();
    std::fs::create_dir_all(card.parent().unwrap()).unwrap();
    std::fs::write(&card, "first's card").unwrap();
    assert_eq!(id_card::saved(&first).map(|(p, _)| p), Some(card));
    assert_eq!(id_card::saved(&second), None);

    student_files::forget("127003001");
    assert_eq!(id_card::saved(&first), None);
}
