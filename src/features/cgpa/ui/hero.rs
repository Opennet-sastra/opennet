//! Headline card: CGPA (4 dp), credits earned, courses cleared, "computed" badge
//! when the portal value was missing. Respects the Home "hide GPA" preference.

use dioxus::prelude::*;

use super::plural;
use crate::features::cgpa::logic::gpa::format_gpa;
use crate::features::cgpa::model::{CgpaSnapshot, CgpaSource};
use crate::ui::primitives::{Align, Badge, BadgeFill, Card, CardVariant, Stack, StatTile};
use crate::ui::theme::{Space, Tone};

/// Text shown in place of a hidden GPA.
const MASK: &str = "••••";

/// The big number: 4 dp, or the mask when hidden, or a dash with no result yet.
pub(super) fn headline(snapshot: &CgpaSnapshot, hidden: bool) -> String {
    match (snapshot.cgpa, hidden) {
        (_, true) => MASK.to_owned(),
        (Some(v), false) => format_gpa(v, 4),
        (None, false) => "–".to_owned(),
    }
}

#[component]
pub fn CgpaHero(snapshot: CgpaSnapshot, hidden: bool) -> Element {
    let value = headline(&snapshot, hidden);
    let computed = snapshot.cgpa_source == Some(CgpaSource::Computed);
    let caption = format!(
        "CGPA · {} earned · {} cleared",
        plural(snapshot.credits_earned, "credit"),
        plural(snapshot.courses_cleared, "course"),
    );
    rsx! {
        Card { variant: CardVariant::Tinted,
            Stack { gap: Space::Sm, align: Align::Start,
                StatTile { value, label: caption }
                if computed && !hidden {
                    Badge { label: "computed", tone: Tone::Neutral, fill: BadgeFill::Soft }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headline_shows_four_decimals() {
        let s = CgpaSnapshot {
            cgpa: Some(8.4521),
            ..CgpaSnapshot::default()
        };
        assert_eq!(headline(&s, false), "8.4521");
        assert_eq!(headline(&s, true), MASK);
    }

    #[test]
    fn headline_without_result() {
        assert_eq!(headline(&CgpaSnapshot::default(), false), "–");
    }
}
