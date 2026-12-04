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
    /// Light-mode palette: Sage (handoff `UI/UI-HANDOFF.md`).
    pub const fn light() -> Self {
        Self {
            bg: "#E3EED4",
            surface: "#F8FBF2",
            surface_alt: "#D3E1CC",
            primary: "#375534",
            on_primary: "#F8FBF2",
            text: "#0F2A1D",
            text_secondary: "#375534",
            text_muted: "#4A6650",
            border: "#AEC3B0",
            success: "#146C35",
            warning: "#875000",
            danger: "#B42323",
            info: "#1F4FC0",
            scrim: "rgba(15, 42, 29, 0.45)",
        }
    }

    /// Blue light (handoff palette table, blue-light column).
    pub const fn blue_light() -> Self {
        Self {
            bg: "#F3F8FD",
            surface: "#FFFFFF",
            surface_alt: "#E4EEF8",
            primary: "#355982",
            on_primary: "#FFFFFF",
            text: "#223A5E",
            text_secondary: "#355982",
            text_muted: "#506887",
            border: "#D0E1F2",
            success: "#146C35",
            warning: "#875000",
            danger: "#B42323",
            info: "#1F4FC0",
            scrim: "rgba(34, 58, 94, 0.45)",
        }
    }

    /// Blue dark (handoff palette table, blue-dark column).
    pub const fn blue_dark() -> Self {
        Self {
            bg: "#06141B",
            surface: "#11212D",
            surface_alt: "#253745",
            primary: "#CCD0CF",
            on_primary: "#06141B",
            text: "#E8ECEB",
            text_secondary: "#B6C1C3",
            text_muted: "#9BA8AB",
            border: "#253745",
            success: "#4ADE9B",
            warning: "#FCD34D",
            danger: "#FF8A8A",
            info: "#7DB4FF",
            scrim: "rgba(2, 8, 12, 0.62)",
        }
    }

    /// Dark-mode palette (default): Sage dark.
    pub const fn dark() -> Self {
        Self {
            bg: "#051F20",
            surface: "#0B2B26",
            surface_alt: "#163832",
            primary: "#8EB69B",
            on_primary: "#051F20",
            text: "#DAF1DE",
            text_secondary: "#A9CBB3",
            text_muted: "#86A892",
            border: "#235347",
            success: "#4ADE9B",
            warning: "#FCD34D",
            danger: "#FF8A8A",
            info: "#7DB4FF",
            scrim: "rgba(2, 12, 12, 0.62)",
        }
    }
}

/// Colour family. Each has a light and a dark palette (handoff palette table).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeFamily {
    /// Green (the default family).
    #[default]
    Sage,
    Blue,
}

impl ThemeFamily {
    /// All families in picker order.
    pub const ALL: [ThemeFamily; 2] = [Self::Sage, Self::Blue];
    pub const fn label(self) -> &'static str {
        match self {
            Self::Sage => "Sage",
            Self::Blue => "Blue",
        }
    }
    /// Value of the root `data-family` attribute (and the saved pref).
    pub const fn attr(self) -> &'static str {
        match self {
            Self::Sage => "sage",
            Self::Blue => "blue",
        }
    }
    pub const fn light(self) -> Palette {
        match self {
            Self::Sage => Palette::light(),
            Self::Blue => Palette::blue_light(),
        }
    }
    pub const fn dark(self) -> Palette {
        match self {
            Self::Sage => Palette::dark(),
            Self::Blue => Palette::blue_dark(),
        }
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
        match self {
            Self::Neutral => "var(--c-text)",
            Self::Primary => "var(--c-primary)",
            Self::Success => "var(--c-success)",
            Self::Warning => "var(--c-warning)",
            Self::Danger => "var(--c-danger)",
            Self::Info => "var(--c-info)",
        }
    }

    /// Class suffix used by primitives, e.g. `"success"` → `ui-badge--success`.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Primary => "primary",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Info => "info",
        }
    }
}
