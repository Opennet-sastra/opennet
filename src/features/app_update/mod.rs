//! In-app update check: once a day the app asks GitHub for the official repo's newest release and,
//! when it is newer than this build, shows a banner on Home. "Update" opens the
//! APK download; Android's installer replaces the app in place because every
//! release is signed with the same key.
//!
//! Layering: `logic` (pure) <- `service` (prefs file, GitHub) <- this module
//! (context + components).

pub mod logic;
pub mod service;

use dioxus::prelude::*;

use crate::ui::layout::use_toast;
use crate::ui::primitives::{Banner, IconName, ListRow};
use crate::ui::theme::Tone;
use logic::{check_due, offer, UpdateInfo};
use service::UpdatePrefs;

/// Release list of the repo this build updates from (`core::channel`);
/// `None` in a dev build with no public releases repo.
pub fn releases_api() -> Option<String> {
    crate::core::channel::update_repo()
        .map(|repo| format!("https://api.github.com/repos/{repo}/releases?per_page=10"))
}

/// Release asset name that never changes, so one link always downloads the
/// newest APK (`release.yml` uploads it next to the versioned file). The old
/// name, `opennet-android-arm64.apk`, now serves the "opennet moved" app for
/// the old package id and must never be picked here.
pub const STABLE_APK_NAME: &str = "opennet-arm64.apk";

/// Permanent "download the latest app" link (shared with friends).
pub const LATEST_APK_URL: &str =
    "https://github.com/Opennet-sastra/opennet/releases/latest/download/opennet-arm64.apk";

/// The app's Google Play page (docs/google-play.md).
pub const PLAY_URL: &str =
    "https://play.google.com/store/apps/details?id=io.github.opennet_sastra.opennet";

/// The app's Microsoft Store page (docs/microsoft-store.md).
const MICROSOFT_STORE_URL: &str = "https://apps.microsoft.com/detail/9MV67H69PP6L";

/// Where this build sends friends for the Android app.
pub const SHARE_URL: &str = if crate::core::channel::PLAY {
    PLAY_URL
} else {
    LATEST_APK_URL
};

/// When stable versions come out (shown in About and Settings).
pub const RELEASE_MONTHS: &str =
    "New versions come out four times a year: in December, April, July and September.";

/// This build's version.
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

/// Update context, provided once by `AppRoot`.
#[derive(Clone, Copy)]
pub struct UpdateState {
    prefs: Signal<UpdatePrefs>,
    checking: Signal<bool>,
}

impl UpdateState {
    /// The update to offer, if any (newer than this build, not dismissed).
    pub fn available(&self) -> Option<UpdateInfo> {
        let prefs = self.prefs.read();
        offer(prefs.latest.as_ref(), CURRENT, prefs.dismissed.as_deref()).cloned()
    }

    pub fn checking(&self) -> bool {
        *self.checking.read()
    }

    fn update(&self, change: impl FnOnce(&mut UpdatePrefs)) {
        let mut prefs = self.prefs;
        change(&mut prefs.write());
        service::save(&prefs.peek());
    }

    /// Hides the banner for this version ("Later").
    pub fn dismiss(&self, version: &str) {
        let version = version.to_string();
        self.update(|p| p.dismissed = Some(version));
    }

    /// Shows the banner again for the offered version (manual check).
    pub fn undismiss(&self) {
        self.update(|p| p.dismissed = None);
    }

    /// The newest known release newer than this build, dismissed or not.
    pub fn known_update(&self) -> Option<UpdateInfo> {
        let prefs = self.prefs.read();
        offer(prefs.latest.as_ref(), CURRENT, None).cloned()
    }

    /// Runs a check now. Returns the newest release seen, or an error message.
    pub async fn check_now(self) -> Result<Option<UpdateInfo>, String> {
        let mut checking = self.checking;
        if *checking.peek() {
            return Ok(self.prefs.peek().latest.clone());
        }
        checking.set(true);
        let result = service::fetch_latest().await;
        checking.set(false);
        let latest = result?;
        let stored = latest.clone();
        self.update(|p| {
            p.last_check = Some(service::now_unix());
            p.latest = stored;
        });
        Ok(latest)
    }
}

