//! The Themes screen body: a live preview, category chips, a horizontal rail
//! of themes, the selected theme's name, mood and typeface, the mode and
//! typeface controls, and Apply. Everything edits a local `Draft`; only Apply
//! saves (once, through `ThemeHandle::apply`), so leaving keeps the old theme.

use std::time::Duration;

use dioxus::prelude::*;

use super::super::theme_draft::{effective_font, groups, rail, scheme_for, step, Draft};
use super::theme_preview::{self, ThemePreview};
use crate::ui::layout::use_toast;
use crate::ui::primitives::{Banner, Button, Chip, Icon, IconName, Section};
use crate::ui::theme::{use_theme, Appearance, Font, Scheme, ThemeMode, Tone};
use crate::ui::ThemeModePicker;

/// Whether the OS is in dark mode, asked of the webview; dark when it cannot
/// answer (the app's own default look).
pub async fn system_prefers_dark() -> bool {
    let mut eval =
        document::eval("dioxus.send(window.matchMedia('(prefers-color-scheme: dark)').matches)");
    tokio::time::timeout(Duration::from_secs(1), eval.recv::<bool>())
        .await
        .ok()
        .and_then(Result::ok)
        .unwrap_or(true)
}

/// Error text for a failed save, shown where the person is looking.
pub fn save_error(e: &std::io::Error) -> String {
    format!("Couldn't save the theme: {e}. Your previous choice is still in use.")
}

/// DOM id of a theme's card in the rail.
fn card_dom_id(id: &str) -> String {
    format!("ui-themes-card-{id}")
}

/// Script that scrolls the element `dom_id` into view horizontally (smooth
/// unless the person prefers reduced motion), optionally focusing it first.
fn reveal_script(dom_id: &str, inline: &str, smooth: bool, focus: bool) -> String {
    format!(
        "(()=>{{const e=document.getElementById('{dom_id}');if(!e)return;\
         {focus}const r=!{smooth}||matchMedia('(prefers-reduced-motion: reduce)').matches;\
         e.scrollIntoView({{behavior:r?'auto':'smooth',inline:'{inline}',block:'nearest'}});}})()",
        focus = if focus {
            "e.focus({preventScroll:true});"
        } else {
            ""
        },
    )
}

fn reveal(id: &str, inline: &str, smooth: bool, focus: bool) {
    // Fire and forget: a missing element or a failed eval only skips scrolling.
    let _ = document::eval(&reveal_script(&card_dom_id(id), inline, smooth, focus));
}

/// The whole Themes screen content. Starts from what is saved and keeps the
/// browsed scheme in step with the mode.
#[component]
pub fn ThemeGallery() -> Element {
    let mut theme = use_theme();
    let toast = use_toast();
    let saved: Appearance = (theme.appearance)();
    let mut draft = use_signal(|| Draft::new(&saved, scheme_for(saved.mode, true) == Scheme::Dark));
    let mut error = use_signal(|| None::<String>);

    // Browse the scheme the mode shows: now, and whenever the mode changes.
    use_effect(move || {
        let mode = (theme.appearance)().mode;
        spawn(async move {
            let dark = match mode {
                ThemeMode::Auto => system_prefers_dark().await,
                ThemeMode::Dark => true,
                ThemeMode::Light => false,
            };
            draft.write().browse(scheme_for(mode, dark));
        });
    });
    // Bring the selected card into view on open and when the rail's scheme
    // changes (not on every pick, which would make the rail jump under a tap).
    let browsed = use_memo(move || draft().scheme());
    use_effect(move || {
        let _ = browsed();
        reveal(draft.peek().browsed_id(), "center", false, false);
    });

    let current = draft();
    let selected = current.browsed_id();
    let changed = current.is_changed(&saved);
    let message = error();
    let apply = move |_| {
        let saved = *theme.appearance.peek();
        let next = draft.peek().build(&saved);
        match theme.apply(next) {
            Ok(()) => {
                error.set(None);
                toast.show("Theme applied", Tone::Success);
            }
            Err(e) => {
                log::warn!("theme: could not save appearance: {e}");
                error.set(Some(save_error(&e)));
            }
        }
    };
    // In view while there is something to apply; otherwise it waits at the end
    // of the page instead of covering the controls.
    let sticky = changed || message.is_some();
    rsx! {
        style { "{theme_preview::CSS}" }
        style { "{CSS}" }
        div { class: "ui-themes",
            ThemeBrowser {
                scheme: current.scheme(),
                selected,
                font: current.font(),
                onpick: move |id: &'static str| {
                    error.set(None);
                    draft.write().pick(id);
                },
                onkey: move |delta: isize| {
                    let d = *draft.peek();
                    if let Some(id) = step(d.scheme(), d.browsed_id(), delta) {
                        error.set(None);
                        draft.write().pick(id);
                        reveal(id, "nearest", true, true);
                    }
                },
            }
            Section { title: "Light or dark",
                ThemeModePicker {
                    on_error: move |e: String| {
                        toast.show(format!("Couldn't save the mode: {e}"), Tone::Danger);
                    },
                }
            }
            Section { title: "Typeface",
                div {
                    class: "ui-themes__chips",
                    role: "group",
                    "aria-label": "Typeface",
                    for font in Font::ALL {
                        Chip {
                            key: "{font.attr()}",
                            label: font.label().to_owned(),
                            selected: current.font() == font,
                            onclick: move |_| {
                                error.set(None);
                                draft.write().set_font(font);
                            },
                        }
                    }
                }
            }
            div { class: if sticky { "ui-themes__apply ui-themes__apply--on" } else { "ui-themes__apply" },
                if let Some(text) = message {
                    Banner {
                        tone: Tone::Danger,
                        message: text,
                        on_close: move |()| error.set(None),
                    }
                }
                Button {
                    label: "Apply theme",
                    full_width: true,
                    disabled: !changed,
                    onclick: apply,
                }
            }
        }
    }
}

