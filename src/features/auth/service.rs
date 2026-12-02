//! Login actions. Each takes the shared `SyncService` and the state handles,
//! and reports progress through `AppState::status`.

// `AppState` is a bundle of signal handles; async tasks need their own copy.
#![allow(clippy::large_types_passed_by_value)]

use dioxus::prelude::*;
use sastrakit_legacy::{Credentials, PortalData, SyncService};

use super::AuthState;
use crate::app::{AppState, Tab};
use crate::core::captcha::solve_captcha;

/// Why a captcha is being fetched; only changes the status messages.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CaptchaReason {
    /// First load when the app opens.
    Initial,
    /// The user pressed "Reload".
    Reload,
    /// Right after logging out.
    AfterLogout,
}

/// Status line after a captcha loaded; `None` keeps the current message.
fn solved_message(reason: CaptchaReason, solved: bool) -> Option<&'static str> {
    match (reason, solved) {
        (CaptchaReason::Initial, true) => {
            Some("Captcha automatically recognized. Verify before signing in.")
        }
        (CaptchaReason::Initial, false) => Some("Enter the captcha shown below."),
        (CaptchaReason::Reload, true) => Some("Captcha automatically recognized."),
        (CaptchaReason::Reload, false) => Some("Enter the new captcha."),
        (CaptchaReason::AfterLogout, _) => None,
    }
}

/// Fetch a captcha, try to solve it on-device, and fill the form.
pub async fn fetch_captcha(
    svc: SyncService,
    auth: AuthState,
    app: AppState,
    reason: CaptchaReason,
) {
    let AuthState {
        mut captcha_input,
        mut challenge,
        mut ocr_debug,
        mut busy,
        ..
    } = auth;
    let mut status = app.status;
    busy.set(true);
    match reason {
        CaptchaReason::Initial => status.set("Loading captcha...".into()),
        CaptchaReason::Reload => {
            status.set("Refreshing captcha...".into());
            auth.reset_captcha();
        }
        CaptchaReason::AfterLogout => {}
    }

    match svc.fetch_captcha().await {
        Ok(ch) => {
            let (text, info) = solve_captcha(&svc, &ch.data_uri);
            ocr_debug.set(info);
            let solved = text.is_some();
            if let Some(text) = text {
                captcha_input.set(text);
            }
            challenge.set(Some(ch));
            if let Some(msg) = solved_message(reason, solved) {
                status.set(msg.into());
            }
        }
        Err(err) => status.set(match reason {
            CaptchaReason::Initial => format!("Failed to load captcha: {err}"),
            CaptchaReason::Reload => format!("Captcha refresh failed: {err}"),
            CaptchaReason::AfterLogout => format!("Logged out, but captcha loading failed: {err}"),
        }),
    }
    busy.set(false);
}

/// Validate the form, log in and sync portal data. On failure a fresh captcha
/// is fetched so the user can retry.
pub async fn login(svc: SyncService, auth: AuthState, app: AppState) {
    let mut status = app.status;
    let reg = auth.reg_no.peek().trim().to_string();
    let pwd = auth.password.peek().clone();
    let cap = auth.captcha_input.peek().trim().to_string();
    if reg.is_empty() || pwd.is_empty() || cap.is_empty() {
        status.set("Please fill in all login fields.".into());
        return;
    }
    let Some(challenge) = auth.challenge.peek().clone() else {
        status.set("Captcha is unavailable. Please reload it.".into());
        return;
    };

    let mut busy = auth.busy;
    busy.set(true);
    status.set("Authenticating and synchronizing student data...".into());
    let creds = Credentials {
        reg_number: reg,
        password: pwd,
    };

    match svc
        .login_and_sync(&creds, &cap, &challenge.session_id)
        .await
    {
        Ok(()) => {
            let (mut portal, mut logged_in, mut tab, mut password) =
                (app.portal, app.logged_in, app.tab, auth.password);
            portal.set(svc.storage().get_portal_data());
            logged_in.set(true);
            tab.set(Tab::Profile);
            password.set(String::new());
            auth.reset_captcha();
            status.set("Login successful! Welcome to your dashboard.".into());
        }
        Err(err) => {
            status.set(format!("Login failed: {err}"));
            auth.reset_captcha();
            match svc.fetch_captcha().await {
                Ok(ch) => {
                    let mut challenge = auth.challenge;
                    challenge.set(Some(ch));
                }
                Err(captcha_err) => status.set(format!(
                    "Login failed: {err}. Captcha refresh failed: {captcha_err}"
                )),
            }
        }
    }
    busy.set(false);
}

/// Forget the session and private data, reset navigation, and load a captcha
/// for the next login.
pub fn logout(svc: &SyncService, auth: AuthState, app: AppState) {
    svc.storage().clear_session();
    let AppState {
        mut logged_in,
        mut portal,
        mut tab,
        mut status,
        ..
    } = app;
    logged_in.set(false);
    portal.set(PortalData::default());
    tab.set(Tab::Updates);
    app.clear_drilldowns();
    auth.reset_form();
    status.set("You have successfully logged out.".into());
    spawn(fetch_captcha(
        svc.clone(),
        auth,
        app,
        CaptchaReason::AfterLogout,
    ));
}
