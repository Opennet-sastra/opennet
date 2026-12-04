//! Home screen: greeting, today's classes, mess, attendance, stat tiles and
//! quick links. Cache-first: everything is read synchronously from
//! sastrakit's local store; nothing here waits on the network.

use dioxus::prelude::*;
use sastrakit::{Residence, Sastrakit};

use crate::features::attendance::logic as att_logic;
use crate::features::attendance::model::{Standing, Target};
use crate::features::attendance::service as att_service;
use crate::features::auth::use_auth;
use crate::features::home::logic;
use crate::features::mess::service::MessService;
use crate::features::mess::use_mess_provider;
use crate::features::student_details::use_details;
use crate::features::timetable::logic::today_schedule;
use crate::features::timetable::service::{local_now, TimetableService};
use crate::features::timetable::TodayCard;
use crate::ui::layout::{Route, Screen, TopBar};
use crate::ui::primitives::{
    Align, Axis, Button, ButtonVariant, Card, CardVariant, EmptyState, Grid, IconName, ProgressBar,
    SectionHeader, Stack, StatTile, Text, TextVariant,
};
use crate::ui::theme::Space;
use crate::ui::{Banner, LinkGrid, LinkTile, Tone};

/// Default attendance target (the saved-target loader is not implemented yet).
const TARGET: Target = Target(75);

/// Home tab root. Pull-to-refresh force-syncs every sastrakit resource, then
/// remounts the content so the cache-first reads (and `TodayCard`) re-run.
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
            if let Err(e) = kit.sync(options).await {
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
    let details = use_details();
    let kit = auth.kit();

    let student = kit.as_ref().and_then(|k| k.profile().ok().flatten());
    let name = student
        .as_ref()
        .and_then(|s| s.name.as_deref())
        .and_then(logic::first_name)
        .unwrap_or_else(|| "Student".to_string());
    let reg = student.as_ref().map(|s| s.reg_number.clone());
    let residence = details
        .get()
        .and_then(|d| d.residence)
        .or_else(|| student.as_ref().and_then(|s| s.residence));
    let hosteller = residence == Some(Residence::Hosteler);

    let header = rsx! {
        TopBar {
            title: "Hello, {name}",
            subtitle: reg,
            actions: rsx! {
                Button {
                    icon: IconName::Bell,
                    aria_label: "Updates",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| { navigator().push(Route::Updates {}); },
                }
                crate::features::auth::ui::ProfileButton { on_open: move |()| accounts_open.set(true) }
            },
        }
    };

    let mut tiles = vec![
        link("marks", "Internal marks", IconName::FileText),
        link("exams", "Exam schedule", IconName::Clipboard),
        link("syllabus", "Syllabus", IconName::Book),
    ];
    if hosteller {
        tiles.push(link("hostel", "Hostel", IconName::Building));
    }

    rsx! {
        Screen { header, refreshing, on_refresh,
            crate::features::auth::ui::AccountSheet {
                open: accounts_open(),
                on_close: move |()| accounts_open.set(false),
            }
            if kit.is_none() {
                Banner {
                    tone: Tone::Warning,
                    message: "Your data isn't available yet. Sign in to see your dashboard.",
                }
            }
            SectionHeader { title: "Today's classes", large: true }
            ClassesSection {}
            MessCard {}
            AttendanceCard {}
            StatRow {}
            SectionHeader { title: "Quick links", large: true }
            LinkGrid {
                tiles,
                onselect: move |key: &'static str| {
                    let route = match key {
                        "marks" => Route::Marks {},
                        "exams" => Route::Exams {},
                        "syllabus" => Route::Curriculum {},
                        _ => Route::Hostel {},
                    };
                    navigator().push(route);
                },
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

/// Resolved today schedule from the cached timetable; `None` until one exists.
fn todays(kit: &Sastrakit) -> Option<crate::features::timetable::model::DaySchedule> {
    let service = TimetableService::new(kit.clone());
    let data = service.cached()?;
    Some(today_schedule(
        &service.bell(),
        &data,
        &service.load_edits(),
        &service.calendar_days(),
        local_now().date,
    ))
}

#[component]
fn ClassesSection() -> Element {
    let kit = use_auth().kit();
    let schedule = kit.as_ref().and_then(todays);
    match schedule {
        None => rsx! {
            Card {
                Text { variant: TextVariant::Caption, "Timetable not loaded yet." }
            }
        },
        Some(day) if day.slots.is_empty() => rsx! {
            Card {
                EmptyState {
                    icon: IconName::Calendar,
                    title: "No classes today",
                    message: logic::no_class_message(&day.order),
                }
            }
        },
        Some(_) => rsx! {
            TodayCard { on_open: move |()| { navigator().push(Route::Timetable {}); } }
        },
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

/// Mess card (docs/features/mess.md): current / next meal from the Supabase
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
    use_mess_provider(service.0.clone(), kit.0.clone());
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
        .and_then(|k| att_service::read_courses(k).ok())
        .unwrap_or_default();
    let stale = kit
        .as_ref()
        .is_some_and(|k| att_service::portal_status(k).failed);
    let summary = att_logic::summarize_courses(&att_logic::unadjusted_courses(&rows));
    let open = move |_| {
        navigator().push(Route::Attendance {});
    };
    let banner = stale.then(|| {
        rsx! {
            Banner {
                tone: Tone::Warning,
                message: "Attendance couldn't refresh. Showing your last saved data.",
            }
        }
    });
    let Some(pct) = summary.percent else {
        return rsx! {
            {banner}
            Card { onclick: open,
                Stack { gap: Space::Sm,
                    Text { variant: TextVariant::Heading, "Attendance" }
                    Text { variant: TextVariant::Caption, "No attendance recorded yet." }
                }
            }
        };
    };
    let tone = standing_tone(att_logic::standing(summary.present, summary.total, TARGET));
    rsx! {
        {banner}
        Card { onclick: open,
            Stack { gap: Space::Sm,
                Stack { axis: Axis::Horizontal, align: Align::Between,
                    Text { variant: TextVariant::Heading, "Attendance" }
                    Text { variant: TextVariant::Heading, tone, "{pct:.0}%" }
                }
                ProgressBar { value: pct, tone, label: "Overall attendance" }
                Text { variant: TextVariant::Caption,
                    "{summary.present} present · {summary.absent} absent · {summary.total} total"
                }
            }
        }
    }
}

#[component]
fn StatRow() -> Element {
    let kit = use_auth().kit();
    let dash = || "—".to_string();
    let cgpa = kit
        .as_ref()
        .and_then(|k| k.semester_results().ok())
        .and_then(|r| logic::latest_cgpa(&r))
        .unwrap_or_else(dash);
    let fee = kit
        .as_ref()
        .and_then(|k| k.fees().ok())
        .and_then(|f| logic::fee_due_inr(&f))
        .map_or_else(dash, logic::format_inr);
    let day = kit.as_ref().and_then(todays).map_or_else(dash, |d| {
        logic::day_type(&d.order, !d.slots.is_empty()).to_string()
    });
    rsx! {
        Grid { columns: 3,
            StatTile {
                value: cgpa,
                label: "CGPA",
                onclick: move |_| { navigator().push(Route::Grades {}); },
            }
            StatTile {
                value: day,
                label: "Today",
                onclick: move |_| { navigator().push(Route::Timetable {}); },
            }
            StatTile {
                value: fee,
                label: "Fee due",
                onclick: move |_| { navigator().push(Route::Fees {}); },
            }
        }
    }
}
