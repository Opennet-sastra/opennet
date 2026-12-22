//! What a report holds, and the form's checks (the server checks again).

/// Report kinds, as stored on the server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Bug,
    Idea,
    Other,
}

impl Kind {
    pub const ALL: [Self; 3] = [Self::Bug, Self::Idea, Self::Other];

    pub fn key(self) -> &'static str {
        match self {
            Self::Bug => "bug",
            Self::Idea => "idea",
            Self::Other => "other",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Bug => "Problem",
            Self::Idea => "Idea",
            Self::Other => "Other",
        }
    }
}

pub const TITLE_MAX: usize = 120;
pub const BODY_MAX: usize = 4000;
pub const CONTACT_MAX: usize = 200;

/// A checked report, ready to send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub kind: Kind,
    pub title: String,
    pub body: String,
    pub contact: Option<String>,
}

/// Per-field messages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Errors {
    pub title: Option<&'static str>,
    pub body: Option<&'static str>,
    pub contact: Option<&'static str>,
}

pub fn validate(kind: Kind, title: &str, body: &str, contact: &str) -> Result<Report, Errors> {
    let (title, body, contact) = (title.trim(), body.trim(), contact.trim());
    let mut e = Errors::default();
    match title.chars().count() {
        0..=2 => e.title = Some("Give it a short title (3 characters or more)."),
        n if n > TITLE_MAX => e.title = Some("Keep the title under 120 characters."),
        _ => {}
    }
    match body.chars().count() {
        0..=9 => e.body = Some("Tell us a little more (10 characters or more)."),
        n if n > BODY_MAX => e.body = Some("That's too long: 4000 characters at most."),
        _ => {}
    }
    if contact.chars().count() > CONTACT_MAX {
        e.contact = Some("200 characters at most.");
    }
    if e != Errors::default() {
        return Err(e);
    }
    Ok(Report {
        kind,
        title: title.to_owned(),
        body: body.to_owned(),
        contact: (!contact.is_empty()).then(|| contact.to_owned()),
    })
}

/// `android aarch64`, `windows x86_64 (dev)`.
pub fn platform() -> String {
    let dev = if crate::core::channel::version_suffix().is_empty() {
        ""
    } else {
        " (dev)"
    };
    format!("{} {}{dev}", std::env::consts::OS, std::env::consts::ARCH)
}

/// 32 lowercase hex characters (the server's format for the install id).
pub fn hex_id(bytes: [u8; 16]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::with_capacity(32), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

pub fn is_hex_id(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_the_form() {
        let ok = validate(
            Kind::Bug,
            "  Map is blank ",
            " Nothing shows after login. ",
            " ",
        )
        .unwrap();
        assert_eq!(ok.title, "Map is blank");
        assert_eq!(ok.body, "Nothing shows after login.");
        assert_eq!(ok.contact, None);
        let e = validate(Kind::Idea, "ab", "short", &"x".repeat(201)).unwrap_err();
        assert!(e.title.is_some() && e.body.is_some() && e.contact.is_some());
        let e = validate(Kind::Other, &"t".repeat(121), &"b".repeat(4001), "").unwrap_err();
        assert!(e.title.is_some() && e.body.is_some());
        let ok = validate(Kind::Other, "Hi there", "0123456789", "me@x.in").unwrap();
        assert_eq!(ok.contact.as_deref(), Some("me@x.in"));
    }

    #[test]
    fn kind_keys_are_distinct() {
        let keys: std::collections::HashSet<_> = Kind::ALL.iter().map(|k| k.key()).collect();
        assert_eq!(keys.len(), Kind::ALL.len());
    }

    #[test]
    fn install_ids() {
        let id = hex_id([0xab; 16]);
        assert_eq!(id.len(), 32);
        assert!(is_hex_id(&id));
        assert!(!is_hex_id("ABAB"));
        assert!(!is_hex_id(&"g".repeat(32)));
    }
}
