//! Pure auth rules: no I/O, no signals.

use sastrakit::{Error, PortalError};

use crate::ui::layout::Route;

/// Why a sign-in attempt failed, in the categories the user sees.
/// Built from the typed error variants; never from message text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoginFailure {
    /// The portal rejected the register number or password.
    WrongCredentials,
    /// The captcha was rejected even after sastrakit's retries.
    WrongCaptcha,
    /// The portal did not serve a captcha image.
    CaptchaUnavailable,
    /// No connection, DNS or TLS failure.
    Network,
    /// The request ran out of time.
    Timeout,
    /// The portal answered with a server error or maintenance page.
    PortalDown,
    /// Anything else; carries sastrakit's developer-facing reason (no secrets).
    Other(String),
}

impl LoginFailure {
    /// Classifies a sastrakit error.
    pub fn from_error(error: &Error) -> Self {
        match error {
            Error::Portal(portal) => Self::from_portal(portal),
            other => Self::Other(other.to_string()),
        }
    }

    fn from_portal(error: &PortalError) -> Self {
        match error {
            PortalError::InvalidCredentials => Self::WrongCredentials,
            PortalError::WrongCaptcha => Self::WrongCaptcha,
            PortalError::CaptchaUnavailable => Self::CaptchaUnavailable,
            PortalError::Network { .. } => Self::Network,
            PortalError::Timeout { .. } => Self::Timeout,
            PortalError::PortalDown { .. } => Self::PortalDown,
            other => Self::Other(other.to_string()),
        }
    }

    /// The text shown inline on the login form (see docs/features/auth.md).
    pub fn message(&self) -> String {
        match self {
            Self::WrongCredentials => "Wrong registration number or password.".into(),
            Self::WrongCaptcha => "Wrong captcha. Try again.".into(),
            Self::CaptchaUnavailable => {
                "The portal isn't serving captcha images right now. Please try again later.".into()
            }
            Self::Network => {
                "Network error. Please check your internet connection and try again.".into()
            }
            Self::Timeout => {
                "The request timed out. Please check your connection and try again.".into()
            }
            Self::PortalDown => {
                "The SASTRA portal is down or under maintenance. Please try again later.".into()
            }
            Self::Other(reason) => format!("Login failed: {reason}"),
        }
    }
}

/// Status line shown while a sign-in is running.
pub const SIGNING_IN_STATUS: &str = "Signing in… solving captcha";

/// Submit is enabled once both fields have content and no request is running.
pub fn can_submit(reg_no: &str, password: &str, busy: bool) -> bool {
    !busy && !reg_no.trim().is_empty() && !password.is_empty()
}

/// Where the session state sends the user from `route`, if anywhere:
/// signed out on a session route → `Login`; signed in on `Login` → `Home`.
pub fn session_redirect(route: &Route, welcomed: bool, logged_in: bool) -> Option<Route> {
    let portal_home = || {
        if logged_in {
            Route::Home {}
        } else {
            Route::Login {}
        }
    };
    match route {
        // Google first (or skipped), then the portal login, then the app.
        Route::Welcome {} => welcomed.then(portal_home),
        r if !welcomed && (r.requires_session() || *r == Route::Login {}) => {
            Some(Route::Welcome {})
        }
        Route::Login {} if logged_in => Some(Route::Home {}),
        r if !logged_in && r.requires_session() => Some(Route::Login {}),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn portal(e: PortalError) -> LoginFailure {
        LoginFailure::from_error(&Error::Portal(e))
    }

    #[test]
    fn maps_each_portal_variant() {
        assert_eq!(
            portal(PortalError::InvalidCredentials),
            LoginFailure::WrongCredentials
        );
        assert_eq!(
            portal(PortalError::WrongCaptcha),
            LoginFailure::WrongCaptcha
        );
        assert_eq!(
            portal(PortalError::CaptchaUnavailable),
            LoginFailure::CaptchaUnavailable
        );
        assert_eq!(
            portal(PortalError::Network {
                context: "logging in".into(),
                detail: "dns".into()
            }),
            LoginFailure::Network
        );
        assert_eq!(
            portal(PortalError::Timeout {
                context: "logging in".into()
            }),
            LoginFailure::Timeout
        );
        assert_eq!(
            portal(PortalError::PortalDown { status: Some(503) }),
            LoginFailure::PortalDown
        );
    }

    #[test]
    fn unlisted_errors_become_other_with_a_reason() {
        let f = portal(PortalError::Cancelled);
        assert!(matches!(f, LoginFailure::Other(_)));
        assert!(f.message().starts_with("Login failed: "));
        assert!(matches!(
            LoginFailure::from_error(&Error::NotLoggedIn),
            LoginFailure::Other(_)
        ));
    }

    #[test]
    fn messages_match_the_error_table() {
        assert_eq!(
            LoginFailure::WrongCredentials.message(),
            "Wrong registration number or password."
        );
        assert_eq!(
            LoginFailure::WrongCaptcha.message(),
            "Wrong captcha. Try again."
        );
        assert!(LoginFailure::Network
            .message()
            .starts_with("Network error."));
        assert!(LoginFailure::Timeout.message().contains("timed out"));
        assert!(LoginFailure::PortalDown.message().contains("portal"));
        assert!(LoginFailure::CaptchaUnavailable
            .message()
            .contains("captcha"));
    }

    #[test]
    fn submit_needs_both_fields_and_no_request_in_flight() {
        assert!(can_submit("123456789", "pw", false));
        assert!(!can_submit("  ", "pw", false));
        assert!(!can_submit("123456789", "", false));
        assert!(!can_submit("123456789", "pw", true));
    }

    #[test]
    fn redirects_follow_the_session() {
        // Past Welcome: the portal session decides.
        assert_eq!(
            session_redirect(&Route::Settings {}, true, false),
            Some(Route::Login {})
        );
        assert_eq!(session_redirect(&Route::Settings {}, true, true), None);
        assert_eq!(session_redirect(&Route::Login {}, true, false), None);
        assert_eq!(
            session_redirect(&Route::Login {}, true, true),
            Some(Route::Home {})
        );
        assert_eq!(
            session_redirect(&Route::NotFound { segments: vec![] }, false, false),
            None
        );
        // No Google account yet: everything goes to Welcome first.
        for r in [Route::Home {}, Route::Login {}, Route::Settings {}] {
            assert_eq!(session_redirect(&r, false, true), Some(Route::Welcome {}));
        }
        assert_eq!(session_redirect(&Route::Welcome {}, false, false), None);
        assert_eq!(
            session_redirect(&Route::Welcome {}, true, false),
            Some(Route::Login {})
        );
        assert_eq!(
            session_redirect(&Route::Welcome {}, true, true),
            Some(Route::Home {})
        );
    }
}