/// Preview, category chips, rail and text for one browsed theme: purely
/// presentational, so the UI gallery can render it with fixed data.
/// - `onpick`: a card was tapped. `onkey`: arrow key, `-1` or `1`.
#[component]
pub fn ThemeBrowser(
    scheme: Scheme,
    selected: &'static str,
    font: Font,
    onpick: EventHandler<&'static str>,
    onkey: EventHandler<isize>,
) -> Element {
    let entry = rail(scheme)
        .into_iter()
        .find(|e| e.id == selected)
        .unwrap_or_else(|| crate::ui::theme::palette::resolve(selected, scheme));
    let shown_font = effective_font(entry, font);
    let scheme_label = if scheme == Scheme::Light {
        "light"
    } else {
        "dark"
    };
    rsx! {
        ThemePreview { id: entry.id, name: entry.name, font }
        div {
            class: "ui-themes__chips",
            role: "group",
            "aria-label": "Theme categories",
            for (category , entries) in groups(scheme) {
                Chip {
                    key: "{category.label()}",
                    label: category.label().to_owned(),
                    selected: entries.iter().any(|e| e.id == selected),
                    onclick: move |_| reveal(entries[0].id, "start", true, false),
                }
            }
        }
        div {
            class: "ui-themes__rail",
            role: "radiogroup",
            "aria-label": "Themes ({scheme_label})",
            onkeydown: move |e| {
                let delta = match e.key() {
                    Key::ArrowLeft => -1,
                    Key::ArrowRight => 1,
                    _ => return,
                };
                e.prevent_default();
                onkey.call(delta);
            },
            for card in rail(scheme) {
                ThemeCard { key: "{card.id}", id: card.id, name: card.name, on: card.id == selected, onpick }
            }
        }
        div { class: "ui-themes__text", "aria-live": "polite",
            h2 { class: "ui-themes__name", "{entry.name}" }
            p { class: "ui-themes__mood", "{entry.mood}" }
            p { class: "ui-themes__font", "Typeface: {shown_font.label()}" }
        }
    }
}

/// One rail card. The card itself is painted in its own theme scope; the
/// selection ring and check badge sit on the wrapper, outside that scope, so
/// they use the app's current primary.
#[component]
fn ThemeCard(
    id: &'static str,
    name: &'static str,
    on: bool,
    onpick: EventHandler<&'static str>,
) -> Element {
    rsx! {
        div { class: if on { "ui-themes__slot ui-themes__slot--on" } else { "ui-themes__slot" },
            button {
                id: "{card_dom_id(id)}",
                r#type: "button",
                role: "radio",
                tabindex: if on { "0" } else { "-1" },
                "aria-checked": if on { "true" } else { "false" },
                "aria-label": "{name}",
                class: "ui-theme-preview ui-themes__card",
                "data-pv": id,
                onclick: move |_| onpick.call(id),
                span { class: "ui-themes__swatches", "aria-hidden": "true",
                    span { class: "ui-themes__sw ui-themes__sw--primary" }
                    span { class: "ui-themes__sw ui-themes__sw--accent" }
                }
                span { class: "ui-themes__card-name", "aria-hidden": "true", "{name}" }
            }
            if on {
                span { class: "ui-themes__badge", "aria-hidden": "true",
                    Icon { name: IconName::Check, size: 12 }
                }
            }
        }
    }
}

