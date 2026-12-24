//! Grid of navigation tiles (home quick links, "More" tab).

use crate::ui::primitives::{Icon, IconName};
use dioxus::prelude::*;

/// One tile.
#[derive(Clone, Debug, PartialEq)]
pub struct LinkTile {
    pub key: &'static str,
    pub label: String,
    pub icon: IconName,
    /// Optional count dot (`CountBadge`).
    pub count: Option<u32>,
}

/// Square-ish tiles (icon in tinted circle + 2-line label), `Grid` with
/// `min_col_w = 96` so phones get 3–4 columns.
/// - `tiles`, `onselect(key)`.
/// - `as_list`: render as ListRows instead (accessibility / large text).
#[component]
pub fn LinkGrid(
    tiles: Vec<LinkTile>,
    onselect: EventHandler<&'static str>,
    #[props(default)] as_list: bool,
) -> Element {
    rsx! {
        div { class: if as_list { "ui-links ui-links--list" } else { "ui-links" },
            for tile in tiles.iter() {
                {
                    let key = tile.key;
                    rsx! {
                        button {
                            key: "{key}",
                            class: "ui-link ui-press",
                            onclick: move |_| onselect.call(key),
                            span { class: "ui-link__icon",
                                Icon { name: tile.icon, size: 20 }
                            }
                            span { class: "ui-link__label", "{tile.label}" }
                            if let Some(n) = tile.count {
                                if n > 0 {
                                    span { class: "ui-link__count", "{n}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-links{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,max(9.5em,calc(50% - var(--space-md)))),1fr));gap:var(--space-md)}.ui-links--list{grid-template-columns:minmax(0,1fr)}.ui-link{display:flex;align-items:center;gap:var(--space-md);min-height:56px;padding:var(--space-md) var(--space-lg);border-radius:var(--radius-md);background:var(--c-surface);color:var(--c-text);text-align:start;min-width:0}.ui-link__icon{flex:none;display:flex;color:var(--c-primary)}.ui-link__label{flex:1;min-width:0;font-size:var(--fs-row);font-weight:600;line-height:1.2;overflow-wrap:break-word}.ui-link__count{flex:none;min-width:22px;height:22px;padding:0 6px;border-radius:var(--radius-full);background:var(--c-primary-tint);color:var(--c-emphasis);font-size:var(--fs-sm);font-weight:700;display:flex;align-items:center;justify-content:center}";
