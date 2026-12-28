//! Demo mode's switch. While it is on, the app's data folder is a separate
//! throwaway folder (`ui::theme::prefs::data_dir`) and no request can leave
//! the device (`core::supabase::http`, `core::sync_worker::sync`). What fills
//! that folder is in `features::demo`.

use std::path::PathBuf;

/// The demo's data folder; `None`: demo mode is off.
#[cfg(not(test))]
static DIR: std::sync::RwLock<Option<PathBuf>> = std::sync::RwLock::new(None);

#[cfg(not(test))]
pub fn dir() -> Option<PathBuf> {
    DIR.read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

/// Turns demo mode on (with its folder) or off.
#[cfg(not(test))]
pub fn set(dir: Option<PathBuf>) {
    *DIR.write()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = dir;
}

// Tests run side by side in one process: each thread has its own switch, so a
// demo test can't move another test's data folder.
#[cfg(test)]
thread_local! {
    static DIR: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub fn dir() -> Option<PathBuf> {
    DIR.with(|d| d.borrow().clone())
}

#[cfg(test)]
pub fn set(dir: Option<PathBuf>) {
    DIR.with(|d| *d.borrow_mut() = dir);
}

/// Whether the app shows the demo.
pub fn active() -> bool {
    dir().is_some()
}
