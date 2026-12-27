//! The Themes screen body, top to bottom: a live preview, one row of category
//! tabs, the theme's name and mood, its tab's swatches, then the options
//! (follow the phone, typeface) and Apply. There is no separate light/dark
//! choice: a theme is one or the other, so picking it settles that.
//! The motion and sound switches of a special theme save at once; the rest edits
//! a local `Draft` that only Apply saves (once, through `ThemeHandle::apply`),
//! so leaving keeps the old theme.

use std::time::Duration;

use dioxus::prelude::*;

use super::super::theme_draft::{follow_line, has_effects, step, tab_of, tabs, Draft};
use super::theme_preview::{self, ThemePreview};
use crate::ui::layout::use_toast;
use crate::ui::primitives::{Banner, Button, Card, Chip, Icon, IconName, ListRow, Section, Switch};
use crate::ui::theme::{
    palette, theme_face, use_theme, Appearance, Category, Font, ThemeMode, Tone,
};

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

/// DOM id of a theme's swatch.
fn swatch_dom_id(id: &str) -> String {
    format!("ui-themes-swatch-{id}")
}

/// DOM id of a category's tab.
fn tab_dom_id(category: Category) -> String {
    format!("ui-themes-tab-{}", category.label())
}

/// Script that scrolls the element `dom_id` into view sideways (smoothly
/// unless the person prefers reduced motion).
fn reveal_script(dom_id: &str) -> String {
    format!(
        "(()=>{{const e=document.getElementById('{dom_id}');if(!e)return;\
         const r=matchMedia('(prefers-reduced-motion: reduce)').matches;\
         e.scrollIntoView({{behavior:r?'auto':'smooth',inline:'center',block:'nearest'}});}})()"
    )
}

/// Script that moves focus to `dom_id` (arrow keys between swatches).
fn focus_script(dom_id: &str) -> String {
    format!("document.getElementById('{dom_id}')?.focus()")
}

/// The whole Themes screen content. Starts from what is saved.
#[component]
pub fn ThemeGallery() -> Element {
    let mut theme = use_theme();
    let toast = use_toast();
    let saved: Appearance = (theme.appearance)();
    let mut draft = use_signal(|| Draft::new(&saved, true));
    let mut error = use_signal(|| None::<String>);

    use_future(move || async move {
        let dark = system_prefers_dark().await;
        draft.write().set_system(dark);
    });
    // The tab row scrolls on narrow phones: keep the open tab in view.
    let tab = use_memo(move || tab_of(draft().browsed_id()));
    use_effect(move || {
        // Fire and forget: a missing element only skips scrolling.
        let _ = document::eval(&reveal_script(&tab_dom_id(tab())));
    });

    let current = draft();
    let changed = current.is_changed(&saved);
    let message = error();
    let mut switch = move |next: Appearance| {
        if let Err(e) = theme.apply(next) {
            toast.show(format!("Couldn't save: {e}"), Tone::Danger);
        }
    };
    let apply = move |_| {
        let next = draft.peek().build(&theme.appearance.peek());
        match theme.apply(next) {
            Ok(()) => {
                draft.write().applied();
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
                selected: current.browsed_id(),
                font: current.font(),
                onopen: move |category| {
                    error.set(None);
                    draft.write().open(category, &theme.appearance.peek());
                },
                onpick: move |id: &'static str| {
                    error.set(None);
                    draft.write().pick(id);
                },
                onkey: move |delta: isize| {
                    let id = step(draft.peek().browsed_id(), delta);
                    if let Some(id) = id {
                        error.set(None);
                        draft.write().pick(id);
                        let _ = document::eval(&focus_script(&swatch_dom_id(id)));
                    }
                },
            }
            ThemeOptions {
                follow: current.mode() == ThemeMode::Auto,
                light: current.light(),
                dark: current.dark(),
                font: current.font(),
                onfollow: move |on| {
                    error.set(None);
                    draft.write().set_follow(on);
                },
                onfont: move |font| {
                    error.set(None);
                    draft.write().set_font(font);
                },
            }
            if has_effects(&saved) {
                Card { padded: false,
                    ListRow {
                        title: "Theme motion",
                        subtitle: "Effects where you tap and behind the title",
                        trailing: rsx! {
                            Switch {
                                checked: saved.motion,
                                label: "Theme motion",
                                onchange: move |motion| switch(Appearance { motion, ..saved }),
                            }
                        },
                    }
                    ListRow {
                        title: "Theme sounds",
                        subtitle: "Plays a short sound when you tap",
                        trailing: rsx! {
                            Switch {
                                checked: saved.sound,
                                label: "Theme sounds",
                                onchange: move |sound| switch(Appearance { sound, ..saved }),
                            }
                        },
                    }
                }
            }
            if cfg!(target_os = "android") {
                Card { padded: false,
                    ListRow {
                        title: "App icon matches theme",
                        subtitle: "Changes when you leave the app. On some phones you have to put it back on the home screen.",
                        trailing: rsx! {
                            Switch {
                                checked: saved.icon,
                                label: "App icon matches theme",
                                onchange: move |icon| switch(Appearance { icon, ..saved }),
                            }
                        },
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
                    label: if changed { "Apply theme" } else { "Current theme" },
                    full_width: true,
                    disabled: !changed,
                    onclick: apply,
                }
            }
        }
    }
}

