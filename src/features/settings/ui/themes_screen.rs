//! The Themes screen body: the theme in force with an Options button, then
//! every theme as a tile. A tap applies and saves it at once, so the app itself
//! is the preview. Everything that is not a theme choice (following the phone,
//! motion, sounds, app icon, typeface) sits in the Options sheet.

use dioxus::prelude::*;

use super::super::theme_choice::{follow_line, has_effects, with_follow, with_theme};
use super::theme_picker::{use_system_dark, ThemePicker};
use crate::ui::layout::use_toast;
use crate::ui::primitives::{
    Button, ButtonVariant, Card, Chip, IconName, ListRow, Section, Sheet, Switch,
};
use crate::ui::theme::{palette, use_theme, Appearance, Font, ThemeMode, Tone};

/// Error text for a failed save.
pub fn save_error(e: &std::io::Error) -> String {
    format!("Couldn't save the theme: {e}. Your previous choice is still in use.")
}

/// The whole Themes screen content.
#[component]
pub fn ThemeGallery() -> Element {
    let mut theme = use_theme();
    let toast = use_toast();
    let system_dark = use_system_dark();
    let mut options = use_signal(|| false);
    let saved: Appearance = (theme.appearance)();
    let mut save = move |next: Appearance| {
        if let Err(e) = theme.apply(next) {
            log::warn!("theme: could not save appearance: {e}");
            toast.show(save_error(&e), Tone::Danger);
        }
    };
    rsx! {
        ThemeBrowser {
            selected: saved.resolved_id(system_dark()),
            onoptions: move |()| options.set(true),
            onpick: move |id: &'static str| {
                let now = *theme.appearance.peek();
                if let Some(next) = with_theme(&now, id, *system_dark.peek()) {
                    save(next);
                }
            },
        }
        Sheet {
            open: options(),
            on_close: move |()| options.set(false),
            title: "Theme options",
            ThemeOptions {
                saved,
                icon_switch: cfg!(target_os = "android"),
                onfollow: move |on| {
                    let now = *theme.appearance.peek();
                    save(with_follow(&now, on, *system_dark.peek()));
                },
                onchange: save,
            }
        }
    }
}

/// The theme in force, then the tabs and tiles: purely presentational, so the
/// UI gallery can render it with fixed data.
#[component]
pub fn ThemeBrowser(
    selected: &'static str,
    onpick: EventHandler<&'static str>,
    onoptions: EventHandler<()>,
) -> Element {
    let (name, mood) = palette::find(selected).map_or(("", ""), |e| (e.name, e.mood));
    rsx! {
        style { "{CSS}" }
        div { class: "ui-themes",
            div { class: "ui-themes__now",
                div { class: "ui-themes__text", "aria-live": "polite",
                    h2 { class: "ui-themes__title", "{name}" }
                    p { class: "ui-themes__mood", "{mood}" }
                }
                Button {
                    label: "Options",
                    icon: IconName::Settings,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| onoptions.call(()),
                }
            }
            ThemePicker { selected, onpick }
        }
    }
}

/// What is not a theme choice. Each control saves at once.
/// - `icon_switch`: offer the launcher icon (Android).
/// - `onfollow`: "Match phone" was switched; `onchange`: anything else.
#[component]
pub fn ThemeOptions(
    saved: Appearance,
    icon_switch: bool,
    onfollow: EventHandler<bool>,
    onchange: EventHandler<Appearance>,
) -> Element {
    rsx! {
        div { class: "ui-themes ui-themes--options",
            Card { padded: false,
                ListRow {
                    title: "Match phone",
                    subtitle: follow_line(saved.light, saved.dark),
                    trailing: rsx! {
                        Switch {
                            checked: saved.mode == ThemeMode::Auto,
                            label: "Match the phone's light and dark setting",
                            onchange: move |on| onfollow.call(on),
                        }
                    },
                }
                if has_effects(&saved) {
                    ListRow {
                        title: "Motion",
                        subtitle: "Effects where you tap and behind the title",
                        trailing: rsx! {
                            Switch {
                                checked: saved.motion,
                                label: "Theme motion",
                                onchange: move |motion| onchange.call(Appearance { motion, ..saved }),
                            }
                        },
                    }
                    ListRow {
                        title: "Sounds",
                        subtitle: "A short sound when you tap",
                        trailing: rsx! {
                            Switch {
                                checked: saved.sound,
                                label: "Theme sounds",
                                onchange: move |sound| onchange.call(Appearance { sound, ..saved }),
                            }
                        },
                    }
                }
                if icon_switch {
                    ListRow {
                        title: "App icon matches theme",
                        subtitle: "Changes when you leave the app. On some phones you have to put it back on the home screen.",
                        trailing: rsx! {
                            Switch {
                                checked: saved.icon,
                                label: "App icon matches theme",
                                onchange: move |icon| onchange.call(Appearance { icon, ..saved }),
                            }
                        },
                    }
                }
            }
            Section { title: "Typeface",
                div { class: "ui-themes__fonts", role: "group", "aria-label": "Typeface",
                    // `InterPlex` is Inter under an old preference id: one chip.
                    for font in Font::ALL.into_iter().filter(|f| *f != Font::InterPlex) {
                        Chip {
                            key: "{font.attr()}",
                            label: font.label().to_owned(),
                            selected: saved.font == font
                                || (font == Font::Inter && saved.font == Font::InterPlex),
                            onclick: move |_| onchange.call(Appearance { font, ..saved }),
                        }
                    }
                }
            }
        }
    }
}

/// Screen layout. The tiles bring their own (see `theme_picker`).
pub(crate) const CSS: &str = "\
.ui-themes{display:flex;flex-direction:column;gap:var(--space-lg);padding-bottom:var(--space-md)}\
.ui-themes--options{gap:var(--space-md)}\
.ui-themes__now{display:flex;flex-wrap:wrap;align-items:center;gap:var(--space-sm) var(--space-md)}\
.ui-themes__text{flex:1 1 150px;display:flex;flex-direction:column;gap:var(--space-xs);min-width:0}\
.ui-themes__title{margin:0;font:var(--type-title);color:var(--c-text)}\
.ui-themes__mood{margin:0;font:var(--type-caption);line-height:1.35;color:var(--c-text-secondary)}\
.ui-themes__fonts{display:flex;flex-wrap:wrap;gap:var(--space-sm)}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_uses_variables_only() {
        assert!(!CSS.contains('#'), "no colour literals");
        assert!(!CSS.contains("rgb"), "no colour literals");
        assert_eq!(CSS.matches('{').count(), CSS.matches('}').count());
    }

    #[test]
    fn save_error_names_the_reason_and_the_kept_choice() {
        let text = save_error(&std::io::Error::other("disk full"));
        assert!(text.contains("disk full"));
        assert!(text.contains("previous choice"));
    }
}
