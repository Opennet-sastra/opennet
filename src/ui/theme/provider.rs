//! Theme context: holds the user's chosen mode and exposes a toggle.
//! There is exactly ONE theme context in the app.

use dioxus::prelude::*;

/// User-selectable appearance. Exactly three modes; no other variants,
/// accent presets or special editions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    /// Follows the OS light/dark setting (live, via `prefers-color-scheme`).
    #[default]
    Auto,
    Light,
    Dark,
}

impl ThemeMode {
    /// All modes in picker order.
    pub const ALL: [ThemeMode; 3] = [Self::Light, Self::Dark, Self::Auto];
    /// Picker label: "Light" / "Dark" / "Auto".
    pub const fn label(self) -> &'static str {
        todo!()
    }
    /// Value written to the root `data-theme` attribute ("light"/"dark"/"auto").
    pub const fn attr(self) -> &'static str {
        todo!()
    }
    /// Next mode for a single toggle button (Auto → Light → Dark → Auto).
    pub const fn next(self) -> Self {
        todo!()
    }
}

/// Copyable handle returned by `use_theme`.
#[derive(Clone, Copy, PartialEq)]
pub struct ThemeHandle {
    /// Active mode; read it to render a settings selector.
    pub mode: Signal<ThemeMode>,
}

impl ThemeHandle {
    /// Sets the mode and persists it (see `prefs`).
    pub fn set(&mut self, mode: ThemeMode) {
        todo!()
    }
    /// Cycles to `ThemeMode::next` and persists.
    pub fn toggle(&mut self) {
        todo!()
    }
}

/// Loads the saved mode synchronously before first paint (no flash of the
/// wrong theme), provides `ThemeHandle` via context, and renders a root `div`
/// with `data-theme` set from the mode around `children`.
#[component]
pub fn ThemeProvider(children: Element) -> Element {
    todo!()
}

/// Returns the theme handle. Panics if called outside `ThemeProvider`.
pub fn use_theme() -> ThemeHandle {
    todo!()
}
