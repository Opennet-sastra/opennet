//! The friend QR.
//!
//! `https://opennet.punith.tech/#f1.<code>.<reg>.<ddmmyyyy>.<key>`
//!
//! - `code`: the 8-letter invite code (map friendship), `-` when the shower
//!   has no opennet account; the QR then adds a timetable-only friend.
//! - `reg`, `ddmmyyyy`: the shower's register number and date of birth, so
//!   the scanner's phone can read their timetable from the parent portal.
//! - `key`: a one-time public key (base64url, 32 bytes), `-` without a code.
//!   The scanner seals its own reg no + DOB to it so the shower gets the
//!   scanner's timetable too, without the server being able to read it.
//!
//! The website link means a plain phone camera opens the opennet website
//! (and its download). Everything after `#` stays on the phone: browsers never
//! send the fragment to the server.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::NaiveDate;

use super::logic::normalize_reg;

/// Everything before the payload.
pub const PREFIX: &str = "https://opennet.punith.tech/#";
/// Payload version tag.
const TAG: &str = "f1";

/// What a friend QR says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FriendQr {
    pub code: Option<String>,
    pub reg_no: String,
    pub dob: NaiveDate,
    pub key: Option<[u8; 32]>,
}

/// Why a scanned code was refused, worded for the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QrError {
    /// Some other QR (a URL, a payment code…).
    NotOpennet,
    /// An opennet QR from a newer app version.
    NewerVersion,
    /// Looks like ours but a field is broken.
    Damaged,
}

impl QrError {
    pub fn message(self) -> &'static str {
        match self {
            Self::NotOpennet => {
                "That isn't an opennet friend QR. Ask your friend to open Friends → My QR."
            }
            Self::NewerVersion => "Your friend has a newer opennet. Update the app and scan again.",
            Self::Damaged => "Couldn't read that QR. Try again, a little closer.",
        }
    }
}

/// The text to put in the QR.
pub fn encode(qr: &FriendQr) -> String {
    let code = qr.code.as_deref().unwrap_or("-");
    let key = qr
        .key
        .map_or_else(|| "-".to_owned(), |k| URL_SAFE_NO_PAD.encode(k));
    format!(
        "{PREFIX}{TAG}.{code}.{}.{}.{key}",
        normalize_reg(&qr.reg_no),
        qr.dob.format("%d%m%Y")
    )
}

/// Reads a scanned QR. Accepts the payload with or without the website part.
pub fn parse(text: &str) -> Result<FriendQr, QrError> {
    let text = text.trim();
    let payload = text.rsplit_once('#').map_or(text, |(_, p)| p);
    let mut parts = payload.split('.');
    match parts.next() {
        Some(TAG) => {}
        Some(t) if t.len() == 2 && t.starts_with('f') => return Err(QrError::NewerVersion),
        _ => return Err(QrError::NotOpennet),
    }
    let fields: Vec<&str> = parts.collect();
    let [code, reg, dob, key] = fields[..] else {
        return Err(QrError::Damaged);
    };
    let code = match code {
        "-" => None,
        c => {
            Some(crate::features::campus_map::presence::normalize_code(c).ok_or(QrError::Damaged)?)
        }
    };
    let reg_no = normalize_reg(reg);
    if !(5..=16).contains(&reg_no.len()) {
        return Err(QrError::Damaged);
    }
    let dob = NaiveDate::parse_from_str(dob, "%d%m%Y").map_err(|_| QrError::Damaged)?;
    let key = match key {
        "-" => None,
        k => Some(
            URL_SAFE_NO_PAD
                .decode(k)
                .ok()
                .and_then(|b| <[u8; 32]>::try_from(b).ok())
                .ok_or(QrError::Damaged)?,
        ),
    };
    Ok(FriendQr {
        code,
        reg_no,
        dob,
        key,
    })
}

