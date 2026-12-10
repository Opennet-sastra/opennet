//! Persists the theme mode to a small file in the app data dir.
//! Missing from sastrakit: its `Storage` is in-memory only, so UI preferences
//! are stored here with a plain file read/write.

use std::path::PathBuf;

use super::palette::ThemeFamily;
use super::provider::ThemeMode;

const FILE: &str = "theme-mode";
const FAMILY_FILE: &str = "theme-family";

/// Per-app writable directory.
/// - Android: the app's internal files dir, `/data/data/<package>/files`
///   (the package name is the process name in `/proc/self/cmdline`, minus a
///   `:bg` style process suffix).
/// - Desktop: `$XDG_CONFIG_HOME/opennet`, `~/.config/opennet` or
///   `%APPDATA%\opennet`.
pub(crate) fn data_dir() -> Option<PathBuf> {
    if cfg!(target_os = "android") {
        let cmdline = std::fs::read("/proc/self/cmdline").ok()?;
        let package = cmdline.split(|b| *b == 0).next()?;
        let package = std::str::from_utf8(package).ok()?.trim();
        // Background jobs run in "<package>:bg"; the data folder is the app's.
        let package = package.split(':').next().unwrap_or(package);
        return (!package.is_empty()).then(|| PathBuf::from(format!("/data/data/{package}/files")));
    }
    let env_dir = |k: &str| {
        std::env::var_os(k)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    env_dir("XDG_CONFIG_HOME")
        .or_else(|| env_dir("APPDATA"))
        .or_else(|| env_dir("HOME").map(|h| h.join(".config")))
        .map(|base| base.join("opennet"))
}

fn parse(text: &str) -> ThemeMode {
    ThemeMode::ALL
        .into_iter()
        .find(|m| m.attr() == text.trim())
        .unwrap_or_default()
}

/// Reads the saved mode; returns `ThemeMode::Auto` when absent/corrupt.
pub fn load_mode() -> ThemeMode {
    data_dir()
        .and_then(|d| std::fs::read_to_string(d.join(FILE)).ok())
        .map(|t| parse(&t))
        .unwrap_or_default()
}

/// Writes the mode. Errors are logged, never surfaced to the UI.
pub fn save_mode(mode: ThemeMode) {
    let Some(dir) = data_dir() else {
        log::warn!("theme: no data dir; mode not saved");
        return;
    };
    let result =
        std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(dir.join(FILE), mode.attr()));
    if let Err(e) = result {
        log::warn!("theme: could not save mode: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_round_trips_and_defaults() {
        for m in ThemeMode::ALL {
            assert_eq!(parse(m.attr()), m);
        }
        assert_eq!(parse("light\n"), ThemeMode::Light);
        assert_eq!(parse("garbage"), ThemeMode::Auto);
    }
}

/// Reads the saved colour family; `Sage` when absent/corrupt.
pub fn load_family() -> ThemeFamily {
    data_dir()
        .and_then(|d| std::fs::read_to_string(d.join(FAMILY_FILE)).ok())
        .and_then(|t| ThemeFamily::ALL.into_iter().find(|f| f.attr() == t.trim()))
        .unwrap_or_default()
}

/// Writes the colour family. Errors are logged, never surfaced to the UI.
pub fn save_family(family: ThemeFamily) {
    let Some(dir) = data_dir() else {
        log::warn!("theme: no data dir; family not saved");
        return;
    };
    let result = std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(dir.join(FAMILY_FILE), family.attr()));
    if let Err(e) = result {
        log::warn!("theme: could not save family: {e}");
    }
}
