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
use crate::ui::{
    Button, ButtonVariant, Card, CardVariant, IconName, ListRow, Section, Stack, Text, TextVariant,
};

/// The official website, opened by the button at the bottom.
pub const WEBSITE_URL: &str = "https://opennet.punith.tech";

/// Source code and releases.
pub const SOURCE_URL: &str = "https://github.com/Opennet-sastra/opennet";

const TAGLINE: &str = "Your SASTRA portal in one fast app. Free, open source, made by students.";

/// One promise: a short headline and one line under it. Kept short on
/// purpose: students skim, so each point must read in a glance.
#[derive(PartialEq)]
pub(crate) struct Fact {
    icon: IconName,
    title: &'static str,
    line: &'static str,
}

pub(crate) const PROMISES: &[Fact] = &[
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

/// Credit for the pictures in `assets/effects` (CC BY asks for the author, the
/// source, the licence and that the work was changed).
const ART_CREDITS: &str = "Theme props are pictures rendered from 3D models, some recoloured, under CC BY 4.0 (creativecommons.org/licenses/by/4.0). Vanguard shield by air3ddd (sketchfab.com/models/738ca5b66f4c4583b10a4fc6340a6bbc); Stormforge hammer by Boooooop (sketchfab.com/models/847befafabc04998a93e4326c2eb5d94); Stormforge axe by Fred Drabble (sketchfab.com/models/fc7044fece3e4cfdbf31994faebc58e0); Night Claw helmet by atomicwest (sketchfab.com/models/cdee4107d59542268641b2949efc5dc3); Night Claw necklace by vmrebenok (sketchfab.com/models/431f2aecb1eb4e62a338e54d04e2bca8); Trickster horned helmet by Edgar Vázquez (sketchfab.com/models/bb6315c3500d4ffc84b68151b015621e); Trickster scepter by hugocantito (sketchfab.com/models/cd1e287240584e15a421a2d6430d1770); Trickster dagger by thanhtu03 (sketchfab.com/models/16b04d5e5d994cdb985c4188cc1e09dc); Trickster cube by Akshat (sketchfab.com/models/43c205c3ea964d96b0e40319c2db5a14); Feral cowl by MrReMi (sketchfab.com/models/83673dbadf94446484d34b41164c1256); Red Vault vault door by tasha.kosaykina (sketchfab.com/models/627c684249a848f99f84b6941caddc49); Red Vault gold bars by Atilla Kutluay Erdoğay (sketchfab.com/models/69094ae510f94c8d8eff104738c43e5c); Merc katana by Anthony Yanez (sketchfab.com/models/264b8f0ec0104bf3aae6c7a624280f40); Chaos spell book by Sirolalo (sketchfab.com/models/bbdf413cfc144fc79f1ea868166404ab).";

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
                Card { variant: CardVariant::Main,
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
                Section { title: "What's next",
                    Card {
                        Stack { gap: Space::Sm,
                            Text { variant: TextVariant::Body, "{RELEASE_MONTHS}" }
                            Text { variant: TextVariant::Body, "{NEXT}" }
                            Text { variant: TextVariant::Caption, muted: true, "{HELP}" }
                        }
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
                Text { variant: TextVariant::Caption, muted: true, "{ART_CREDITS}" }
            }
        }
    }
}

/// A titled card of facts: icon, headline, one line under it.
#[component]
pub(crate) fn Facts(title: String, facts: &'static [Fact]) -> Element {
    rsx! {
        Section { title,
            Card { padded: false,
                for fact in facts.iter() {
                    ListRow {
                        key: "{fact.title}",
                        title: fact.title,
                        subtitle: fact.line,
                        leading: fact.icon,
                        plain: true,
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
