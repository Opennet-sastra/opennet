//! Demo mode: the whole app on made-up data, with no portal login, no Google
//! sign-in and no request to any server. "Try the demo" on the sign-in
//! screens starts it; "Exit demo" in the bar at the top ends it.
//!
//! - **Separate data.** The demo lives in its own folder,
//!   `<app data>/demo/<id>/`: a sastrakit database plus the same small files
//!   the app normally keeps. `core::demo` points `data_dir()` there while the
//!   demo runs, so real accounts and settings are neither read nor written.
//! - **No network.** sastrakit gets a transport that always fails, the shared
//!   HTTP client can't resolve any host, and each service answers from the
//!   demo's data before it would build a request.
//! - **Gone afterwards.** Leaving deletes the folder. The demo is never
//!   resumed: a folder left by a killed app is deleted at the next start.
//!
//! Entering and leaving bump [`GENERATION`], which keys the whole component
//! tree (`ui::layout::AppRoot`), so every context is built again from the
//! folder now in force.

mod kit;
pub mod review;
mod seed;
pub mod server;
mod ui;

use std::path::{Path, PathBuf};

use dioxus::prelude::*;

pub use crate::core::demo::active;
pub use kit::{open_kit, PlainVault};
pub use seed::{friend_timetable, session, MY_SPOT};
pub(crate) use ui::CSS;
pub use ui::{DemoBar, TryDemo};

use crate::ui::theme::prefs;

/// Folder in the app's data folder that holds the demo's.
const FOLDER: &str = "demo";

/// Shown where the demo has nothing to offer.
pub const NOT_IN_DEMO: &str = "This isn't part of the demo.";

/// Changes whenever the demo starts or ends.
pub static GENERATION: GlobalSignal<u32> = Signal::global(|| 0);

/// Fills a new demo folder and switches the app to it.
pub fn enter() -> Result<(), String> {
    if active() {
        return Ok(());
    }
    let real = prefs::data_dir().ok_or("The app has no writable data folder on this device.")?;
    // The theme just picked carries over.
    let look = prefs::load();
    create(&real, &look)?;
    forget_shared();
    reload_shared();
    *GENERATION.write() += 1;
    Ok(())
}

/// Switches back to the real data and deletes the demo's. The caller has
/// already let go of the demo's database (`AuthState::leave_demo`).
pub fn leave() {
    let Some(dir) = crate::core::demo::dir() else {
        return;
    };
    forget_shared();
    crate::core::demo::set(None);
    reload_shared();
    *GENERATION.write() += 1;
    // The screens let go of the database when they unmount, right after this.
    // Windows can't delete it before then, so this tries for a while.
    std::thread::spawn(move || delete(&dir));
}

/// Deletes what a demo that was never left has kept. Called at app start.
pub fn clean_up() {
    if let Some(real) = prefs::data_dir() {
        let _ = std::fs::remove_dir_all(real.join(FOLDER));
    }
}

/// Makes the folder and fills it; on failure nothing is left behind and the
/// demo stays off.
fn create(real: &Path, look: &prefs::Appearance) -> Result<PathBuf, String> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = real.join(FOLDER).join(format!("{nanos:x}"));
    std::fs::create_dir_all(&dir).map_err(|e| format!("Couldn't start the demo: {e}"))?;
    crate::core::demo::set(Some(dir.clone()));
    server::reset();
    let filled = prefs::save(look)
        .map_err(|e| e.to_string())
        .and_then(|()| seed::fill(chrono::Local::now().naive_local()));
    if let Err(e) = filled {
        crate::core::demo::set(None);
        delete(&dir);
        return Err(format!("Couldn't start the demo: {e}"));
    }
    Ok(dir)
}

/// Deletes one demo folder, trying for about ten seconds.
fn delete(dir: &Path) {
    for _ in 0..40 {
        match std::fs::remove_dir_all(dir) {
            Ok(()) => break,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(250)),
        }
    }
    if dir.exists() {
        log::warn!("demo: its folder is still in use; the next start deletes it");
    } else if let Some(parent) = dir.parent() {
        // Only when empty.
        let _ = std::fs::remove_dir(parent);
    }
}

/// Clears what the process remembers from the server. Always while the demo
/// is on: this may save, and must not touch the real files.
fn forget_shared() {
    crate::features::campus_map::presence_server::clear_caches();
    crate::features::faculty::service::forget();
    *crate::features::campus_map::SHOW_FRIEND.write() = None;
    *crate::features::friends::ui::OPEN_FRIEND.write() = None;
}

/// Reads again what is kept in memory from the data folder now in force.
fn reload_shared() {
    crate::features::friends::identity::reload();
    crate::features::friends::support::reload();
    crate::background::prefs::reload();
    crate::features::friends::switch::reload();
}

#[cfg(test)]
mod tests;
