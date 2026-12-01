//! Converts tokens and palettes into CSS custom properties.

use super::palette::Palette;

/// Renders one palette as `--c-bg: ..; --c-surface: ..;` declarations.
pub fn palette_vars(p: &Palette) -> String {
    todo!()
}

/// Renders spacing/radius/font/elevation scales as `--space-*`, `--radius-*`,
/// `--fs-*`, `--shadow-*` declarations (mode-independent).
pub fn token_vars() -> String {
    todo!()
}

/// Full theme block:
/// `:root { tokens; dark palette }`,
/// `:root[data-theme="light"] { light palette }`,
/// plus `@media (prefers-color-scheme: light)` applying the light palette to
/// `data-theme="auto"`.
pub fn theme_css() -> String {
    todo!()
}
