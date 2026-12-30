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
    let mut failed = use_signal(|| false);
    let size_class = match size {
        AvatarSize::Sm => "ui-avatar--sm",
        AvatarSize::Md => "ui-avatar--md",
        AvatarSize::Lg => "ui-avatar--lg",
    };
    let tone = tint_tone(&name);
    let shown = src.filter(|s| !s.is_empty() && !failed());
    let text = initials(&name);
    rsx! {
        span {
            class: "ui-avatar {size_class} ui-avatar--{tone}",
            role: "img",
            "aria-label": "{name}",
            if let Some(url) = shown {
                img {
                    class: "ui-avatar__img",
                    src: "{url}",
                    alt: "",
                    onerror: move |_| failed.set(true),
                }
            } else {
                "{text}"
            }
        }
    }
}

/// Up to two uppercase initials from a display name ("Ravi Kumar S" → "RK").
pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .take(2)
        .filter_map(|w| w.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

/// Deterministic tint class for a name (stable across runs).
fn tint_tone(name: &str) -> &'static str {
    const TONES: [&str; 5] = ["primary", "success", "warning", "info", "danger"];
    let sum = name.bytes().fold(0usize, |a, b| {
        a.wrapping_mul(31).wrapping_add(usize::from(b))
    });
    TONES[sum % TONES.len()]
}

pub(crate) const CSS: &str = ".ui-avatar{flex:none;display:inline-flex;align-items:center;justify-content:center;overflow:hidden;border-radius:var(--radius-full);font-weight:700;line-height:1;background:var(--t-bg);color:var(--t-fg)}.ui-avatar--sm{width:32px;height:32px;font:var(--type-micro);font-weight:700;line-height:1}.ui-avatar--md{width:48px;height:48px;font:var(--type-body);font-weight:700;line-height:1}.ui-avatar--lg{width:88px;height:88px;font:var(--type-figure);line-height:1}.ui-avatar__img{width:100%;height:100%;object-fit:cover}.ui-avatar--primary{--t-bg:var(--c-primary-tint);--t-fg:var(--c-accent)}.ui-avatar--success{--t-bg:var(--c-success-tint);--t-fg:var(--c-success)}.ui-avatar--warning{--t-bg:var(--c-warning-tint);--t-fg:var(--c-warning)}.ui-avatar--info{--t-bg:var(--c-info-tint);--t-fg:var(--c-info)}.ui-avatar--danger{--t-bg:var(--c-danger-tint);--t-fg:var(--c-danger)}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_take_two_words() {
        assert_eq!(initials("Ravi Kumar S"), "RK");
        assert_eq!(initials("  asha "), "A");
        assert_eq!(initials(""), "");
    }
}
