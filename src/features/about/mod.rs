//! About opennet: what the app is for, what it promises, what is coming next,
//! a word of advice and why it exists, plus a link to the official website.
//! Static copy only; edit the constants below to change the text.

use dioxus::prelude::*;

use crate::ui::layout::{Screen, TopBar};
use crate::ui::theme::Space;
use crate::ui::{Button, ButtonVariant, Card, Icon, IconName, Section, Stack, Text, TextVariant};

/// The official website, opened by the button at the bottom.
pub const WEBSITE_URL: &str = "https://opennet.punith.tech";

/// Source code and releases.
pub const SOURCE_URL: &str = "https://github.com/Opennet-sastra/opennet";

const TAGLINE: &str = "An open-source student app for SASTRA, built by students.";

const FOCUS: &[&str] = &[
    "Everything you check on the student portal, in one fast app: attendance, internal marks, grades and CGPA, exam schedule, fees and hostel.",
    "Daily campus life: your timetable, the mess menu, the academic calendar, syllabus, updates and the faculty directory.",
    "Planning ahead: the bunk planner, the CGPA target planner and your friends' free hours.",
];

const PROMISES: &[&str] = &[
    "Your password only ever goes to SASTRA's own portal. Never to us, never anywhere else.",
    "Your data stays on your phone. No ads, no tracking, no selling anything.",
    "Free, and open source: anyone can read the code and check these promises.",
    "Your location never leaves the phone as coordinates, only as a campus zone, and only if you turn sharing on.",
];

const FUTURE: &[&str] = &[
    "Friends on the campus map, with privacy controls (ghost mode, hide from someone).",
    "Reminders before classes and exams, and alerts when marks or attendance change.",
    "More of campus life: OD tracking, attendance streaks and a fuller hostel log.",
    "A final name for the app.",
];

const ADVICE: &[&str] = &[
    "Use the app to plan, not to cut it fine. Keep a margin above the attendance limit.",
    "Always double-check important dates and marks on the official portal; this app reads from it but can lag behind.",
    "Never share your portal password or OTP with anyone, including apps that ask for it on their own servers.",
    "Found a bug or have an idea? Tell us. That is how the app gets better.",
];

const WHY: &str = "The official portal works, but checking one thing takes too many taps, it is slow on a phone and forgets you every time. We wanted an app that opens instantly, works offline and respects your privacy. So we built it in the open, for every SASTRA student, and anyone can help make it better.";

/// About route body.
#[component]
pub fn AboutScreen() -> Element {
    let version = env!("CARGO_PKG_VERSION");
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "About opennet", back: true } },
            Stack { gap: Space::Lg,
                Card {
                    Stack { gap: Space::Sm,
                        Text { variant: TextVariant::Title, "opennet" }
                        Text { variant: TextVariant::Body, "{TAGLINE}" }
                        Text { variant: TextVariant::Caption, muted: true, "Version {version}" }
                    }
                }
                Points { title: "What this app focuses on", icon: IconName::Grid, points: FOCUS }
                Points { title: "Our promises", icon: IconName::Check, points: PROMISES }
                Points { title: "Future plans", icon: IconName::Compass, points: FUTURE }
                Points { title: "Advice", icon: IconName::Info, points: ADVICE }
                Section { title: "Why all this",
                    Card {
                        Text { variant: TextVariant::Body, "{WHY}" }
                    }
                }
                Button {
                    label: "Visit the official website",
                    icon: IconName::Compass,
                    variant: ButtonVariant::Primary,
                    full_width: true,
                    onclick: move |_| {
                        if let Err(e) = webbrowser::open(WEBSITE_URL) {
                            log::warn!("about: cannot open the website: {e}");
                        }
                    },
                }
                Text { variant: TextVariant::Caption, muted: true, "{WEBSITE_URL}" }
                Button {
                    label: "Share opennet with friends",
                    icon: IconName::Users,
                    variant: ButtonVariant::Secondary,
                    full_width: true,
                    onclick: move |_| { navigator().push(crate::ui::layout::Route::Share {}); },
                }
                Button {
                    label: "Source code on GitHub",
                    icon: IconName::Book,
                    variant: ButtonVariant::Ghost,
                    full_width: true,
                    onclick: move |_| {
                        if let Err(e) = webbrowser::open(SOURCE_URL) {
                            log::warn!("about: cannot open the source page: {e}");
                        }
                    },
                }
            }
        }
    }
}

/// A titled card with one row per point, each led by the section's icon.
#[component]
fn Points(title: String, icon: IconName, points: &'static [&'static str]) -> Element {
    rsx! {
        Section { title,
            Card {
                Stack { gap: Space::Md,
                    for (i, point) in points.iter().enumerate() {
                        div {
                            key: "{i}",
                            style: "display:flex;gap:12px;align-items:flex-start",
                            span { style: "flex:none;color:var(--c-primary);margin-top:2px",
                                Icon { name: icon, size: 18 }
                            }
                            Text { variant: TextVariant::Body, "{point}" }
                        }
                    }
                }
            }
        }
    }
}
