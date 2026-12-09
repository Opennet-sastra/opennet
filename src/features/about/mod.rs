//! About opennet: what the app is for, what it promises, what is coming next,
//! how to build with us and why it exists, plus a link to the official website.
//! Static copy only; edit the constants below to change the text. Tapping the
//! version twice shows how many students have signed in so far (Supabase
//! `user_count`, a count of profiles; nothing else leaves the server).

use dioxus::prelude::*;

use crate::core::supabase::{http, SupabaseConfig};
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

/// Two taps on the version this close together (ms) count as a double tap.
const DOUBLE_TAP_MS: i64 = 600;

/// Signed-in user count, shown under the version after a double tap.
#[derive(Clone, Debug, PartialEq)]
enum UserCount {
    Loading,
    Ready(u64),
    Failed,
}

/// `POST /rest/v1/rpc/user_count` with the anon key; the body is a bare number.
async fn fetch_user_count() -> Result<u64, String> {
    let cfg = SupabaseConfig::from_build_env().ok_or("not configured")?;
    let response = http()
        .post(format!("{}/rest/v1/rpc/user_count", cfg.url))
        .header("apikey", &cfg.anon_key)
        .bearer_auth(&cfg.anon_key)
        .json(&serde_json::json!({}))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = response.status();
    let body = response.text().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(format!("status {status}: {body}"));
    }
    parse_count(&body).ok_or_else(|| format!("unexpected answer: {body}"))
}

/// `PostgREST` returns a scalar as `42` (bigint may also come as `"42"`).
fn parse_count(body: &str) -> Option<u64> {
    body.trim().trim_matches('"').parse().ok()
}

/// "1,234".
fn group_thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Words under the version.
fn count_line(count: &UserCount) -> String {
    match count {
        UserCount::Loading => "Counting students…".to_string(),
        UserCount::Ready(1) => "1 student has signed in so far".to_string(),
        UserCount::Ready(n) => format!("{} students have signed in so far", group_thousands(*n)),
        UserCount::Failed => "Couldn't get the count. Check your connection.".to_string(),
    }
}

/// About route body.
#[component]
pub fn AboutScreen() -> Element {
    let version = env!("CARGO_PKG_VERSION");
    let mut last_tap = use_signal(|| None::<i64>);
    let mut count = use_signal(|| None::<UserCount>);
    let on_version_tap = move |_| {
        let now = chrono::Utc::now().timestamp_millis();
        let double = last_tap().is_some_and(|t| now - t <= DOUBLE_TAP_MS);
        if !double {
            last_tap.set(Some(now));
            return;
        }
        last_tap.set(None);
        if count() == Some(UserCount::Loading) {
            return;
        }
        count.set(Some(UserCount::Loading));
        spawn(async move {
            count.set(Some(match fetch_user_count().await {
                Ok(n) => UserCount::Ready(n),
                Err(e) => {
                    log::warn!("about: user count failed: {e}");
                    UserCount::Failed
                }
            }));
        });
    };
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "About opennet", back: true } },
            Stack { gap: Space::Lg,
                Card {
                    Stack { gap: Space::Sm,
                        Text { variant: TextVariant::Title, "opennet" }
                        Text { variant: TextVariant::Body, "{TAGLINE}" }
                        span { onclick: on_version_tap, style: "cursor:default;user-select:none",
                            Text { variant: TextVariant::Caption, muted: true, "Version {version}" }
                        }
                        if let Some(c) = count() {
                            Text { variant: TextVariant::Caption, "{count_line(&c)}" }
                        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_parses_number_or_quoted_number() {
        assert_eq!(parse_count("42"), Some(42));
        assert_eq!(parse_count("\"1234\"\n"), Some(1234));
        assert_eq!(parse_count("null"), None);
    }

    #[test]
    fn count_reads_naturally() {
        assert_eq!(group_thousands(7), "7");
        assert_eq!(group_thousands(1234), "1,234");
        assert_eq!(group_thousands(1_234_567), "1,234,567");
        assert_eq!(
            count_line(&UserCount::Ready(1)),
            "1 student has signed in so far"
        );
        assert_eq!(
            count_line(&UserCount::Ready(1500)),
            "1,500 students have signed in so far"
        );
    }
}
