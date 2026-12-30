//! What sits on top of the map: the search box and the info card. Plain
//! components, so the UI gallery can render them without a map.

use dioxus::prelude::*;

use super::building_card::{kind_label, CardLines};
use crate::features::campus_map::search::Hit;
use crate::ui::primitives::{Icon, IconName, TextField};

/// Styles of the map card and everything on it. Colours come from the theme
/// variables only. The top bar and the bottom stack are laid out in flow, so
/// the card, the buttons and the badge can never cover each other.
pub(crate) const CSS: &str = "\
.cm-card{position:relative;height:min(58vh,560px);min-height:360px;border-radius:var(--radius-md);overflow:hidden;background:var(--c-surface);isolation:isolate}\
.cm-card--full{position:fixed;inset:0;z-index:30;height:auto;border-radius:0}\
#campus-map{position:absolute;inset:0;touch-action:none}\
.cm-top,.cm-bottom{position:absolute;left:var(--space-md);right:var(--space-md);z-index:2;max-width:560px;margin:0 auto;pointer-events:none}\
.cm-top>*,.cm-bottom>*{pointer-events:auto}\
.cm-top{top:var(--space-md);z-index:3}\
.cm-bottom{bottom:var(--space-md);display:flex;flex-direction:column;gap:var(--space-sm)}\
.cm-card--full .cm-top{top:calc(var(--safe-top) + var(--space-md))}\
.cm-card--full .cm-bottom{bottom:calc(var(--safe-bottom) + var(--space-md))}\
.cm-search .ui-field__box{border-radius:var(--radius-full);border-color:transparent;padding:0 var(--space-xs) 0 var(--space-lg);box-shadow:var(--shadow-low)}\
.cm-search .ui-field__box:focus-within{border-color:var(--c-accent)}\
.cm-icon{width:44px;height:44px;flex:none;border-radius:var(--radius-full);display:flex;align-items:center;justify-content:center;color:var(--c-text-secondary)}\
.cm-hits{margin-top:var(--space-xs);max-height:min(264px,40vh);overflow-y:auto;overscroll-behavior:contain;border-radius:var(--radius-md);background:var(--c-surface);box-shadow:var(--shadow-low)}\
.cm-hit{width:100%;min-height:52px;padding:var(--space-xs) var(--space-lg);display:flex;flex-direction:column;justify-content:center;text-align:left;color:var(--c-text);line-height:1.3}\
.cm-hit+.cm-hit{border-top:1px solid var(--c-border)}\
.cm-hit__name,.cm-hit__sub{max-width:100%;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}\
.cm-hit__name{font-weight:600}\
.cm-hit__sub{font:var(--type-caption);color:var(--c-text-secondary)}\
.cm-none{padding:var(--space-md) var(--space-lg);font:var(--type-caption);color:var(--c-text-secondary);overflow-wrap:anywhere}\
.cm-row{display:flex;flex-wrap:wrap;align-items:center;justify-content:flex-end;gap:var(--space-sm);pointer-events:none}\
.cm-row>*{pointer-events:auto}\
.cm-row__badge{margin-right:auto}\
.cm-fab{width:48px;height:48px;border-radius:var(--radius-full);background:var(--c-surface);color:var(--c-text);display:flex;align-items:center;justify-content:center;box-shadow:var(--shadow-low)}\
.cm-fab--on{background:var(--c-primary);color:var(--c-on-primary)}\
.cm-place{display:flex;align-items:flex-start;gap:var(--space-sm);padding:var(--space-md) var(--space-xs) var(--space-md) var(--space-lg);border-radius:var(--radius-lg);background:var(--c-surface);box-shadow:var(--shadow-low);animation:cm-rise 260ms var(--ease-out)}\
.cm-place__text{flex:1;min-width:0;display:flex;flex-direction:column;gap:var(--space-xxs);line-height:1.3}\
.cm-place__name{font-weight:700;overflow-wrap:anywhere;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden}\
.cm-place__sub{font:var(--type-caption);line-height:1.3;color:var(--c-text-secondary)}\
.cm-place__far{font:var(--type-label);color:var(--c-text)}\
.cm-place__about{margin-top:var(--space-xs);font:var(--type-caption);line-height:1.3;color:var(--c-text);display:-webkit-box;-webkit-line-clamp:3;-webkit-box-orient:vertical;overflow:hidden}\
.cm-place .cm-icon{margin-top:calc(-1 * var(--space-sm))}\
.cm-status{padding:0 var(--space-xs)}\
.cm-select{width:100%;height:48px;padding:0 var(--space-md);border-radius:var(--radius-md);border:1px solid var(--c-border);background:var(--c-surface);color:var(--c-text)}\
.cm-sim-row{display:flex;gap:var(--space-sm)}\
@keyframes cm-rise{from{opacity:0;transform:translateY(12px)}}\
@media (prefers-reduced-motion:reduce){.cm-place{animation:none}}";

