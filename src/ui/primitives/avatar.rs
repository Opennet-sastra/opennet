//! User/person avatar with initials fallback.

use dioxus::prelude::*;

/// Avatar diameter preset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarSize {
    /// 32px — list rows.
    Sm,
    /// 48px — headers.
    #[default]
    Md,
    /// 88px — profile hero.
    Lg,
}

/// Circular avatar.
/// - `name`: used for initials and a deterministic background tint.
/// - `src`: image URL / data URI; falls back to initials on error.
/// - `size`.
#[component]
pub fn Avatar(name: String, src: Option<String>, #[props(default)] size: AvatarSize) -> Element {
    todo!()
}

/// Up to two uppercase initials from a display name ("Ravi Kumar S" → "RK").
pub fn initials(name: &str) -> String {
    todo!()
}

pub(crate) const CSS: &str = "";
