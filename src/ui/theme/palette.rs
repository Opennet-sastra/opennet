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
        Self {
            bg: "#f3f4f9",
            surface: "#fdfdff",
            surface_alt: "#e9ebf3",
            primary: "#0f7a66",
            on_primary: "#f4fffc",
            text: "#161a2e",
            text_secondary: "#4d5370",
            text_muted: "#80869f",
            border: "#dfe2ec",
            success: "#15803d",
            warning: "#a35a06",
            danger: "#c92a2a",
            info: "#2459d6",
            scrim: "rgba(14, 17, 36, 0.45)",
        }
    }

    /// Dark-mode palette (default): deep navy with a mint accent, the
    /// SASTRAnet look.
    pub const fn dark() -> Self {
        Self {
            bg: "#191a2f",
            surface: "#20243d",
            surface_alt: "#2a2f4e",
            primary: "#93e8d3",
            on_primary: "#0d2a24",
            text: "#f3f4fa",
            text_secondary: "#a6abc6",
            text_muted: "#7177a0",
            border: "#2f3456",
            success: "#4ade9b",
            warning: "#fcd34d",
            danger: "#f87171",
            info: "#7db4ff",
            scrim: "rgba(6, 7, 18, 0.62)",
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
