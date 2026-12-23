//! Item list shared by the card and the week sheet.

use dioxus::prelude::*;

use crate::features::mess::model::{Diet, MenuItem};
use crate::ui::theme::Space;
use crate::ui::{Text, TextVariant, Tone};

fn dot(diet: Diet) -> Option<&'static str> {
    match diet {
        Diet::Veg => Some(Tone::Success.var()),
        Diet::Egg => Some(Tone::Warning.var()),
        Diet::NonVeg => Some(Tone::Danger.var()),
        Diet::Unknown => None,
    }
}

/// Wrapped list of items as soft pills, each with a small diet dot (veg /
/// egg / non-veg; no dot for `Unknown`). `limit` truncates with "+N more".
/// Empty list renders "Not listed" in muted text.
#[component]
pub fn MealItems(items: Vec<MenuItem>, limit: Option<usize>) -> Element {
    if items.is_empty() {
        return rsx! {
            Text { variant: TextVariant::Body, muted: true, "Not listed" }
        };
    }
    let shown = limit.unwrap_or(items.len()).min(items.len());
    let more = items.len() - shown;
    let pill = "display:inline-flex;align-items:center;gap:var(--space-sm);padding:var(--space-sm) var(--space-md);border-radius:var(--radius-full);background:var(--c-surface);color:var(--c-text);font-size:var(--fs-row);font-weight:500;line-height:1.35";
    rsx! {
        div { style: "display:flex;flex-wrap:wrap;gap:{Space::Xs.var()}",
            for (i, item) in items.into_iter().take(shown).enumerate() {
                span { key: "{i}", style: "{pill}",
                    if let Some(color) = dot(item.diet) {
                        span { style: "width:10px;height:10px;border-radius:50%;background:{color};flex:none" }
                    }
                    "{item.name}"
                }
            }
            if more > 0 {
                span { style: "{pill};color:var(--c-text-secondary)", "+{more} more" }
            }
        }
    }
}
