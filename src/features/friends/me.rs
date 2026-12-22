//! The secret halves of the one-time keys in QR codes I have shown, until the
//! friend's sealed reply arrives, and friends' opened cards waiting for their
//! timetable. Sealed with the OS vault (`friends-me.sealed`). My DOB lives in
//! [`super::identity`].

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::features::account::service::{read_sealed, write_sealed};

const FILE: &str = "friends-me.sealed";
/// Keys older than this are dropped: invite codes live 24 h, and a reply not
/// collected within a day after that is deleted by the server.
const KEY_TTL_SECS: i64 = 3 * 86_400;
/// At most this many keys are kept (oldest dropped first).
const MAX_KEYS: usize = 20;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Me {
    /// Older versions kept my DOB here (`YYYY-MM-DD`). Read once, moved to
    /// the identity file, never written again.
    #[serde(default, rename = "dob", skip_serializing)]
    pub legacy_dob: Option<String>,
    #[serde(default)]
    pub keys: Vec<PendingKey>,
    /// Friends who scanned my QR, whose timetable isn't read yet.
    #[serde(default)]
    pub waiting: Vec<Waiting>,
    /// My long-term card key (base64url secret) for friends on the MongoDB
    /// service (`cloud.rs`): friends seal their cards to its public half.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_key: Option<String>,
}

/// A friend's opened card, until their timetable is read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waiting {
    pub account_id: String,
    pub name: String,
    pub reg_no: String,
    /// `YYYY-MM-DD`.
    pub dob: String,
    /// Portal refusals so far (a misread captcha looks the same).
    #[serde(default)]
    pub tries: u8,
}

impl Waiting {
    pub fn dob(&self) -> Option<NaiveDate> {
        NaiveDate::parse_from_str(&self.dob, "%Y-%m-%d").ok()
    }
}

/// Give up on a card after this many portal refusals.
pub const MAX_TRIES: u8 = 3;

/// The secret key for the QR showing invite `code`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingKey {
    pub code: String,
    /// base64url, 32 bytes.
    pub secret: String,
    /// Unix seconds.
    pub created_at: i64,
    /// When the invite code expires (unix seconds); 0 = unknown.
    #[serde(default)]
    pub expires_at: i64,
}

/// A QR code is shown again only while it has at least this long left.
const REUSE_MIN_LEFT: i64 = 3600;

impl Me {
    /// The DOB an older version kept here.
    pub fn legacy_dob(&self) -> Option<NaiveDate> {
        NaiveDate::parse_from_str(self.legacy_dob.as_deref()?, "%Y-%m-%d").ok()
    }

    /// Remembers the secret for `code`, dropping expired and excess keys.
    pub fn add_key(&mut self, code: &str, secret: &[u8; 32], now: i64, expires_at: i64) {
        self.keys.retain(|k| k.code != code);
        self.keys.push(PendingKey {
            code: code.to_owned(),
            secret: URL_SAFE_NO_PAD.encode(secret),
            created_at: now,
            expires_at,
        });
        self.prune(now);
    }

    /// The newest code still worth showing, with its public key.
    pub fn current_qr(
        &self,
        now: i64,
    ) -> Option<(crate::features::campus_map::presence::Invite, [u8; 32])> {
        let k = self.keys.last()?;
        if k.expires_at - now < REUSE_MIN_LEFT {
            return None;
        }
        let secret = self.key_for(&k.code)?;
        let public = *crypto_box::SecretKey::from(secret).public_key().as_bytes();
        Some((
            crate::features::campus_map::presence::Invite {
                code: k.code.clone(),
                expires_at: k.expires_at,
            },
            public,
        ))
    }

    pub fn prune(&mut self, now: i64) {
        self.keys.retain(|k| now - k.created_at < KEY_TTL_SECS);
        let extra = self.keys.len().saturating_sub(MAX_KEYS);
        self.keys.drain(..extra);
    }

    /// The secret for `code`, if this phone made that QR.
    pub fn key_for(&self, code: &str) -> Option<[u8; 32]> {
        let k = self.keys.iter().find(|k| k.code == code)?;
        URL_SAFE_NO_PAD
            .decode(&k.secret)
            .ok()
            .and_then(|b| <[u8; 32]>::try_from(b).ok())
    }