/// Student QR tag (friends on the MongoDB service): `#f2.<reg no>`. Only
/// the reg no: the scan sends a friend request, and DOBs travel later,
/// sealed, between friends' phones (`cloud.rs`).
const TAG_STUDENT: &str = "f2";

/// The text of my student QR.
pub fn encode_student(reg_no: &str) -> String {
    format!("{PREFIX}{TAG_STUDENT}.{}", normalize_reg(reg_no))
}

/// The reg no in a scanned friend QR: a student QR, or an older `f1` QR
/// (its reg no; the rest is not used).
pub fn student_reg(text: &str) -> Result<String, QrError> {
    let text = text.trim();
    let payload = text.rsplit_once('#').map_or(text, |(_, p)| p);
    match payload.split_once('.') {
        Some((TAG_STUDENT, reg)) => {
            let reg = normalize_reg(reg);
            if (6..=12).contains(&reg.len()) && reg.bytes().all(|b| b.is_ascii_digit()) {
                Ok(reg)
            } else {
                Err(QrError::Damaged)
            }
        }
        Some((t, _)) if t.len() == 2 && t.starts_with('f') && t != TAG => {
            Err(QrError::NewerVersion)
        }
        _ => parse(text).map(|q| q.reg_no),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn student_qr_carries_only_the_reg_no() {
        let text = encode_student("128156078");
        assert_eq!(text, "https://opennet.punith.tech/#f2.128156078");
        assert_eq!(student_reg(&text).as_deref(), Ok("128156078"));
        assert_eq!(student_reg(&encode(&sample())).as_deref(), Ok("124003123"));
        assert_eq!(student_reg("f2.12ab"), Err(QrError::Damaged));
        assert_eq!(student_reg("f3.x"), Err(QrError::NewerVersion));
        assert_eq!(student_reg("https://example.com"), Err(QrError::NotOpennet));
    }

    fn sample() -> FriendQr {
        FriendQr {
            code: Some("K7QX2M9P".into()),
            reg_no: "124003123".into(),
            dob: NaiveDate::from_ymd_opt(2004, 2, 1).unwrap(),
            key: Some([7; 32]),
        }
    }

    #[test]
    fn round_trips() {
        let qr = sample();
        let text = encode(&qr);
        assert!(text.starts_with("https://opennet.punith.tech/#f1.K7QX2M9P.124003123.01022004."));
        assert_eq!(parse(&text), Ok(qr));
    }

    #[test]
    fn timetable_only_has_no_code_or_key() {
        let qr = FriendQr {
            code: None,
            key: None,
            ..sample()
        };
        let text = encode(&qr);
        assert!(text.ends_with("#f1.-.124003123.01022004.-"));
        assert_eq!(parse(&text), Ok(qr));
    }

    #[test]
    fn payload_alone_and_spaces_are_fine() {
        let text = encode(&sample());
        let payload = text.rsplit_once('#').unwrap().1;
        assert_eq!(parse(&format!("  {payload}\n")), Ok(sample()));
    }

    #[test]
    fn refuses_other_codes() {
        assert_eq!(parse("https://example.com"), Err(QrError::NotOpennet));
        assert_eq!(parse("upi://pay?pa=x@y"), Err(QrError::NotOpennet));
        assert_eq!(parse("f2.a.b.c.d.e"), Err(QrError::NewerVersion));
        assert_eq!(
            parse("f1.K7QX2M9P.124003123.31022004.-"),
            Err(QrError::Damaged)
        );
        assert_eq!(
            parse("f1.K7QX2M9P.124003123.01022004.short"),
            Err(QrError::Damaged)
        );
        assert_eq!(parse("f1.0000.124003123.01022004.-"), Err(QrError::Damaged));
        assert_eq!(parse("f1.-.12.01022004.-"), Err(QrError::Damaged));
        assert_eq!(parse("f1.-.124003123.01022004"), Err(QrError::Damaged));
    }
}
