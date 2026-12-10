//! Pull-to-refresh feedback. The spinner shows for at most [`SPINNER_MAX`];
//! the refresh carries on in the background and, if it fails, one toast says
//! why ([`failure_message`]). Data that did refresh simply appears.

use std::time::Duration;

use sastrakit::{ErrorKind, Event, SyncReport};
use tokio::sync::broadcast::{error::RecvError, Receiver};

use super::toast_host::ToastHandle;
use crate::ui::theme::Tone;

/// Longest time the pull-to-refresh spinner stays up.
pub const SPINNER_MAX: Duration = Duration::from_secs(2);

/// Give up waiting for the refresh's result after this long.
const WATCH_FOR: Duration = Duration::from_secs(120);

/// Why a failure happened, in plain words; the most telling failure wins.
fn reason(kinds: &[ErrorKind]) -> &'static str {
    let has = |k: ErrorKind| kinds.contains(&k);
    if has(ErrorKind::Network) {
        "no internet connection"
    } else if has(ErrorKind::PortalDown) {
        "the SASTRA portal isn't responding"
    } else if has(ErrorKind::SessionExpired) || has(ErrorKind::Auth) {
        "couldn't sign in to the portal"
    } else if has(ErrorKind::LayoutChanged) || has(ErrorKind::Parse) {
        "the portal page changed (an app update will fix this)"
    } else if has(ErrorKind::Storage) {
        "couldn't save to this device"
    } else {
        "something went wrong"
    }
}

/// Toast text for a finished sync; `None` when nothing worth telling failed.
/// A rejected password is left to the "sign in again" dialog, and pages the
/// app can't read yet (`Unsupported`) are not failures.
pub fn failure_message(report: &SyncReport) -> Option<String> {
    let kinds: Vec<ErrorKind> = report
        .failed
        .iter()
        .map(|(_, k)| *k)
        .filter(|k| *k != ErrorKind::Unsupported)
        .collect();
    if kinds.is_empty() || kinds.contains(&ErrorKind::InvalidCredentials) {
        return None;
    }
    let lead = if report.updated.is_empty() {
        "Couldn't refresh"
    } else {
        "Some data couldn't refresh"
    };
    Some(format!("{lead}: {}. Showing saved data.", reason(&kinds)))
}

/// Waits for the next sync to finish (the one the pull started; `events`
/// must be subscribed before it starts) and toasts its failure, if any.
pub async fn report_failure(mut events: Receiver<Event>, toast: ToastHandle) {
    let wait = async {
        loop {
            match events.recv().await {
                Ok(Event::SyncFinished(report)) => return Some(report),
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return None,
            }
        }
    };
    if let Ok(Some(report)) = tokio::time::timeout(WATCH_FOR, wait).await {
        if let Some(message) = failure_message(&report) {
            toast.show(message, Tone::Warning);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sastrakit::Resource;

    fn report(updated: &[Resource], failed: &[(Resource, ErrorKind)]) -> SyncReport {
        SyncReport {
            updated: updated.to_vec(),
            failed: failed.to_vec(),
            skipped: Vec::new(),
        }
    }

    #[test]
    fn success_and_quiet_failures_say_nothing() {
        assert_eq!(
            failure_message(&report(&[Resource::AttendanceSummary], &[])),
            None
        );
        let unsupported = report(&[], &[(Resource::HostelLogs, ErrorKind::Unsupported)]);
        assert_eq!(failure_message(&unsupported), None);
        let password = report(
            &[],
            &[(Resource::FeeDuesSastra, ErrorKind::InvalidCredentials)],
        );
        assert_eq!(failure_message(&password), None);
    }

    #[test]
    fn wording() {
        let offline = report(&[], &[(Resource::AttendanceSummary, ErrorKind::Network)]);
        assert_eq!(
            failure_message(&offline).as_deref(),
            Some("Couldn't refresh: no internet connection. Showing saved data.")
        );
        let partial = report(
            &[Resource::AttendanceSummary],
            &[
                (Resource::AttendanceLogs, ErrorKind::Parse),
                (Resource::FeeDuesSastra, ErrorKind::PortalDown),
            ],
        );
        assert_eq!(
            failure_message(&partial).as_deref(),
            Some("Some data couldn't refresh: the SASTRA portal isn't responding. Showing saved data.")
        );
    }
}