/// Preview, category tabs, the theme's name and its tab's swatches: purely
/// presentational, so the UI gallery can render it with fixed data.
/// - `onopen`: a tab was tapped. `onpick`: a swatch was tapped.
/// - `onkey`: arrow key among the swatches, `-1` or `1`.
#[component]
pub fn ThemeBrowser(
    selected: &'static str,
    font: Font,
    onopen: EventHandler<Category>,
    onpick: EventHandler<&'static str>,
    onkey: EventHandler<isize>,
) -> Element {
    let open = tab_of(selected);
    let (name, mood) = palette::find(selected).map_or(("", ""), |e| (e.name, e.mood));
    let tabs = tabs();
    let entries = tabs
        .iter()
        .find(|(category, _)| *category == open)
        .map(|(_, entries)| entries.clone())
        .unwrap_or_default();
    // A legacy theme has no swatch, so the first one takes the Tab key.
    let focusable = entries
        .iter()
        .find(|e| e.id == selected)
        .or(entries.first())
        .map(|e| e.id);
    rsx! {
        ThemePreview { id: selected, name, font }
        div { class: "ui-themes__chips", role: "group", "aria-label": "Theme categories",
            for (category , _) in tabs {
                div {
                    key: "{category.label()}",
                    id: "{tab_dom_id(category)}",
                    class: "ui-themes__tabslot",
                    Chip {
                        label: category.label().to_owned(),
                        selected: category == open,
                        onclick: move |_| {
                            if category != open {
                                onopen.call(category);
                            }
                        },
                    }
                }
            }
        }
        div { class: "ui-themes__text", "aria-live": "polite",
            h2 { class: "ui-themes__name", "{name}" }
            p { class: "ui-themes__mood", "{mood}" }
        }
        div {
            class: "ui-themes__grid",
            role: "radiogroup",
            "aria-label": "{open.label()} themes",
            onkeydown: move |e| {
                let delta = match e.key() {
                    Key::ArrowLeft | Key::ArrowUp => -1,
                    Key::ArrowRight | Key::ArrowDown => 1,
                    _ => return,
                };
                e.prevent_default();
                onkey.call(delta);
            },
            for entry in entries {
                ThemeSwatch {
                    key: "{entry.id}",
                    id: entry.id,
                    name: entry.name,
                    on: entry.id == selected,
                    focusable: focusable == Some(entry.id),
                    onpick,
                }
            }
        }
    }
}

/// One round swatch: the theme's face when it has one, else its background
/// with its accent in the middle. The
/// circle is painted in its own theme scope; the selection ring and check sit
/// on the wrapper, outside that scope, so they use the app's own colours.
#[component]
fn ThemeSwatch(
    id: &'static str,
    name: &'static str,
    on: bool,
    focusable: bool,
    onpick: EventHandler<&'static str>,
) -> Element {
    rsx! {
        div { class: if on { "ui-themes__slot ui-themes__slot--on" } else { "ui-themes__slot" },
            button {
                id: "{swatch_dom_id(id)}",
                r#type: "button",
                role: "radio",
                tabindex: if focusable { "0" } else { "-1" },
                "aria-checked": if on { "true" } else { "false" },
                "aria-label": "{name}",
                class: "ui-theme-preview ui-themes__swatch",
                "data-pv": id,
                onclick: move |_| onpick.call(id),
                if let Some(src) = theme_face(id) {
                    img { class: "ui-themes__face", src, alt: "", draggable: false }
                } else {
                    span { class: "ui-themes__dot", "aria-hidden": "true" }
                }
            }
            if on {
                span { class: "ui-themes__badge", "aria-hidden": "true",
                    Icon { name: IconName::Check, size: 12 }
                }
            }
        }
    }
}

