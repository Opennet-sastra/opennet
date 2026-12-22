//! A friend card: who I am for a friend's timetable (reg no, DOB, name),
//! sealed to the one-time key in their QR so only their phone can open it.
//!
//! Sealed boxes (`X25519` + `XSalsa20-Poly1305`, `crypto_box`): the sender needs
//! only the receiver's public key, and adds 48 bytes. The server that carries
//! the box between the two phones cannot read it.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::NaiveDate;
use crypto_box::aead::OsRng;
use crypto_box::{PublicKey, SecretKey};

use super::logic::normalize_reg;

/// Longest name kept in a card (the server caps the whole box at 600 chars).
const MAX_NAME: usize = 40;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub reg_no: String,
    pub dob: NaiveDate,
    pub name: String,
}

/// A new one-time key pair: (secret, public).
pub fn new_keys() -> ([u8; 32], [u8; 32]) {
    let secret = SecretKey::generate(&mut OsRng);
    let public = *secret.public_key().as_bytes();
    (secret.to_bytes(), public)
}

/// The public half of a secret key.
pub fn public_of(secret: &[u8; 32]) -> [u8; 32] {
    *SecretKey::from(*secret).public_key().as_bytes()
}

/// `reg|ddmmyyyy|name`.
fn to_plain(card: &Card) -> String {
    let name: String = card
        .name
        .chars()
        .filter(|c| *c != '|' && !c.is_control())
        .take(MAX_NAME)
        .collect();
    format!(
        "{}|{}|{}",
        normalize_reg(&card.reg_no),
        card.dob.format("%d%m%Y"),
        name.trim()
    )
}

fn from_plain(text: &str) -> Option<Card> {
    let mut parts = text.splitn(3, '|');
    let reg_no = normalize_reg(parts.next()?);
    let dob = NaiveDate::parse_from_str(parts.next()?, "%d%m%Y").ok()?;
    let name = parts.next().unwrap_or_default().trim().to_owned();
    (!reg_no.is_empty()).then_some(Card { reg_no, dob, name })
}

/// Seals `card` to `public`; base64url text for the server.
pub fn seal(public: &[u8; 32], card: &Card) -> Option<String> {
    let sealed = PublicKey::from(*public)
        .seal(&mut OsRng, to_plain(card).as_bytes())
        .ok()?;
    Some(URL_SAFE_NO_PAD.encode(sealed))
}

/// Opens a sealed card with our `secret`. `None` if it isn't for us.
pub fn open(secret: &[u8; 32], sealed: &str) -> Option<Card> {
    let bytes = URL_SAFE_NO_PAD.decode(sealed.trim()).ok()?;
    let plain = SecretKey::from(*secret).unseal(&bytes).ok()?;
    from_plain(std::str::from_utf8(&plain).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card() -> Card {
        Card {
            reg_no: "124003123".into(),
            dob: NaiveDate::from_ymd_opt(2004, 2, 1).unwrap(),
            name: "Arjun | K".into(),
        }
    }

    #[test]
    fn seals_and_opens() {
        let (secret, public) = new_keys();
        let sealed = seal(&public, &card()).unwrap();
        assert!(sealed.len() < 200, "{}", sealed.len());
        let opened = open(&secret, &sealed).unwrap();
        assert_eq!(opened.reg_no, "124003123");
        assert_eq!(opened.dob, card().dob);
        assert_eq!(opened.name, "Arjun  K");
    }

    #[test]
    fn only_the_right_key_opens_it() {
        let (_, public) = new_keys();
        let (other_secret, _) = new_keys();
        let sealed = seal(&public, &card()).unwrap();
        assert_eq!(open(&other_secret, &sealed), None);
        assert_eq!(open(&other_secret, "not base64 !"), None);
    }

    #[test]
    fn long_names_are_cut() {
        let (secret, public) = new_keys();
        let long = Card {
            name: "x".repeat(500),
            ..card()
        };
        let sealed = seal(&public, &long).unwrap();
        assert!(sealed.len() <= 600);
        assert_eq!(open(&secret, &sealed).unwrap().name.len(), MAX_NAME);
    }
}
