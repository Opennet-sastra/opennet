//! Grid of StatTiles (home: CGPA / Today / Fee; attendance: present / absent /
//! total; grades: credits / CGPA / SGPA).

use crate::ui::primitives::{Grid, IconName, Skeleton, StatTile};
use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// One tile's data (props of `StatTile` as plain data).
#[derive(Clone, Debug, PartialEq)]
pub struct StatItem {
    /// Stable key passed to `onselect`.
    pub key: &'static str,
    pub value: String,
    pub label: String,
    pub hint: Option<String>,
    pub icon: Option<IconName>,
    pub tone: Tone,
}

/// - `items`.
/// - `columns`: default 3 (2 when any value is wider than ~6 chars, decided
///   by the feature).
/// - `loading`: render tile-shaped Skeletons instead (same count).
/// - `onselect(key)`: tiles become pressable.
#[component]
pub fn StatGrid(
    items: Vec<StatItem>,
    #[props(default = 3)] columns: u8,
    #[props(default)] loading: bool,
    onselect: Option<EventHandler<&'static str>>,
) -> Element {
    rsx! {
        Grid { columns, min_col_em: 8.0,
            for item in items.iter() {
                if loading {
                    div { key: "{item.key}", class: "ui-statgrid__skel",
                        Skeleton { width: "60%", height: 32 }
                        Skeleton { width: "80%", height: 13 }
                    }
                } else {
                    {
                        let key = item.key;
                        rsx! {
                            StatTile {
                                key: "{item.key}",
                                value: item.value.clone(),
                                label: item.label.clone(),
                                hint: item.hint.clone(),
                                icon: item.icon,
                                tone: item.tone,
                                onclick: onselect.map(|h| EventHandler::new(move |_: MouseEvent| h.call(key))),
                            }
                        }
                    }
                }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-statgrid__skel{display:flex;flex-direction:column;gap:var(--space-sm);padding:var(--space-lg);border-radius:var(--radius-md);background:var(--c-surface)}";
