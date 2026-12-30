//! Home screen: greeting, the class now or next, attendance, mess, CGPA and
//! fee-due tiles and quick links. Cache-first: everything is read synchronously from
//! sastrakit's local store; nothing here waits on the network.

use dioxus::prelude::*;
use sastrakit::Sastrakit;

use crate::features::attendance::logic as att_logic;
use crate::features::attendance::model::{Standing, Target};
use crate::features::attendance::service as att_service;
use crate::features::auth::use_auth;
use crate::features::home::logic;
use crate::features::mess::service::MessService;
use crate::features::mess::use_mess_provider;
use crate::features::timetable::logic::{
    build_week, day_order_for, next_class, now_status, today_schedule, weekday_of,
};
use crate::features::timetable::model::{BellSchedule, SlotKind};
use crate::features::timetable::service::{local_now, TimetableService};
use crate::features::timetable::state::use_now_ticker;
use crate::features::timetable::ui::now_banner::NowCard;
use crate::ui::layout::{Route, Screen, TopBar};
use crate::ui::primitives::{
    Align, Axis, Button, ButtonVariant, Card, CardVariant, CountBadge, Grid, IconName, ProgressBar,
    Section, Stack, StatTile, Text, TextVariant,
};
use crate::ui::theme::Space;
use crate::ui::{Banner, LinkGrid, LinkTile, Tone};

/// Home tab root. Pull-to-refresh force-syncs every sastrakit resource, then
/// remounts the content so the cache-first reads re-run.
#[component]
pub fn HomeScreen() -> Element {
    let auth = use_auth();
    let mut refreshing = use_signal(|| false);
    let mut revision = use_signal(|| 0_u32);
    let on_refresh = move |()| {
        if *refreshing.peek() {
            return;
        }
        let Some(kit) = auth.kit() else { return };
        refreshing.set(true);
        spawn(async move {
            let options = crate::features::auth::service::general_sync(&kit, true);
            if let Err(e) = crate::core::sync_worker::sync(&kit, options).await {
                log::warn!("home: pull-to-refresh sync failed: {e}");
            }
            refreshing.set(false);
            revision += 1;
        });
    };
    rsx! {
        for rev in [revision()] {
            HomeContent { key: "{rev}", refreshing: refreshing(), on_refresh }
        }
    }
}

#[component]
fn HomeContent(refreshing: bool, on_refresh: EventHandler<()>) -> Element {
    let auth = use_auth();
    let mut accounts_open = use_signal(|| false);
    let kit = auth.kit();
    // Day scholars have no hostel or mess: those are hidden for them.
    let day_scholar = crate::features::student_details::use_details().is_day_scholar();

    let student = kit.as_ref().and_then(|k| k.profile().ok().flatten());
    let name = student
        .as_ref()
        .and_then(|s| s.name.as_deref())
        .and_then(logic::first_name);
    let reg = student.as_ref().map(|s| s.reg_number.clone());
    // Once per visit (Home remounts on return), so it clears after Updates.
    let unread = use_hook({
        let kit = kit.clone();
        move || {
            kit.as_ref()
                .map_or(0, crate::features::updates::service::unread_count)
        }
    });

    let header = rsx! {
        TopBar {
            title: name.map_or_else(|| "Hello".to_owned(), |n| format!("Hello, {n}")),
            subtitle: reg,
            actions: rsx! {
                CountBadge { count: unread,
                    Button {
                        icon: IconName::Bell,
                        aria_label: if unread > 0 { format!("Updates, {unread} new") } else { "Updates".to_string() },
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| { navigator().push(Route::Updates {}); },
                    }
                }
                crate::features::auth::ui::ProfileButton { on_open: move |()| accounts_open.set(true) }
            },
        }
    };

    let tiles = vec![
        link("calendar", "Academic calendar", IconName::Calendar),
        if day_scholar {
            link("exams", "Exam schedule", IconName::Clipboard)
        } else {
            link("hostel", "Hostel", IconName::Building)
        },
        link("courses", "Courses", IconName::Book),
        link("marks", "Internal marks", IconName::FileText),
    ];

    rsx! {
        Screen { header, refreshing, on_refresh,
            crate::features::auth::ui::AccountSheet {
                open: accounts_open(),
                on_close: move |()| accounts_open.set(false),
            }
            crate::features::app_update::UpdateBanner {}
            crate::features::fees::ui::banners::FeeReminderBanner { link: true }
            if kit.is_none() {
                Banner {
                    tone: Tone::Warning,
                    message: "Your data isn't available yet. Sign in to see your dashboard.",
                }
            }
            TodayCard {}
            AttendanceCard {}
            if !day_scholar {
                MessCard {}
            }
            StatRow {}
            Section { title: "Quick links",
                LinkGrid {
                    tiles,
                    onselect: move |key: &'static str| {
                        let route = match key {
                            "calendar" => Route::Calendar {},
                            "hostel" => Route::Hostel {},
                            "exams" => Route::Exams {},
                            "courses" => Route::Courses {},
                            _ => Route::Marks {},
                        };
                        navigator().push(route);
                    },
                }
            }
        }
    }
}

