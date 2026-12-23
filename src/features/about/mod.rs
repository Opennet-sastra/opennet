//! About opennet, written to be skimmed: a one-line pitch, five promises
//! (headline + one line each), what is inside, what is next, and links.
//! Static copy only; edit the constants below to change the text. Tapping the
//! version twice shows how many students have signed in so far (Supabase
//! `user_count`, a count of profiles; nothing else leaves the server).

use dioxus::prelude::*;

use crate::core::supabase::{http, SupabaseConfig};
use crate::features::app_update::RELEASE_MONTHS;
use crate::ui::layout::{Screen, TopBar};
use crate::ui::theme::Space;
use crate::ui::{Button, ButtonVariant, Card, Icon, IconName, Section, Stack, Text, TextVariant};

/// The official website, opened by the button at the bottom.
pub const WEBSITE_URL: &str = "https://opennet.punith.tech";

/// Source code and releases.
pub const SOURCE_URL: &str = "https://github.com/Opennet-sastra/opennet";

const TAGLINE: &str = "Your SASTRA portal in one fast app. Free, open source, made by students.";

/// One promise: a short headline and one line under it. Kept short on
/// purpose: students skim, so each point must read in a glance.
#[derive(PartialEq)]
struct Fact {
    icon: IconName,
    title: &'static str,
    line: &'static str,
}

const PROMISES: &[Fact] = &[
    Fact {
        icon: IconName::Check,
        title: "Your marks stay on your phone",
        line: "Attendance, marks, grades and timetable are never sent to us.",
    },
    Fact {
        icon: IconName::User,
        title: "Your password goes only to SASTRA",
        line: "You log in to the real portal. We never see it.",
    },
    Fact {
        icon: IconName::Map,
        title: "Only friends you add see you on the map",
        line: "They see the 30 m square you are in, never your exact spot. Turn on ghost mode to hide.",
    },
    Fact {
        icon: IconName::Bell,
        title: "No spam",
        line: "You only get the reminders you turn on.",
    },
    Fact {
        icon: IconName::Calendar,
        title: "Fixes first",
        line: "If attendance or the calendar is wrong, we fix that before building anything new.",
    },
];

const WHATS_IN: &[Fact] = &[
    Fact {
        icon: IconName::Chart,
        title: "Portal",
        line: "Attendance, marks, CGPA, exams, fees, hostel.",
    },
    Fact {
        icon: IconName::Clock,
        title: "Daily",
        line: "Timetable, mess menu, calendar, updates, faculty.",
    },
    Fact {
        icon: IconName::Users,
        title: "Friends",
        line: "Scan each other's QR once: see them on the map and when you are both free.",
    },
];

/// What comes next: the release rhythm, and that reports shape it.
const NEXT: &str = "Each new version brings the fixes and ideas students report.";

/// Credits for the campus map's data (its licences ask for them; the map
/// itself shows no credit button).
const MAP_CREDITS: &str = "Map data © OpenStreetMap contributors (ODbL). Buildings: Overture Maps Foundation (ODbL), incl. Google Open Buildings and Microsoft Building Footprints. Trees: contains modified Copernicus Sentinel data.";

const HELP: &str = "Found a bug or have an idea? More → Report a problem. The code is open too: build it yourself and send a pull request on GitHub.";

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
            Stack { gap: Space::Md,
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
                Facts { title: "Our promises", facts: PROMISES }
                Facts { title: "What's inside", facts: WHATS_IN }
                Card {
                    Stack { gap: Space::Sm,
                        Text { variant: TextVariant::Body, "{RELEASE_MONTHS}" }
                        Text { variant: TextVariant::Body, "{NEXT}" }
                        Text { variant: TextVariant::Caption, muted: true, "{HELP}" }
                    }
                }
                Stack { gap: Space::Sm,
                    Button {
                        label: "Visit the website",
                        icon: IconName::Compass,
                        variant: ButtonVariant::Primary,
                        full_width: true,
                        onclick: move |_| {
                            if let Err(e) = webbrowser::open(WEBSITE_URL) {
                                log::warn!("about: cannot open the website: {e}");
                            }
                        },
                    }
                    Button {
                        label: "Code on GitHub",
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
                Text { variant: TextVariant::Caption, muted: true, "{MAP_CREDITS}" }
            }
        }
    }
}

/// A titled card of facts: icon, bold headline, one muted line.
#[component]
fn Facts(title: String, facts: &'static [Fact]) -> Element {
    rsx! {
        Section { title,
            Card {
                Stack { gap: Space::Md,
                    for fact in facts.iter() {
                        div {
                            key: "{fact.title}",
                            style: "display:flex;gap:12px;align-items:flex-start",
                            span { style: "flex:none;color:var(--c-primary);margin-top:2px",
                                Icon { name: fact.icon, size: 20 }
                            }
                            div { style: "display:flex;flex-direction:column;gap:2px;min-width:0",
                                span { style: "font-weight:600",
                                    Text { variant: TextVariant::Body, "{fact.title}" }
                                }
                                Text { variant: TextVariant::Caption, muted: true, "{fact.line}" }
                            }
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
