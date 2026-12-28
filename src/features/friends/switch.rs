//! The "Friends and live map" switch, as the screens see it. The setting
//! itself lives in `background::prefs` (`friends_live`, which the background
//! job and the network layer also read); this is the reactive copy the UI
//! follows, and the one way to change it.

use dioxus::prelude::*;

use crate::background::prefs;

/// What the screens follow. On by default.
static FRIENDS_LIVE: GlobalSignal<bool> = Signal::global(prefs::friends_live);

/// Whether "Friends and live map" is on (reactive).
pub fn is_on() -> bool {
    FRIENDS_LIVE()
}

/// Turns the switch on or off from anywhere: saves it, hands Android the new
/// schedule (off: no campus geofence, so no sharing notification) and, on,
/// asks again for the location sharing needs, if the user had sharing on.
/// The sharing choice itself is never changed.
pub fn set(on: bool, signed_in: bool) -> Result<(), String> {
    let mut next = prefs::load();
    next.friends_live = on;
    prefs::save(next)?;
    *FRIENDS_LIVE.write() = on;
    prefs::request_permissions(next);
    prefs::push_schedule(next, signed_in);
    Ok(())
}

/// Keeps the signal in step when the switch was saved elsewhere (the
/// Notifications screen saves all its prefs at once).
pub fn follow(on: bool) {
    if *FRIENDS_LIVE.peek() != on {
        *FRIENDS_LIVE.write() = on;
    }
}

/// Reads the setting again (the demo starts or ends).
pub(crate) fn reload() {
    *FRIENDS_LIVE.write() = prefs::friends_live();
}
