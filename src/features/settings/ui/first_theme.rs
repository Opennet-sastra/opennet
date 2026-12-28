//! First-run pop-up: pick a look before signing in. It opens once, on a new
//! install; any way of closing it keeps the theme in force.

use std::time::Duration;

use dioxus::prelude::*;

use super::super::theme_choice::{with_default, with_fixed_theme, FIRST_PICKS};
use super::theme_picker::{use_system_dark, ThemeGrid, ThemePicker, ThemeTile};
use super::themes_screen::save_error;
use crate::ui::primitives::{Banner, Button, ButtonVariant, Sheet};
use crate::ui::theme::palette::{self, CATALOG};
use crate::ui::theme::{prefs, use_theme, Tone};

/// Lets the welcome screen's entrance play first.
const DELAY: Duration = Duration::from_millis(900);

/// The pop-up itself. Every tap applies the theme, so the screen behind it
/// shows the choice.
#[component]
pub fn FirstTheme() -> Element {
    let mut theme = use_theme();
    let system_dark = use_system_dark();
    let mut open = use_signal(|| false);
    let mut all = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    use_future(move || async move {
        if prefs::never_saved() {
            tokio::time::sleep(DELAY).await;
            open.set(true);
        }
    });
    let saved = (theme.appearance)();
    let mut close = move || {
        theme.keep();
        open.set(false);
    };
    rsx! {
        Sheet {
            open: open(),
            on_close: move |()| close(),
            title: "Pick your theme",
            footer: rsx! {
                Button {
                    label: "Continue",
                    full_width: true,
                    onclick: move |_| close(),
                }
            },
            FirstThemeBody {
                selected: saved.resolved_id(system_dark()),
                default_id: with_default(&saved).resolved_id(system_dark()),
                all: all(),
                error: error(),
                onall: move |()| all.set(true),
                onpick: move |id: &'static str| {
                    let now = *theme.appearance.peek();
                    let next = if id == with_default(&now).resolved_id(*system_dark.peek()) {
                        Some(with_default(&now))
                    } else {
                        with_fixed_theme(&now, id)
                    };
                    if let Some(next) = next {
                        error.set(theme.apply(next).err().map(|e| save_error(&e)));
                    }
                },
            }
        }
    }
}

/// What the pop-up shows: six tiles, or every theme after "See all".
/// Presentational, so the UI gallery can render it.
/// - `default_id`: the default theme's id for the phone's setting.
#[component]
pub fn FirstThemeBody(
    selected: &'static str,
    default_id: &'static str,
    all: bool,
    error: Option<String>,
    onall: EventHandler<()>,
    onpick: EventHandler<&'static str>,
) -> Element {
    rsx! {
        div { class: "ui-stack ui-first-theme",
            style { "{CSS}" }
            p { class: "ui-first-theme__hint", "Tap one to try it. You can change it any time in More." }
            if let Some(message) = error {
                Banner { tone: Tone::Danger, message }
            }
            if all {
                ThemePicker { selected, onpick }
            } else {
                ThemeGrid { label: "Themes",
                    ThemeTile { id: default_id, name: "Default", on: selected == default_id, onpick }
                    for entry in FIRST_PICKS.iter().filter_map(|id| palette::find(id)) {
                        ThemeTile {
                            key: "{entry.id}",
                            id: entry.id,
                            name: entry.name,
                            on: entry.id == selected,
                            onpick,
                        }
                    }
                }
                Button {
                    label: "See all {CATALOG.len()} themes",
                    variant: ButtonVariant::Ghost,
                    full_width: true,
                    onclick: move |_| onall.call(()),
                }
            }
        }
    }
}

pub(crate) const CSS: &str = "\
.ui-first-theme{display:flex;flex-direction:column;gap:var(--space-lg)}\
.ui-first-theme__hint{color:var(--c-text-secondary);font-size:var(--fs-md)}";