/// The search box and its matches.
/// - `query`, `hits`: what is typed and what it finds.
/// - `on_query(text)`, `on_pick(place id)`. Enter picks the first match.
#[component]
pub fn PlaceSearch(
    query: String,
    hits: Vec<Hit>,
    on_query: EventHandler<String>,
    on_pick: EventHandler<String>,
) -> Element {
    let typed = !query.trim().is_empty();
    let first = hits.first().map(|h| h.place.id.clone());
    rsx! {
        div { class: "cm-search", role: "search",
            TextField {
                placeholder: "Search the campus",
                value: query.clone(),
                oninput: on_query,
                onsubmit: move |()| if let Some(id) = first.clone() { on_pick.call(id) },
                trailing: rsx! {
                    if query.is_empty() {
                        span { class: "cm-icon", Icon { name: IconName::Search } }
                    } else {
                        button {
                            class: "cm-icon ui-press",
                            aria_label: "Clear search",
                            onclick: move |_| on_query.call(String::new()),
                            Icon { name: IconName::Close }
                        }
                    }
                },
            }
            if typed {
                div { class: "cm-hits",
                    if hits.is_empty() {
                        div { class: "cm-none", role: "status", "No place called “{query.trim()}”" }
                    }
                    for hit in hits {
                        button {
                            key: "{hit.place.id}",
                            class: "cm-hit ui-press",
                            onclick: {
                                let id = hit.place.id.clone();
                                move |_| on_pick.call(id.clone())
                            },
                            span { class: "cm-hit__name", "{hit.place.name}" }
                            span { class: "cm-hit__sub", {hit_line(&hit)} }
                        }
                    }
                }
            }
        }
    }
}

/// `Academic building`, or `KRC · Academic building` when an alias matched.
fn hit_line(hit: &Hit) -> String {
    let kind = kind_label(&hit.place.kind, hit.place.class.as_deref());
    match &hit.alias {
        Some(alias) => format!("{alias} · {kind}"),
        None => kind.to_owned(),
    }
}

/// The card for the selected place.
/// - `here`: the user is inside it, which replaces the distance.
#[component]
pub fn PlaceCard(lines: CardLines, here: bool, on_close: EventHandler<()>) -> Element {
    rsx! {
        div { class: "cm-place",
            div { class: "cm-place__text",
                span { class: "cm-place__name", "{lines.title}" }
                span { class: "cm-place__sub", "{lines.facts}" }
                span { class: "cm-place__far",
                    if here {
                        "You are here"
                    } else {
                        "{lines.distance}"
                    }
                }
                if let Some(about) = &lines.about {
                    span { class: "cm-place__about", "{about}" }
                }
            }
            button {
                class: "cm-icon ui-press",
                aria_label: "Close",
                onclick: move |_| on_close.call(()),
                Icon { name: IconName::Close }
            }
        }
    }
}

/// The map card with everything on it, without a live map (UI gallery).
#[cfg(test)]
#[component]
pub fn MapPreview(query: String, hits: Vec<Hit>, lines: Option<CardLines>, id: String) -> Element {
    rsx! {
        div { class: "cm-card",
            div { id, style: "position:absolute;inset:0" }
            div { class: "cm-top",
                PlaceSearch { query: query.clone(), hits, on_query: |_| {}, on_pick: |_| {} }
            }
            if query.is_empty() {
                div { class: "cm-bottom",
                    MapButtons { full: false, on_full: |_| {}, on_home: |()| {}, on_me: |()| {},
                        crate::ui::primitives::Badge { label: "Sharing simulated", tone: crate::ui::theme::Tone::Warning, solid: true }
                    }
                    if let Some(lines) = lines {
                        PlaceCard { lines, here: false, on_close: |()| {} }
                    }
                }
            }
        }
    }
}

/// The round buttons: full screen, whole campus, my location.
/// - `children`: a badge at the start of the row.
#[component]
pub fn MapButtons(
    full: bool,
    on_full: EventHandler<bool>,
    on_home: EventHandler<()>,
    on_me: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "cm-row",
            div { class: "cm-row__badge", {children} }
            button {
                class: "cm-fab ui-press",
                aria_label: if full { "Leave full screen" } else { "Full screen" },
                onclick: move |_| on_full.call(!full),
                Icon { name: if full { IconName::Shrink } else { IconName::Expand }, size: 22 }
            }
            button {
                class: "cm-fab ui-press",
                aria_label: "Whole campus",
                onclick: move |_| on_home.call(()),
                Icon { name: IconName::Map, size: 22 }
            }
            button {
                class: "cm-fab cm-fab--on ui-press",
                aria_label: "My location",
                onclick: move |_| on_me.call(()),
                Icon { name: IconName::Compass, size: 22 }
            }
        }
    }
}
