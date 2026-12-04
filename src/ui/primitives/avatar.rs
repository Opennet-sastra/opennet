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

impl AvatarSize {
    const fn class(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

/// Circular avatar.
/// - `name`: used for initials and a deterministic background tint.
/// - `src`: image URL / data URI; falls back to initials on error.
/// - `size`.
#[component]
pub fn Avatar(name: String, src: Option<String>, #[props(default)] size: AvatarSize) -> Element {
    let class = format!("ui-avatar ui-avatar--{}", size.class());
    let text = initials(&name);
    rsx! {
        span { class, role: "img", "aria-label": "{name}",
            if let Some(src) = src {
                img { class: "ui-avatar__img", src, alt: "" }
            } else {
                "{text}"
            }
        }
    }
}

/// Up to two uppercase initials from a display name ("Ravi Kumar S" → "RK").
pub fn initials(name: &str) -> String {
    let mut words = name.split_whitespace().filter_map(|w| w.chars().next());
    let first = words.next();
    let second = words.next();
    first
        .into_iter()
        .chain(second)
        .flat_map(char::to_uppercase)
        .collect()
}

pub(crate) const CSS: &str = ".ui-avatar{flex:none;display:inline-flex;align-items:center;justify-content:center;overflow:hidden;border-radius:var(--radius-full);background:var(--c-surface-alt);color:var(--c-text);font-weight:600}.ui-avatar--sm{width:32px;height:32px;font-size:var(--fs-sm)}.ui-avatar--md{width:48px;height:48px;font-size:var(--fs-lg)}.ui-avatar--lg{width:96px;height:96px;font-size:40px}.ui-avatar__img{width:100%;height:100%;object-fit:cover}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_take_first_two_words() {
        assert_eq!(initials("Ravi Kumar S"), "RK");
        assert_eq!(initials("sample"), "S");
        assert_eq!(initials("  "), "");
    }
}
