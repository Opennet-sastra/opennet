//! Theme: semantic colour palettes (light/dark), layout tokens, CSS-variable
//! emission, and the provider/hook that holds the active mode.
//!
//! Colours are exposed to the webview as CSS custom properties (`--c-*`), so a
//! mode switch only flips a `data-theme` attribute on the root element; no
//! component re-renders to recolour.

pub mod css;
pub mod metrics;
pub mod palette;
pub mod prefs;
pub mod provider;
pub mod tokens;

pub use palette::{Palette, ThemeFamily, Tone};
pub use provider::{use_theme, ThemeHandle, ThemeMode, ThemeProvider};
pub use tokens::{Elevation, FontSize, FontWeight, Radius, Space};
