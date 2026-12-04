//! Horizontally scrolling row of Chips (filters, tags, quick picks).

use crate::ui::primitives::{Chip, IconName};
use dioxus::prelude::*;

/// One chip.
#[derive(Clone, Debug, PartialEq)]
pub struct ChipOption {
    pub key: String,
    pub label: String,
    pub count: Option<u32>,
}

/// - `options`, `selected` (keys).
/// - `multi`: multi-select; otherwise selecting replaces the selection.
/// - `allow_none`: tapping the only selected chip clears it (single mode).
/// - `wrap`: wrap onto lines instead of scrolling (tag editors).
/// - `onchange(new_selection)`.
/// - `on_add`: shows a trailing "+ Add" chip (custom tags).
#[component]
pub fn ChipRow(
    options: Vec<ChipOption>,
    selected: Vec<String>,
    #[props(default)] multi: bool,
    #[props(default)] allow_none: bool,
    #[props(default)] wrap: bool,
    onchange: EventHandler<Vec<String>>,
    on_add: Option<EventHandler<()>>,
) -> Element {
    let class = if wrap {
        "ui-chiprow ui-chiprow--wrap"
    } else {
        "ui-chiprow"
    };
    rsx! {
        div { class, role: "group",
            for opt in options.iter() {
                {
                    let key = opt.key.clone();
                    let sel = selected.clone();
                    rsx! {
                        Chip {
                            key: "{opt.key}",
                            label: opt.label.clone(),
                            count: opt.count,
                            selected: selected.contains(&opt.key),
                            onclick: move |_| onchange.call(toggle_selection(&sel, &key, multi, allow_none)),
                        }
                    }
                }
            }
            if let Some(add) = on_add {
                Chip {
                    label: "Add",
                    icon: IconName::Plus,
                    onclick: move |_| add.call(()),
                }
            }
        }
    }
}

/// Next selection after tapping `key` (pure).
pub fn toggle_selection(
    selected: &[String],
    key: &str,
    multi: bool,
    allow_none: bool,
) -> Vec<String> {
    let present = selected.iter().any(|k| k == key);
    if multi {
        if present {
            selected.iter().filter(|k| *k != key).cloned().collect()
        } else {
            let mut next = selected.to_vec();
            next.push(key.to_string());
            next
        }
    } else if present && allow_none && selected.len() == 1 {
        Vec::new()
    } else {
        vec![key.to_string()]
    }
}

pub(crate) const CSS: &str = ".ui-chiprow{display:flex;gap:var(--space-sm);overflow-x:auto;min-width:0;padding:6px 0}.ui-chiprow--wrap{flex-wrap:wrap;overflow-x:visible}";

#[cfg(test)]
mod tests {
    use super::*;

    fn v(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn single_replaces() {
        assert_eq!(toggle_selection(&v(&["a"]), "b", false, false), v(&["b"]));
    }

    #[test]
    fn single_keeps_unless_allow_none() {
        assert_eq!(toggle_selection(&v(&["a"]), "a", false, false), v(&["a"]));
        assert!(toggle_selection(&v(&["a"]), "a", false, true).is_empty());
    }

    #[test]
    fn multi_toggles() {
        assert_eq!(
            toggle_selection(&v(&["a"]), "b", true, false),
            v(&["a", "b"])
        );
        assert_eq!(
            toggle_selection(&v(&["a", "b"]), "a", true, false),
            v(&["b"])
        );
    }
}
