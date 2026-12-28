//! Fetches a friend's timetable from the parent portal, and checks a date of
//! birth against it. The parent session is
//! separate from the user's own student-portal session and is logged out
//! right after the one page is read.

use sastrakit::portal::modules::timetable::TimetablePage;
use sastrakit::{ClientConfig, Credentials, FetchResult, PortalClient, PortalError, PortalKind};

use super::logic::from_portal;
use super::model::FriendTimetable;
use crate::features::auth::service::OcrSolver;
use crate::features::demo;

/// Why a fetch failed, worded for the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchError {
    /// Reg no / DOB rejected (the portal reports a misread captcha the same way).
    Rejected,
    Offline,
    /// The portal answered but shows no timetable for this student.
    NoTimetable,
    /// The page didn't look like a timetable: never show a guess.
    Format,
    /// Asked for in the demo, which contacts nobody.
    Demo,
    Other(String),
}

impl FetchError {
    pub fn message(&self) -> String {
        match self {
            Self::Rejected => "Reg no or date of birth didn't match, or the captcha was misread. Check them and try again.".into(),
            Self::Offline => "Couldn't reach SASTRA. Check your connection.".into(),
            Self::NoTimetable => "The portal has no timetable for this student yet.".into(),
            // Between semesters the portal shows no timetable table at all.
            Self::Format => "Their timetable isn't on the portal yet (between semesters?). Try again later.".into(),
            Self::Demo => "The demo can't fetch timetables: it never contacts SASTRA.".into(),
            Self::Other(e) => format!("Couldn't fetch the timetable ({e})."),
        }
    }
}

impl From<PortalError> for FetchError {
    fn from(e: PortalError) -> Self {
        match e {
            PortalError::InvalidCredentials | PortalError::WrongCaptcha => Self::Rejected,
            PortalError::Network { .. }
            | PortalError::Timeout { .. }
            | PortalError::PortalDown { .. } => Self::Offline,
            PortalError::LayoutChanged { .. } | PortalError::Parse { .. } => Self::Format,
            other => Self::Other(format!("{other:?}")),
        }
    }
}

/// Logs into the parent portal as `reg_no` / `dob`, reads the timetable,
/// logs out. Two captcha attempts: a misread captcha looks like a wrong
/// password to the portal, and more tries would risk a lockout.
pub async fn fetch_timetable(
    reg_no: &str,
    dob: chrono::NaiveDate,
    now_unix: i64,
) -> Result<FriendTimetable, FetchError> {
    if demo::active() {
        return demo::friend_timetable(reg_no).ok_or(FetchError::Demo);
    }
    let config = ClientConfig {
        captcha_attempts: 2,
        ..ClientConfig::default()
    };
    let client = PortalClient::new_for(PortalKind::Parent, config)?;
    let session = client
        .login(&Credentials::parent(reg_no.trim(), dob), &OcrSolver)
        .await?;
    let result = client.fetch::<TimetablePage>(&session).await;
    if let Err(e) = client.logout(&session).await {
        log::warn!("friends: parent logout failed: {e:?}");
    }
    match result? {
        FetchResult::Fresh(page) => {
            let tt = from_portal(&page, now_unix);
            if tt.slots.is_empty() {
                Err(FetchError::NoTimetable)
            } else {
                Ok(tt)
            }
        }
        FetchResult::Empty => Err(FetchError::NoTimetable),
        FetchResult::Failed { error, .. } => Err(error.into()),
    }
}

/// Whether the parent portal accepts a date of birth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DobCheck {
    Accepted,
    /// Refused twice (a misread captcha looks the same, so it is tried again
    /// once; more tries would risk a lockout).
    Refused,
    /// Couldn't tell (offline, portal down, ...): the message says why.
    Unsure(String),
}

impl DobCheck {
    /// Message for a DOB the portal refused.
    pub fn refused_message(reg_no: &str) -> String {
        format!("The parent portal didn't accept this date of birth for {reg_no}. Check it and try again.")
    }
}

/// Logs into the parent portal as `reg_no` / `dob` and straight out again.
pub async fn check_dob(reg_no: &str, dob: chrono::NaiveDate) -> DobCheck {
    if demo::active() {
        return DobCheck::Accepted;
    }
    let config = ClientConfig {
        captcha_attempts: 2,
        ..ClientConfig::default()
    };
    let client = match PortalClient::new_for(PortalKind::Parent, config) {
        Ok(c) => c,
        Err(e) => return DobCheck::Unsure(FetchError::from(e).message()),
    };
    match client
        .login(&Credentials::parent(reg_no.trim(), dob), &OcrSolver)
        .await
    {
        Ok(session) => {
            if let Err(e) = client.logout(&session).await {
                log::warn!("friends: parent logout failed: {e:?}");
            }
            DobCheck::Accepted
        }
        Err(PortalError::InvalidCredentials) => DobCheck::Refused,
        Err(PortalError::WrongCaptcha) => {
            DobCheck::Unsure("Couldn't read the portal's captcha. Try again.".into())
        }
        Err(e) => DobCheck::Unsure(FetchError::from(e).message()),
    }
}