    /// My long-term card key, if made.
    pub fn card_secret(&self) -> Option<[u8; 32]> {
        URL_SAFE_NO_PAD
            .decode(self.card_key.as_deref()?)
            .ok()
            .and_then(|b| <[u8; 32]>::try_from(b).ok())
    }

    pub fn set_card_secret(&mut self, secret: &[u8; 32]) {
        self.card_key = Some(URL_SAFE_NO_PAD.encode(secret));
    }

    pub fn forget_key(&mut self, code: &str) {
        self.keys.retain(|k| k.code != code);
    }

    /// Queues a friend's opened card (replacing one for the same reg no).
    pub fn queue(&mut self, account_id: String, name: String, card: super::card::Card) {
        let name = if name.is_empty() { card.name } else { name };
        self.waiting.retain(|w| w.reg_no != card.reg_no);
        self.waiting.push(Waiting {
            account_id,
            name,
            reg_no: card.reg_no,
            dob: card.dob.format("%Y-%m-%d").to_string(),
            tries: 0,
        });
    }

    pub fn unqueue(&mut self, reg_no: &str) {
        self.waiting.retain(|w| w.reg_no != reg_no);
    }

    /// Counts a refusal; drops the card after [`MAX_TRIES`].
    pub fn refused(&mut self, reg_no: &str) {
        for w in &mut self.waiting {
            if w.reg_no == reg_no {
                w.tries += 1;
            }
        }
        self.waiting.retain(|w| w.tries < MAX_TRIES);
    }
}

fn path() -> Option<std::path::PathBuf> {
    crate::ui::theme::prefs::data_dir().map(|d| d.join(FILE))
}

pub fn load() -> Me {
    path()
        .and_then(|p| read_sealed(&p))
        .and_then(|plain| serde_json::from_slice(&plain).ok())
        .unwrap_or_default()
}

pub fn save(me: &Me) -> Result<(), String> {
    let path = path().ok_or("This device has no writable app folder.")?;
    let plain = serde_json::to_vec(me).map_err(|e| e.to_string())?;
    write_sealed(&path, &plain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_expire_and_stay_bounded() {
        let mut me = Me::default();
        me.add_key("AAAAAAAA", &[1; 32], 0, 86_400);
        assert_eq!(me.key_for("AAAAAAAA"), Some([1; 32]));
        assert_eq!(
            me.current_qr(0).map(|(i, _)| i.code),
            Some("AAAAAAAA".into())
        );
        assert!(me.current_qr(86_400 - 60).is_none(), "under an hour left");
        me.add_key("BBBBBBBB", &[2; 32], KEY_TTL_SECS, 0);
        assert_eq!(me.key_for("AAAAAAAA"), None, "expired");
        for i in 0..30 {
            me.add_key(&format!("C{i:07}"), &[3; 32], KEY_TTL_SECS, 0);
        }
        assert_eq!(me.keys.len(), MAX_KEYS);
        me.forget_key("C0000029");
        assert_eq!(me.key_for("C0000029"), None);
    }

    #[test]
    fn waiting_cards_give_up_after_refusals() {
        let mut me = Me::default();
        let card = super::super::card::Card {
            reg_no: "124003123".into(),
            dob: NaiveDate::from_ymd_opt(2004, 2, 1).unwrap(),
            name: "Arjun".into(),
        };
        me.queue("id".into(), String::new(), card.clone());
        me.queue("id".into(), "Arjun K".into(), card);
        assert_eq!(me.waiting.len(), 1);
        assert_eq!(me.waiting[0].name, "Arjun K");
        for _ in 0..MAX_TRIES - 1 {
            me.refused("124003123");
        }
        assert_eq!(me.waiting.len(), 1);
        me.refused("124003123");
        assert_eq!(me.waiting.len(), 0);
    }

    #[test]
    fn old_dob_is_read_but_not_written() {
        let me: Me = serde_json::from_str(r#"{"dob":"2004-02-01","keys":[]}"#).unwrap();
        assert_eq!(me.legacy_dob(), NaiveDate::from_ymd_opt(2004, 2, 1));
        let text = serde_json::to_string(&me).unwrap();
        assert!(!text.contains("dob"), "{text}");
    }
}
