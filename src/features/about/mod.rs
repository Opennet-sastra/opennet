//! About opennet: what the app is for, what it promises, what is coming next,
//! how to build with us and why it exists, plus a link to the official website.
//! Static copy only; edit the constants below to change the text.

use dioxus::prelude::*;

use crate::ui::layout::{Screen, TopBar};
use crate::ui::theme::Space;
use crate::ui::{Button, ButtonVariant, Card, Icon, IconName, Section, Stack, Text, TextVariant};

/// The official website, opened by the button at the bottom.
pub const WEBSITE_URL: &str = "https://opennet.punith.tech";

/// Source code and releases.
pub const SOURCE_URL: &str = "https://github.com/Opennet-sastra/opennet";

const TAGLINE: &str = "Built by the Opennet-sastra community, for SASTRA students.";

const FOCUS: &[&str] = &[
    "Your portal in one fast app: attendance, internal marks, grades and CGPA, exam schedule, fees and hostel.",
    "Daily campus life: timetable, mess menu, academic calendar, updates and the faculty directory.",
    "Built for students, not for anyone else's sake. It is a project we do for ourselves and for you.",
];

const PROMISES: &[&str] = &[
    "Stable versions only. No constant updates, no half-finished features pushed to you.",
    "No constant push notifications. The app speaks when you open it.",
    "Calendar and attendance come first: if something there is wrong, we fix it before building anything new.",
    "Your portal data (attendance, marks, grades, timetable) stays on your phone. We have no server that receives it and no database that stores it; everything runs on your mobile.",
    "Your password only ever goes to SASTRA's own portal.",
    "We don't track or spy on your location. When you share with friends, only a campus zone id (like \"library\") is sent, never GPS coordinates. Only friends you accept can see it, and they stop seeing it after 30 minutes without an update.",
];

const FUTURE: &[&str] = &[
    "Friends on the campus map, with privacy controls.",
    "Syllabus for every course, offline.",
    "More of campus life, added only when it is stable.",
];

const BUILD_WITH_US: &[&str] = &[
    "We are not a competition. The code is open so everyone can use it, learn from it and build on it.",
    "Interested students can fork our GitHub repository, add new features and ship their own app.",
    "Or build with us: join the Opennet-sastra community and open a pull request. We'll ship your work in the public app and you get to showcase your talent.",
];

const WHY: &str = "Other apps store your data on their servers. We don't. We want to be the reliable option: software that just works and keeps your data with you. We don't push anyone to use our app; we simply offer it, and whoever wants to use it can.";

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
                Points { title: "What this app is", icon: IconName::Grid, points: FOCUS }
                Points { title: "Our promises", icon: IconName::Check, points: PROMISES }
                Points { title: "Future plans", icon: IconName::Compass, points: FUTURE }
                Points { title: "Build with us", icon: IconName::Users, points: BUILD_WITH_US }
                Section { title: "Why we built it",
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
