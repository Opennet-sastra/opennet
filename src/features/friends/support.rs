//! What the friends service says about me as a supporter: my friend cap
//! (`limits.friends`) and, once the owner has marked a payment, the
//! `supporter` tier. Kept in `supporter.json` in the app data folder so the
//! cap is right before the first roster of a run arrives. Servers that don't
//! send these (older ones, and the Supabase path) mean: 5 friends, no tier.

use chrono::{DateTime, NaiveDate};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use super::limit::FREE_LIMIT;

const FILE: &str = "supporter.json";

/// How long support lasts, by what was paid in total.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    /// ₹10–99: until the end of the semester.
    Semester,
    /// ₹100–499: for good.
    Lifetime,
    /// ₹500 and more: for good, more perks later.
    Patron,
    /// A tier a newer server knows: treated as for good.
    #[serde(other)]
    Other,
}

/// A marked supporter.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Supporter {
    pub tier: Tier,
    /// ISO time the support ends; `None` = never.
    #[serde(default)]
    pub until: Option<String>,
}

/// The server's `limits` object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {
    pub friends: usize,
    #[serde(default)]
    pub daily: u32,
}

/// My cap and tier, as last told.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Support {
    pub friends: usize,
    pub supporter: Option<Supporter>,
}

impl Default for Support {
    fn default() -> Self {
        Self {
            friends: FREE_LIMIT,
            supporter: None,
        }
    }
}

impl Support {
    /// From a response's two optional fields; missing means the free plan.
    pub fn from_server(limits: Option<Limits>, supporter: Option<Supporter>) -> Self {
        Self {
            friends: limits.map_or(FREE_LIMIT, |l| l.friends.max(1)),
            supporter,
        }
    }

    /// A supporter with the usual 10 friends (gallery and tests).
    #[cfg(test)]
    pub fn supporting(tier: Tier, until: Option<&str>) -> Self {
        Self {
            friends: 10,
            supporter: Some(Supporter {
                tier,
                until: until.map(str::to_owned),
            }),
        }
    }
}

impl Supporter {
    /// "until 30 Jun 2027" for a semester, "for good" otherwise.
    pub fn duration(&self) -> String {
        match (self.tier, self.until.as_deref().and_then(date_label)) {
            (Tier::Semester, Some(d)) => format!("until {d}"),
            (Tier::Semester, None) => "this semester".to_owned(),
            _ => "for good".to_owned(),
        }
    }
}

/// "2027-06-30T00:00:00Z" -> "30 Jun 2027".
fn date_label(iso: &str) -> Option<String> {
    let date = DateTime::parse_from_rfc3339(iso)
        .map(|d| d.date_naive())
        .ok()
        .or_else(|| NaiveDate::parse_from_str(iso.get(..10)?, "%Y-%m-%d").ok())?;
    Some(date.format("%-d %b %Y").to_string())
}

fn path() -> Option<std::path::PathBuf> {
    crate::ui::theme::prefs::data_dir().map(|d| d.join(FILE))
}

fn load() -> Support {
    if !super::cloud::active() {
        return Support::default();
    }
    path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn save(s: &Support) {
    let Some(p) = path() else { return };
    let result = if *s == Support::default() {
        match std::fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    } else {
        serde_json::to_vec(s)
            .map_err(std::io::Error::other)
            .and_then(|b| std::fs::write(&p, b))
    };
    if let Err(e) = result {
        log::warn!("friends: could not keep the supporter status: {e}");
    }
}

/// The current cap and tier; read by the screens.
pub static SUPPORT: GlobalSignal<Support> = Signal::global(load);

/// The friend cap that applies now.
pub fn cap() -> usize {
    SUPPORT.read().friends
}

/// Takes what the server just said; saves it when it changed.
pub fn apply(limits: Option<Limits>, supporter: Option<Supporter>) {
    let next = Support::from_server(limits, supporter);
    if *SUPPORT.peek() != next {
        save(&next);
        *SUPPORT.write() = next;
    }
}

/// Reads the file again (the demo starts or ends).
pub(crate) fn reload() {
    *SUPPORT.write() = load();
}

/// Back to the free plan (sign-out, URL change).
pub fn reset() {
    apply(None, None);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_mean_free() {
        assert_eq!(Support::from_server(None, None), Support::default());
        assert_eq!(Support::default().friends, 5);
    }

    #[test]
    fn parses_the_servers_shape() {
        #[derive(Deserialize)]
        struct Body {
            limits: Option<Limits>,
            supporter: Option<Supporter>,
        }
        let b: Body = serde_json::from_str(
            r#"{"limits":{"friends":10,"daily":150},
                "supporter":{"tier":"semester","until":"2027-06-30T00:00:00.000Z"}}"#,
        )
        .unwrap();
        let s = Support::from_server(b.limits, b.supporter);
        assert_eq!(s.friends, 10);
        assert_eq!(s.supporter.unwrap().duration(), "until 30 Jun 2027");
        let b: Body =
            serde_json::from_str(r#"{"limits":{"friends":5,"daily":100},"supporter":null}"#)
                .unwrap();
        assert_eq!(
            Support::from_server(b.limits, b.supporter),
            Support::default()
        );
    }

    #[test]
    fn lifetime_and_patron_are_for_good() {
        for tier in [Tier::Lifetime, Tier::Patron, Tier::Other] {
            let s = Supporter { tier, until: None };
            assert_eq!(s.duration(), "for good");
        }
        let unknown: Supporter = serde_json::from_str(r#"{"tier":"gold","until":null}"#).unwrap();
        assert_eq!(unknown.tier, Tier::Other);
    }
}