fn link(key: &'static str, label: &str, icon: IconName) -> LinkTile {
    LinkTile {
        key,
        label: label.to_string(),
        icon,
        count: None,
    }
}

/// Props wrapper: the kit handle doesn't change while home is mounted.
#[derive(Clone)]
struct KitProp(Sastrakit);

impl PartialEq for KitProp {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// Mess card: current / next meal from the Supabase
/// menu, tap for the week sheet. Needs a session and the menu server config.
#[component]
fn MessCard() -> Element {
    let kit = use_auth().kit();
    match (kit, MessService::new()) {
        (Some(kit), Ok(service)) => {
            rsx! { MessRoot { kit: KitProp(kit), service: ServiceProp(service) } }
        }
        _ => rsx! {
            Card { variant: CardVariant::Tinted,
                Stack { gap: Space::Sm,
                    Text { variant: TextVariant::Heading, "Mess menu" }
                    Text { variant: TextVariant::Caption, "Sign in to see today's menu here." }
                }
            }
        },
    }
}

#[derive(Clone)]
struct ServiceProp(MessService);

impl PartialEq for ServiceProp {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

#[component]
fn MessRoot(kit: KitProp, service: ServiceProp) -> Element {
    let state = use_mess_provider(service.0.clone(), kit.0.clone());
    // A tap on the mess widget asks this card to open the week sheet or the
    // picker, whether the app was already on Home or just started.
    use_future(move || async move {
        use crate::features::mess::widget::{take, wait, Request};
        loop {
            match take() {
                Some(Request::Sheet(date)) => state.open_sheet(date),
                Some(Request::Picker) => {
                    let mut picker = state.picker;
                    picker.set(true);
                }
                None => {}
            }
            wait().await;
        }
    });
    rsx! {
        crate::features::mess::MessCard {}
        crate::features::mess::MessWeekSheet {}
    }
}

fn standing_tone(s: Standing) -> Tone {
    match s {
        Standing::Safe => Tone::Success,
        Standing::Caution => Tone::Warning,
        Standing::Below => Tone::Danger,
    }
}

#[component]
fn AttendanceCard() -> Element {
    let kit = use_auth().kit();
    let rows = kit
        .as_ref()
        .and_then(|k| Some(att_service::current(k, att_service::read_courses(k).ok()?).rows))
        .unwrap_or_default();
    let status = kit
        .as_ref()
        .map(att_service::portal_status)
        .unwrap_or_default();
    let synced = logic::synced_line(status.last_success_at, chrono::Utc::now().timestamp());
    let summary = att_logic::summarize_courses(&att_logic::unadjusted_courses(&rows));
    let open = move |_| {
        navigator().push(Route::Attendance {});
    };
    let banner = status.failed.then(|| {
        rsx! {
            Banner {
                tone: Tone::Warning,
                message: "Attendance couldn't refresh. Showing your last saved data.",
            }
        }
    });
    let Some(pct) = summary.percent else {
        // Courses without hours: the first weeks, before the portal has any.
        let line = match rows.len() {
            0 => "No attendance recorded yet. Pull down to refresh.".to_owned(),
            1 => "No classes marked yet for your course.".to_owned(),
            n => format!("No classes marked yet for your {n} courses."),
        };
        return rsx! {
            {banner}
            Card { onclick: open,
                Stack { gap: Space::Sm,
                    Text { variant: TextVariant::Heading, "Attendance" }
                    Text { variant: TextVariant::Caption, "{line}" }
                }
            }
        };
    };
    let target = att_service::load_target();
    let tone = standing_tone(att_logic::standing(summary.present, summary.total, target));
    // Worked out as on the Attendance tab, so the two never disagree.
    let advice = crate::features::attendance::ui::summary_card::advice(
        summary.present,
        summary.total,
        target,
    );
    rsx! {
        {banner}
        Card { onclick: open,
            Stack { gap: Space::Sm,
                Stack { axis: Axis::Horizontal, align: Align::Between,
                    Text { variant: TextVariant::Heading, "Attendance" }
                    Text { variant: TextVariant::Heading, tone, "{att_logic::percent_text(summary.percent)}" }
                }
                ProgressBar { value: pct, tone, label: "Overall attendance" }
                Text { variant: TextVariant::Body, "{advice}" }
                Text { variant: TextVariant::Caption,
                    "{summary.present} present · {summary.absent} absent · {summary.total} total"
                }
                if let Some(line) = synced {
                    Text { variant: TextVariant::Caption, muted: true, "{line}" }
                }
            }
        }
    }
}

/// The first card: the class now or next, "Done for today", a holiday, …
/// The saved timetable and calendar are read once per visit; the clock moves
/// on every minute. Tap opens the Timetable.
#[component]
fn TodayCard() -> Element {
    let kit = use_auth().kit();
    let saved = use_hook(move || {
        let service = TimetableService::new(kit?);
        Some((
            service.cached(),
            service.load_edits(),
            service.calendar_days(),
        ))
    });
    let bell_kit = use_auth().kit();
    let bell = use_signal(move || {
        bell_kit.map_or_else(BellSchedule::standard, |k| TimetableService::new(k).bell())
    });
    let now = use_signal(local_now);
    use_now_ticker(now, bell);
    let Some((timetable, edits, calendar)) = saved else {
        return rsx! {};
    };
    let now = now();
    let order = day_order_for(now.date, &edits.day_orders, &calendar);
    let day = timetable
        .as_ref()
        .map(|tt| today_schedule(&bell.read(), tt, &edits, &calendar, now.date));
    let status = day.as_ref().map(|d| now_status(d, now));
    let classes = day.as_ref().map(|d| {
        d.slots
            .iter()
            .filter(|s| matches!(s.kind, SlotKind::Class(_)))
            .count()
    });
    // Only for days the academic calendar covers: past its end every weekday
    // would look like a class day.
    let upcoming = timetable
        .as_ref()
        .and_then(|tt| {
            next_class(now, 14, &|start| {
                build_week(&bell.read(), tt, &edits, &calendar, start)
            })
        })
        .filter(|next| calendar.iter().any(|d| d.date == next.date))
        .and_then(|next| logic::upcoming_line(&next, now.date));
    let text = logic::now_card(
        status.as_ref(),
        &order,
        weekday_of(now.date),
        classes,
        upcoming,
    );
    rsx! {
        NowCard { text, onclick: move |_| { navigator().push(Route::Timetable {}); } }
    }
}

#[component]
fn StatRow() -> Element {
    let kit = use_auth().kit();
    let dash = || "—".to_string();
    // Read on every render: picks up toggles made on the Grades screen.
    let cgpa = crate::features::cgpa::service::mask_if_hidden(
        kit.as_ref()
            .and_then(|k| k.semester_results().ok())
            .and_then(|r| logic::latest_cgpa(&r))
            .unwrap_or_else(dash),
        crate::features::cgpa::service::load_hidden(),
    );
    let fee = kit
        .as_ref()
        .and_then(|k| k.fees().ok())
        .and_then(|f| logic::fee_due_inr(&f))
        .map_or_else(dash, logic::compact_inr);
    rsx! {
        Grid { columns: 2, min_col_em: 8.0,
            StatTile {
                value: cgpa,
                label: "CGPA",
                onclick: move |_| { navigator().push(Route::Grades {}); },
            }
            StatTile {
                value: fee,
                label: "Fee due",
                onclick: move |_| { navigator().push(Route::Fees {}); },
            }
        }
    }
}