/// Screen layout. Colours are variables: the app's outside the cards, a
/// card's own theme inside it. Sizes are fixed so nothing shifts on a pick.
pub(crate) const CSS: &str = "\
.ui-themes{display:flex;flex-direction:column;gap:var(--space-md);padding-bottom:var(--space-md)}\
.ui-themes__chips{display:flex;gap:var(--space-sm);overflow-x:auto;scrollbar-width:none;margin:0 calc(-1*var(--space-lg));padding:var(--space-sm) var(--space-lg)}\
.ui-themes__chips::-webkit-scrollbar{display:none}\
.ui-themes__rail{display:flex;gap:var(--space-sm);overflow-x:auto;scroll-snap-type:x mandatory;scrollbar-width:none;margin:0 calc(-1*var(--space-lg));padding:var(--space-sm) var(--space-lg);scroll-padding-inline:var(--space-lg)}\
.ui-themes__rail::-webkit-scrollbar{display:none}\
.ui-themes__slot{position:relative;flex:none;width:116px;height:96px;border-radius:var(--radius-md);scroll-snap-align:start;container-type:inline-size}\
.ui-themes__slot--on{outline:2px solid var(--c-primary);outline-offset:3px}\
.ui-themes__card{display:flex;flex-direction:column;justify-content:space-between;align-items:flex-start;width:100%;height:100%;min-height:44px;padding:var(--space-sm);border-radius:var(--radius-md);border:1px solid var(--c-border);background:var(--c-surface);color:var(--c-text);text-align:start;overflow:hidden}\
.ui-themes__card:focus-visible{outline:2px solid var(--c-text);outline-offset:-4px}\
.ui-themes__swatches{display:flex;gap:var(--space-xs)}\
.ui-themes__sw{width:24px;height:24px;border-radius:var(--radius-full);border:1px solid var(--c-border)}\
.ui-themes__sw--primary{background:var(--c-primary)}\
.ui-themes__sw--accent{background:var(--c-info)}\
.ui-themes__card-name{max-width:100%;display:-webkit-box;-webkit-box-orient:vertical;-webkit-line-clamp:2;overflow:hidden;overflow-wrap:break-word;font-family:var(--theme-heading,Urbanist),system-ui,sans-serif;font-size:min(var(--fs-sm),9cqw);font-weight:700;line-height:1.15}\
.ui-themes__badge{position:absolute;top:-6px;right:-6px;display:flex;align-items:center;justify-content:center;width:20px;height:20px;border-radius:var(--radius-full);background:var(--c-primary);color:var(--c-on-primary);pointer-events:none}\
.ui-themes__text{min-height:84px;display:flex;flex-direction:column;gap:var(--space-xs)}\
.ui-themes__name{margin:0;font-size:var(--fs-lg);font-weight:700;line-height:1.25;color:var(--c-text)}\
.ui-themes__mood{margin:0;font-size:var(--fs-md,16px);color:var(--c-text);line-height:1.35;min-height:1.35em}\
.ui-themes__font{margin:0;font-size:var(--fs-sm);color:var(--c-text-secondary)}\
.ui-themes__apply--on{position:sticky;bottom:0;z-index:1}\
.ui-themes__apply{display:flex;flex-direction:column;gap:var(--space-sm);margin:0 calc(-1*var(--space-lg));padding:var(--space-md) var(--space-lg) var(--space-sm);background:linear-gradient(to bottom,transparent,var(--c-bg) 24%)}\
@media (prefers-reduced-motion:no-preference){.ui-themes__slot--on{transition:outline-color 160ms ease}}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_uses_variables_only() {
        for css in [CSS, theme_preview::CSS] {
            assert!(!css.contains('#'), "no colour literals");
            assert!(!css.contains("rgb"), "no colour literals");
            assert!(!css.contains("fixed"), "the app root owns fixed");
            assert_eq!(css.matches('{').count(), css.matches('}').count());
        }
    }

    #[test]
    fn rail_snaps_and_hides_its_scrollbar() {
        for needed in [
            "scroll-snap-type:x mandatory",
            "scroll-snap-align:start",
            "scrollbar-width:none",
            "prefers-reduced-motion",
        ] {
            assert!(
                CSS.contains(needed) || theme_preview::CSS.contains(needed),
                "{needed}"
            );
        }
    }

    #[test]
    fn preview_transitions_only_without_reduced_motion() {
        let css = theme_preview::CSS;
        let at = css.find("transition:").expect("has a transition");
        assert!(css[..at].ends_with("{") || css[..at].contains("no-preference"));
        assert!(css.contains("@media (prefers-reduced-motion:no-preference)"));
    }

    #[test]
    fn reveal_script_targets_the_card_and_honours_reduced_motion() {
        let js = reveal_script(&card_dom_id("midas-dark"), "start", true, true);
        assert!(js.contains("ui-themes-card-midas-dark"));
        assert!(js.contains("prefers-reduced-motion"));
        assert!(js.contains("focus({preventScroll:true})"));
        assert!(!reveal_script("x", "start", true, false).contains("focus("));
    }

    #[test]
    fn save_error_names_the_reason_and_the_kept_choice() {
        let text = save_error(&std::io::Error::other("disk full"));
        assert!(text.contains("disk full"));
        assert!(text.contains("previous choice"));
    }
}
