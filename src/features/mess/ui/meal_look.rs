//! How a meal looks in the week pop-up: its own icon and colour, the "now"
//! badge, and dishes in two columns.

use dioxus::prelude::*;

use crate::features::mess::logic::format_minutes;
use crate::features::mess::model::{MealKind, MealPhase, MenuItem};
use crate::ui::{Icon, IconName, Tone};

fn icon(kind: MealKind) -> IconName {
    match kind {
        MealKind::Breakfast => IconName::Sun,
        MealKind::Lunch => IconName::Utensils,
        MealKind::Snacks => IconName::Cup,
        MealKind::Dinner => IconName::Moon,
    }
}

fn tone(kind: MealKind) -> Tone {
    match kind {
        MealKind::Breakfast => Tone::Warning,
        MealKind::Lunch => Tone::Success,
        MealKind::Snacks => Tone::Primary,
        MealKind::Dinner => Tone::Info,
    }
}

/// The meal's icon on a tile of its colour.
#[component]
pub fn MealIcon(kind: MealKind) -> Element {
    let tone = tone(kind);
    rsx! {
        span {
            class: "ml-icon",
            style: "color:{tone.var()};background:var(--c-{tone.class()}-tint)",
            "aria-hidden": "true",
            Icon { name: icon(kind), size: 22 }
        }
    }
}

/// "25 min left" while served, "in 40 min" within the hour before, then
/// "Next".
fn badge(phase: MealPhase) -> String {
    match phase {
        MealPhase::Serving { minutes_left } => format!("{} left", format_minutes(minutes_left)),
        MealPhase::Upcoming { minutes_until } if minutes_until <= 60 => {
            format!("in {}", format_minutes(minutes_until))
        }
        MealPhase::Upcoming { .. } => "Next".to_string(),
    }
}

/// Filled while the meal is served, tinted before it.
#[component]
pub fn MealBadge(phase: MealPhase) -> Element {
    let now = matches!(phase, MealPhase::Serving { .. });
    rsx! {
        span { class: if now { "ml-badge ml-badge--now" } else { "ml-badge" }, "{badge(phase)}" }
    }
}

/// Every dish in two columns, one when narrow.
#[component]
pub fn Dishes(kind: MealKind, items: Vec<MenuItem>) -> Element {
    if items.is_empty() {
        return rsx! {
            p { class: "ml-none", "Not listed" }
        };
    }
    rsx! {
        ul { class: "ml-dishes", style: "--m:{tone(kind).var()}",
            for (i , item) in items.into_iter().enumerate() {
                li { key: "{i}", class: "ml-dish", "{item.name}" }
            }
        }
    }
}

pub(crate) const CSS: &str = "\
.ml-icon{flex:none;width:44px;height:44px;border-radius:var(--radius-inner);display:flex;align-items:center;justify-content:center}\
.ml-badge{flex:none;padding:var(--space-xs) var(--space-md);border-radius:var(--radius-full);background:var(--c-primary-tint);color:var(--c-text);font:var(--type-label);font-weight:700;white-space:nowrap}\
.ml-badge--now{background:var(--c-primary);color:var(--c-on-primary)}\
.ml-dishes{list-style:none;margin:0;padding:0;display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,8em),1fr));gap:var(--space-sm) var(--space-md);font:var(--type-row);font-weight:400}\
.ml-dish{position:relative;min-width:0;padding-left:var(--space-md);overflow-wrap:anywhere}\
.ml-dish::before{content:'';position:absolute;left:0;top:.2em;width:3px;height:.95em;border-radius:var(--radius-full);background:var(--m)}\
.ml-none{margin:0;font:var(--type-row);font-weight:400;color:var(--c-text-secondary)}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_badge_counts_down_only_when_it_is_soon() {
        let next = |m| MealPhase::Upcoming { minutes_until: m };
        assert_eq!(badge(next(40)), "in 40 min");
        assert_eq!(badge(next(61)), "Next");
        assert_eq!(
            badge(MealPhase::Serving { minutes_left: 25 }),
            "25 min left"
        );
    }
}
