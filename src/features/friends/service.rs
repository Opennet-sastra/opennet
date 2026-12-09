//! Fetches a friend's timetable from the parent portal. The parent session is
//! separate from the user's own student-portal session and is logged out
//! right after the one page is read.

use sastrakit::portal::modules::timetable::TimetablePage;
use sastrakit::{ClientConfig, Credentials, FetchResult, PortalClient, PortalError, PortalKind};

use super::logic::from_portal;
use super::model::FriendTimetable;
use crate::features::auth::service::OcrSolver;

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
    Other(String),
}

impl FetchError {
    pub fn message(&self) -> String {
        match self {
            Self::Rejected => "Reg no or date of birth didn't match, or the captcha was misread. Check them and try again.".into(),
            Self::Offline => "Couldn't reach SASTRA. Check your connection.".into(),
            Self::NoTimetable => "The portal has no timetable for this student yet.".into(),
            Self::Format => "Timetable format changed. Please report it.".into(),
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
