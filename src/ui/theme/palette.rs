//! Semantic colour roles. Features reference roles (via `Tone` or CSS vars),
//! never raw hex values.

/// One complete set of colour roles for a mode. Values are CSS colour strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// App background behind all content.
    pub bg: &'static str,
    /// Card / sheet / tab-bar surface.
    pub surface: &'static str,
    /// Raised or pressed surface (hover, selected row, input fill).
    pub surface_alt: &'static str,
    /// Brand accent for active tab, primary buttons, highlights.
    pub primary: &'static str,
    /// Foreground on top of `primary` (computed for contrast, not guessed).
    pub on_primary: &'static str,
    /// Main text.
    pub text: &'static str,
    /// Secondary text (subtitles, labels).
    pub text_secondary: &'static str,
    /// Muted text (hints, disabled, timestamps).
    pub text_muted: &'static str,
    /// Hairline borders and dividers.
    pub border: &'static str,
    /// Status colours.
    pub success: &'static str,
    pub warning: &'static str,
    pub danger: &'static str,
    pub info: &'static str,
    /// Translucent scrim behind sheets/dialogs.
    pub scrim: &'static str,
}

impl Palette {
    /// Light-mode palette.
    pub const fn light() -> Self {
        todo!()
    }

    /// Dark-mode palette (default; matches the reference's dark-first look).
    pub const fn dark() -> Self {
        todo!()
    }
}

/// Semantic tone used by Text, Badge, Banner, ProgressBar, StatTile, Toast.
/// Maps 1:1 to a palette role so features never pick colours themselves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Neutral,
    Primary,
    Success,
    Warning,
    Danger,
    Info,
}

impl Tone {
    /// CSS variable reference for this tone's colour, e.g. `var(--c-success)`.
    pub const fn var(self) -> &'static str {
        todo!()
    }

    /// Class suffix used by primitives, e.g. `"success"` → `ui-badge--success`.
    pub const fn class(self) -> &'static str {
        todo!()
    }
}
