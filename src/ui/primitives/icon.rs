//! Inline-SVG icon set. One closed enum, one stroke style — no mixing of
//! multiple icon families.

use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// Every icon the app uses. Add variants here; never inline ad-hoc SVG in features.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconName {
    Home,
    Clock,
    Chart,
    Calendar,
    Map,
    Grid,
    Back,
    Close,
    ChevronRight,
    Settings,
    Refresh,
    Offline,
    Alert,
    Check,
    Info,
    User,
    Book,
    Search,
}

impl IconName {
    /// SVG path data (24×24 viewBox, 2px stroke, round caps).
    pub const fn path(self) -> &'static str {
        todo!()
    }
}

/// Renders an icon.
/// - `name`: which icon.
/// - `size`: px edge length (default 20).
/// - `tone`: colour role; `Neutral` inherits `currentColor`.
/// - `label`: accessible label; `None` marks it decorative (`aria-hidden`).
#[component]
pub fn Icon(
    name: IconName,
    #[props(default = 20)] size: u16,
    #[props(default)] tone: Tone,
    label: Option<String>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