/// Opens a URL in the browser / download manager.
fn open(url: &str) -> bool {
    match webbrowser::open(url) {
        Ok(()) => true,
        Err(e) => {
            log::warn!("update: cannot open {url}: {e}");
            false
        }
    }
}

/// Provides the context and runs the daily check in the background when due.
pub fn use_update_provider() -> UpdateState {
    let state = use_context_provider(|| UpdateState {
        prefs: Signal::new(service::load()),
        checking: Signal::new(false),
    });
    use_hook(move || {
        let prefs = state.prefs.peek().clone();
        if crate::core::demo::active() {
            return;
        }
        if releases_api().is_some() && check_due(prefs.last_check, service::now_unix()) {
            spawn(async move {
                if let Err(e) = state.check_now().await {
                    log::info!("update: daily check failed: {e}");
                }
            });
        }
    });
    state
}

pub fn use_updates() -> UpdateState {
    use_context::<UpdateState>()
}

/// Home banner: "opennet 0.1.5 is available" with Update and close (Later).
#[component]
pub fn UpdateBanner() -> Element {
    let state = use_updates();
    let toast = use_toast();
    let Some(update) = state.available() else {
        return rsx! {};
    };
    let url = update.download_url.clone();
    let version = update.version.clone();
    rsx! {
        Banner {
            tone: Tone::Info,
            message: format!("opennet {} is available. You have {CURRENT}.", update.version),
            action_label: "Update",
            on_action: move |()| {
                if !open(&url) {
                    toast.show("Couldn't open the download", Tone::Danger);
                }
            },
            on_close: move |()| state.dismiss(&version),
        }
    }
}

/// Value text of the "Check for updates" row.
fn row_value(checking: bool, update: Option<&str>, current: &str) -> String {
    match (checking, update) {
        (true, _) => "Checking…".to_string(),
        (false, Some(v)) => format!("Update to v{v}"),
        (false, None) => format!("v{current}"),
    }
}

/// The same row in a store build. Only the store may update the app, so it
/// opens the store's page, which offers the update if there is one.
#[component]
pub fn StoreUpdatesRow() -> Element {
    let toast = use_toast();
    let (store, url) = if crate::core::channel::PLAY {
        ("Google Play", PLAY_URL)
    } else {
        ("Microsoft Store", MICROSOFT_STORE_URL)
    };
    let suffix = crate::core::channel::version_suffix();
    rsx! {
        ListRow {
            title: "Check for updates",
            subtitle: format!("Opens {store}"),
            leading: IconName::Refresh,
            value: format!("v{CURRENT}{suffix}"),
            onclick: move |_| {
                if !open(url) {
                    toast.show(format!("Couldn't open {store}"), Tone::Danger);
                }
            },
        }
    }
}

/// More → App row: "Check for updates" with this version on the right.
/// When a newer release is known it reads "Update to vX" and downloads it.
#[component]
pub fn CheckForUpdatesRow() -> Element {
    let state = use_updates();
    let toast = use_toast();
    let checking = state.checking();
    let known = state.known_update();
    let suffix = crate::core::channel::version_suffix();
    let current = format!("{CURRENT}{suffix}");
    let value = row_value(
        checking,
        known.as_ref().map(|u| u.version.as_str()),
        &current,
    );
    rsx! {
        ListRow {
            title: "Check for updates",
            leading: IconName::Refresh,
            value,
            disabled: checking,
            onclick: move |_| {
                if state.checking() {
                    return;
                }
                if let Some(u) = state.known_update() {
                    if !open(&u.download_url) {
                        toast.show("Couldn't open the download", Tone::Danger);
                    }
                    return;
                }
                spawn(async move {
                    match state.check_now().await {
                        Ok(Some(u)) if logic::is_newer(&u.version, CURRENT) => {
                            state.undismiss();
                            toast.show(format!("Version {} is available", u.version), Tone::Info);
                        }
                        Ok(_) => toast.show("You're up to date", Tone::Success),
                        Err(e) => toast.show(e, Tone::Danger),
                    }
                });
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::row_value;

    #[test]
    fn row_value_shows_checking_update_or_version() {
        assert_eq!(row_value(true, Some("1.5.0"), "1.4.0"), "Checking…");
        assert_eq!(row_value(false, Some("1.5.0"), "1.4.0"), "Update to v1.5.0");
        assert_eq!(row_value(false, None, "1.4.0"), "v1.4.0");
    }
}
