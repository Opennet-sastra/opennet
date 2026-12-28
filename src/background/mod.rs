//! Work that runs while the app is closed (Android only): hostel roll-call
//! reminders, the end-of-day attendance summary, exam reminders, class alerts
//! and campus presence for the friends map.
//!
//! Android owns the timing (alarms, the campus geofence, location updates; see
//! `android/MainActivity.kt`), Rust owns the decisions. The app sends the
//! schedule through the `OpennetAndroid` bridge ([`prefs::push_schedule`]);
//! when an alarm or a location update fires, Android runs a job in a separate
//! `:bg` process and calls into Rust through JNI (`android` module), which
//! syncs what it needs with sastrakit and answers with the notifications to
//! show ([`notice::Notice`]).
//!
//! - [`prefs`]: the user's choices and the schedule derived from them.
//! - [`rollcall`], [`daily`], [`exam_alerts`], [`class_alerts`], [`campus`]: pure decisions,
//!   unit-tested.
//! - [`jobs`]: the IO around them (sastrakit sync, Supabase presence).
//! - `preview` (desktop): `cargo run -- --bg ...` runs a job against your
//!   desktop account and prints what the phone would show.

pub mod campus;
pub mod campus_health;
pub mod class_alerts;
pub mod daily;
pub mod exam_alerts;
pub mod jobs;
pub mod notice;
pub mod prefs;
pub mod rollcall;
#[cfg(any(target_os = "android", test))]
mod widgets;

#[cfg(target_os = "android")]
mod android;
#[cfg(not(target_os = "android"))]
pub mod preview;

/// Marker file: Settings → Developer tools turned on sample widget data.
const WIDGET_SAMPLES_FILE: &str = "dev-widget-samples";

/// Home-screen widgets show made-up data (`widgets::sample`). Never in the
/// official app, even if it was switched on in a dev build.
pub fn widget_samples_enabled() -> bool {
    crate::core::channel::DEVELOPER_TOOLS
        && crate::ui::theme::prefs::data_dir().is_some_and(|d| d.join(WIDGET_SAMPLES_FILE).exists())
}

/// Turns sample widget data on or off and redraws the widgets.
pub fn set_widget_samples_enabled(on: bool) {
    let Some(dir) = crate::ui::theme::prefs::data_dir() else {
        return;
    };
    let path = dir.join(WIDGET_SAMPLES_FILE);
    let result = if on {
        std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, b"1"))
    } else if path.exists() {
        std::fs::remove_file(&path)
    } else {
        Ok(())
    };
    if let Err(e) = result {
        log::warn!("widgets: could not save the sample data switch: {e}");
    }
    refresh_widgets(false);
}

/// Request a fresh local read. An account change also clears all visible
/// widget rows before any queued read can finish.
pub fn refresh_widgets(clear: bool) {
    // Widgets show the real accounts, never the demo.
    if cfg!(target_os = "android") && !crate::core::demo::active() {
        dioxus::prelude::document::eval(&format!(
            "window.OpennetAndroid?.refreshWidgets?.({clear})"
        ));
    }
}
