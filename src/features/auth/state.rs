//! Login form state.

use dioxus::prelude::*;
use sastrakit_legacy::CaptchaChallenge;

/// Signals behind the login form. `Copy`, so components and async tasks can
/// take it by value; provided once at the app root.
#[derive(Clone, Copy, PartialEq)]
pub struct AuthState {
    pub reg_no: Signal<String>,
    pub password: Signal<String>,
    pub captcha_input: Signal<String>,
    pub challenge: Signal<Option<CaptchaChallenge>>,
    /// What the captcha OCR saw (shown under the captcha field).
    pub ocr_debug: Signal<String>,
    /// True while a captcha fetch or login is running; blocks repeat actions.
    pub busy: Signal<bool>,
}

impl AuthState {
    /// Clear the captcha text and image (before fetching a new one).
    pub fn reset_captcha(mut self) {
        self.captcha_input.set(String::new());
        self.challenge.set(None);
    }

    /// Clear everything the user typed.
    pub fn reset_form(mut self) {
        self.reg_no.set(String::new());
        self.password.set(String::new());
        self.reset_captcha();
    }
}

/// Create the login state and share it with every component below.
pub fn use_auth_provider() -> AuthState {
    let state = AuthState {
        reg_no: use_signal(String::new),
        password: use_signal(String::new),
        captcha_input: use_signal(String::new),
        challenge: use_signal(|| None),
        ocr_debug: use_signal(String::new),
        busy: use_signal(|| false),
    };
    use_context_provider(|| state)
}
