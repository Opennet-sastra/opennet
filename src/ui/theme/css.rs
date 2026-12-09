//! Converts tokens and palettes into CSS custom properties.

use std::fmt::Write as _;

use super::metrics::metric_vars;
use super::palette::{Palette, ThemeFamily};
use super::tokens::{Elevation, FontSize, Radius, Space};

/// Tint alpha for tinted backgrounds (Badge, Banner, active tab pill).
const TINT_DARK: f32 = 0.15;
const TINT_LIGHT: f32 = 0.12;

/// Renders one palette as `--c-bg: ..; --c-surface: ..;` declarations.
pub fn palette_vars(p: &Palette) -> String {
    palette_block(p, TINT_DARK)
}

fn palette_block(p: &Palette, tint: f32) -> String {
    let roles = [
        ("bg", p.bg),
        ("surface", p.surface),
        ("surface-alt", p.surface_alt),
        ("primary", p.primary),
        ("on-primary", p.on_primary),
        ("text", p.text),
        ("text-secondary", p.text_secondary),
        ("text-muted", p.text_muted),
        ("border", p.border),
        ("success", p.success),
        ("warning", p.warning),
        ("danger", p.danger),
        ("info", p.info),
        ("scrim", p.scrim),
    ];
    let mut out = String::new();
    for (name, value) in roles {
        let _ = write!(out, "--c-{name}:{value};");
    }
    // Pre-computed translucent tints so no CSS colour functions are needed.
    for (name, value) in [
        ("primary", p.primary),
        ("success", p.success),
        ("warning", p.warning),
        ("danger", p.danger),
        ("info", p.info),
        ("text", p.text),
    ] {
        if let Some(rgba) = tint_of(value, tint) {
            let _ = write!(out, "--c-{name}-tint:{rgba};");
        }
    }
    out
}

/// `#rrggbb` → `rgba(r, g, b, alpha)`; `None` for any other notation.
fn tint_of(hex: &str, alpha: f32) -> Option<String> {
    let h = hex.strip_prefix('#').filter(|h| h.len() == 6)?;
    let channel = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some(format!(
        "rgba({},{},{},{alpha})",
        channel(0)?,
        channel(2)?,
        channel(4)?
    ))
}

/// Renders spacing/radius/font/elevation scales as `--space-*`, `--radius-*`,
/// `--fs-*`, `--shadow-*` declarations (mode-independent).
pub fn token_vars() -> String {
    let mut out = String::new();
    for s in Space::ALL {
        let _ = write!(out, "--space-{}:{}px;", s.key(), s.px());
    }
    for r in Radius::ALL {
        let _ = write!(out, "--radius-{}:{};", r.key(), r.css());
    }
    for f in FontSize::ALL {
        let _ = write!(out, "--fs-{}:{}px;", f.key(), f.px());
    }
    out.push_str(&metric_vars());
    out
}

fn shadow_vars(on: bool) -> String {
    let pick = |e: Elevation| if on { e.css() } else { Elevation::None.css() };
    format!(
        "--shadow-low:{};--shadow-high:{};",
        pick(Elevation::Low),
        pick(Elevation::High)
    )
}

/// Full theme block:
/// `:root { tokens; dark palette }`,
/// `[data-theme="light"] { light palette }`,
/// plus `@media (prefers-color-scheme: light)` applying the light palette to
/// `data-theme="auto"`.
pub fn theme_css() -> String {
    let dark = palette_block(&Palette::dark(), TINT_DARK);
    let light = palette_block(&Palette::light(), TINT_LIGHT);
    let dark_shadows = shadow_vars(false);
    let light_shadows = shadow_vars(true);
    let mut css = format!(
        ":root{{{tokens}{dark}{dark_shadows}color-scheme:dark;}}\
         [data-theme=\"dark\"]{{{dark}{dark_shadows}color-scheme:dark;}}\
         [data-theme=\"light\"]{{{light}{light_shadows}color-scheme:light;}}\
         @media (prefers-color-scheme: light){{[data-theme=\"auto\"]{{{light}{light_shadows}color-scheme:light;}}}}",
        tokens = token_vars(),
    );
    // Other families: same three rules scoped by `data-family` (two attribute
    // selectors outrank the default family's one, so order doesn't matter).
    for family in ThemeFamily::ALL
        .into_iter()
        .filter(|f| *f != ThemeFamily::Sage)
    {
        let f = family.attr();
        let dark = palette_block(&family.dark(), TINT_DARK);
        let light = palette_block(&family.light(), TINT_LIGHT);
        let _ = write!(
            css,
            "[data-family=\"{f}\"][data-theme]{{{dark}{dark_shadows}color-scheme:dark;}}\
             [data-family=\"{f}\"][data-theme=\"light\"]{{{light}{light_shadows}color-scheme:light;}}\
             @media (prefers-color-scheme: light){{[data-family=\"{f}\"][data-theme=\"auto\"]{{{light}{light_shadows}color-scheme:light;}}}}"
        );
    }
    css
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tint_parses_hex() {
        assert_eq!(
            tint_of("#ff0080", 0.5).as_deref(),
            Some("rgba(255,0,128,0.5)")
        );
        assert_eq!(tint_of("rgba(0,0,0,1)", 0.5), None);
    }

    #[test]
    fn theme_css_has_every_mode() {
        let css = theme_css();
        assert!(css.contains("--c-bg:#051F20"));
        assert!(css.contains("[data-theme=\"light\"]"));
        assert!(css.contains("prefers-color-scheme: light"));
        assert!(css.contains("--space-lg:16px"));
        assert!(css.contains("--m-tab-bar-h:60px"));
    }

    #[test]
    fn theme_css_has_the_blue_family() {
        let css = theme_css();
        assert!(css.contains("[data-family=\"blue\"][data-theme=\"light\"]{--c-bg:#F3F8FD"));
        assert!(css.contains("[data-family=\"blue\"][data-theme]{--c-bg:#06141B"));
        assert!(css.contains("[data-family=\"blue\"][data-theme=\"auto\"]"));
    }
}
