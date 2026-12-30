//! Theme tiles, shared by the Themes screen and the first-run pop-up: a small
//! picture of each theme with its name, one tap to use it.

use std::time::Duration;

use dioxus::prelude::*;

use super::super::theme_choice::ThemeTab;
use crate::ui::primitives::{Icon, IconName, TabItem, Tabs, TabsVariant};
use crate::ui::theme::{theme_face, theme_thumb};

/// Whether the OS is in dark mode, asked of the webview; dark when it cannot
/// answer (the app's own default look).
async fn system_prefers_dark() -> bool {
    let mut eval =
        document::eval("dioxus.send(window.matchMedia('(prefers-color-scheme: dark)').matches)");
    tokio::time::timeout(Duration::from_secs(1), eval.recv::<bool>())
        .await
        .ok()
        .and_then(Result::ok)
        .unwrap_or(true)
}

/// The phone's light or dark setting; dark until it is known.
pub fn use_system_dark() -> Signal<bool> {
    let mut dark = use_signal(|| true);
    use_future(move || async move {
        if !system_prefers_dark().await {
            dark.set(false);
        }
    });
    dark
}

/// Every theme: three tabs and the open one's tiles. It starts on the tab of
/// the theme in force.
/// - `selected`: id of the theme in force.
/// - `onpick`: a tile was tapped.
#[component]
pub fn ThemePicker(selected: &'static str, onpick: EventHandler<&'static str>) -> Element {
    let mut opened = use_signal(|| None::<ThemeTab>);
    let tab = opened().unwrap_or_else(|| ThemeTab::of(selected));
    let items = ThemeTab::ALL
        .iter()
        .map(|t| TabItem {
            key: t.label().to_owned(),
            label: t.label().to_owned(),
        })
        .collect::<Vec<_>>();
    rsx! {
        Tabs {
            items,
            selected: tab.label().to_owned(),
            variant: TabsVariant::Pill,
            equal_width: true,
            onchange: move |key: String| {
                opened.set(ThemeTab::ALL.into_iter().find(|t| t.label() == key));
            },
        }
        ThemeGrid { label: "{tab.label()} themes",
            for entry in tab.themes() {
                ThemeTile {
                    key: "{entry.id}",
                    id: entry.id,
                    name: entry.name,
                    on: entry.id == selected,
                    onpick,
                }
            }
        }
    }
}

/// Lays out `ThemeTile`s: three in a row on a phone, more where there is room.
#[component]
pub fn ThemeGrid(label: String, children: Element) -> Element {
    rsx! {
        style { "{CSS}" }
        div { class: "ui-themes__grid", role: "group", "aria-label": label, {children} }
    }
}

/// One theme: its scene (or colours) with a card drawn on it, and its name.
/// The scene is painted in the theme's own scope; the name, ring and check sit
/// outside it and use the app's colours.
#[component]
pub fn ThemeTile(
    id: &'static str,
    name: &'static str,
    on: bool,
    onpick: EventHandler<&'static str>,
) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: if on { "ui-themes__tile ui-themes__tile--on ui-press" } else { "ui-themes__tile ui-press" },
            "aria-pressed": if on { "true" } else { "false" },
            onclick: move |_| onpick.call(id),
            span { class: "ui-themes__frame",
                span {
                    class: "ui-theme-preview ui-themes__scene",
                    "data-pv": id,
                    "aria-hidden": "true",
                    if let Some(src) = theme_thumb(id) {
                        img { class: "ui-themes__thumb", src, alt: "", draggable: false }
                    }
                    span { class: "ui-themes__mini",
                        if let Some(src) = theme_face(id) {
                            img { class: "ui-themes__face", src, alt: "", draggable: false }
                        } else {
                            span { class: "ui-themes__face ui-themes__face--plain" }
                        }
                        span { class: "ui-themes__lines",
                            span { class: "ui-themes__line" }
                            span { class: "ui-themes__line ui-themes__line--accent" }
                        }
                    }
                }
                if on {
                    span { class: "ui-themes__check", "aria-hidden": "true",
                        Icon { name: IconName::Check, size: 14 }
                    }
                }
            }
            span { class: "ui-themes__name", "{name}" }
        }
    }
}

/// Colours are variables: the app's around the scene, the theme's own inside.
pub(crate) const CSS: &str = "\
.ui-themes__grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(96px,1fr));gap:var(--space-lg) var(--space-md)}\
.ui-themes__tile{display:flex;flex-direction:column;align-items:center;gap:var(--space-sm);min-width:0;padding:0;text-align:center}\
.ui-themes__frame{position:relative;display:block;width:100%;border-radius:var(--radius-md)}\
.ui-themes__tile--on .ui-themes__frame{outline:3px solid var(--c-accent);outline-offset:3px}\
.ui-themes__scene{position:relative;display:flex;align-items:flex-end;width:100%;aspect-ratio:4/5;padding:var(--space-sm);overflow:hidden;border-radius:inherit;border:1px solid var(--c-border)}\
.ui-themes__scene::before{content:'';position:absolute;inset:0;background:radial-gradient(circle at 78% 8%,var(--c-primary),transparent 62%);opacity:.38}\
.ui-themes__thumb{position:absolute;inset:0;width:100%;height:100%;object-fit:cover}\
.ui-themes__mini{position:relative;display:flex;align-items:center;gap:var(--space-sm);width:100%;padding:6px;border-radius:var(--radius-inner);background:var(--c-surface);border:1px solid var(--c-border)}\
.ui-themes__face{flex:none;width:26px;height:26px;border-radius:var(--radius-full);object-fit:cover}\
.ui-themes__face--plain{background:var(--c-primary)}\
.ui-themes__lines{display:flex;flex:1;flex-direction:column;gap:5px;min-width:0}\
.ui-themes__line{height:5px;width:62%;border-radius:var(--radius-full);background:var(--c-text)}\
.ui-themes__line--accent{width:100%;background:var(--c-accent)}\
.ui-themes__check{position:absolute;top:8px;right:8px;display:flex;align-items:center;justify-content:center;width:24px;height:24px;border-radius:var(--radius-full);background:var(--c-primary);color:var(--c-on-primary)}\
.ui-themes__name{max-width:100%;overflow-wrap:break-word;font:var(--type-label);line-height:1.25;color:var(--c-text)}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_uses_variables_only() {
        assert!(!CSS.contains('#'), "no colour literals");
        assert!(!CSS.contains("rgb"), "no colour literals");
        assert_eq!(CSS.matches('{').count(), CSS.matches('}').count());
    }
}