/// What is not a theme choice: following the phone, and the typeface.
/// - `light`, `dark`: the theme ids each side would show.
#[component]
pub fn ThemeOptions(
    follow: bool,
    light: &'static str,
    dark: &'static str,
    font: Font,
    onfollow: EventHandler<bool>,
    onfont: EventHandler<Font>,
) -> Element {
    rsx! {
        Card { padded: false,
            ListRow {
                title: "Match phone",
                subtitle: follow_line(light, dark),
                trailing: rsx! {
                    Switch {
                        checked: follow,
                        label: "Match the phone's light and dark setting",
                        onchange: move |on| onfollow.call(on),
                    }
                },
            }
        }
        Section { title: "Typeface",
            div { class: "ui-themes__chips", role: "group", "aria-label": "Typeface",
                for choice in Font::ALL {
                    Chip {
                        key: "{choice.attr()}",
                        label: choice.label().to_owned(),
                        selected: font == choice,
                        onclick: move |_| onfont.call(choice),
                    }
                }
            }
        }
    }
}

/// Screen layout. Colours are variables: the app's around the swatches, a
/// theme's own inside its swatch. Nothing shifts on a pick within a tab.
pub(crate) const CSS: &str = "\
.ui-themes{display:flex;flex-direction:column;gap:var(--space-md);padding-bottom:var(--space-md)}\
.ui-themes__chips{display:flex;gap:var(--space-sm);overflow-x:auto;scrollbar-width:none;margin:0 calc(-1*var(--space-lg));padding:var(--space-sm) var(--space-lg)}\
.ui-themes__chips::-webkit-scrollbar{display:none}\
.ui-themes__tabslot{flex:none;display:flex}\
.ui-themes__tabslot:first-child{margin-inline-start:auto}\
.ui-themes__tabslot:last-child{margin-inline-end:auto}\
.ui-themes__text{display:flex;flex-direction:column;gap:var(--space-xs);text-align:center}\
.ui-themes__name{margin:0;font-size:var(--fs-title);font-weight:700;line-height:1.25;color:var(--c-text)}\
.ui-themes__mood{margin:0;font-size:var(--fs-sm);line-height:1.35;color:var(--c-text-secondary)}\
.ui-themes__grid{display:flex;flex-wrap:wrap;justify-content:center;gap:var(--space-md);width:100%;max-width:calc(5*52px + 4*var(--space-md));margin:0 auto;padding:var(--space-xs) 0 var(--space-sm)}\
.ui-themes__slot{position:relative;flex:none;width:52px;height:52px;border-radius:var(--radius-full)}\
.ui-themes__slot--on{outline:2px solid var(--c-accent);outline-offset:3px}\
.ui-themes__swatch{display:flex;align-items:center;justify-content:center;width:100%;height:100%;padding:0;border-radius:var(--radius-full);border:1px solid var(--c-border)}\
.ui-themes__swatch:focus-visible{outline:2px solid var(--c-text);outline-offset:-4px}\
.ui-themes__dot{width:24px;height:24px;border-radius:var(--radius-full);background:var(--c-primary)}\
.ui-themes__face{display:block;width:100%;height:100%;border-radius:inherit;object-fit:cover}\
.ui-themes__badge{position:absolute;top:-6px;right:-6px;display:flex;align-items:center;justify-content:center;width:20px;height:20px;border-radius:var(--radius-full);background:var(--c-primary);color:var(--c-on-primary);pointer-events:none}\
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
    fn preview_transitions_only_without_reduced_motion() {
        let css = theme_preview::CSS;
        let at = css.find("transition:").expect("has a transition");
        assert!(css[..at].ends_with("{") || css[..at].contains("no-preference"));
        assert!(css.contains("@media (prefers-reduced-motion:no-preference)"));
    }

    #[test]
    fn scripts_target_their_element_and_honour_reduced_motion() {
        let js = reveal_script(&tab_dom_id(Category::Light));
        assert!(js.contains("ui-themes-tab-Light"));
        assert!(js.contains("prefers-reduced-motion"));
        assert!(focus_script(&swatch_dom_id("midas-dark")).contains("ui-themes-swatch-midas-dark"));
    }

    #[test]
    fn save_error_names_the_reason_and_the_kept_choice() {
        let text = save_error(&std::io::Error::other("disk full"));
        assert!(text.contains("disk full"));
        assert!(text.contains("previous choice"));
    }
}
