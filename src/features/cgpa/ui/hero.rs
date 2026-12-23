//! Headline card: CGPA (4 dp), credits earned, courses cleared, a "computed" line
//! when the portal value was missing.
//! Always shows the real number; the hide preference only affects Home.

use dioxus::prelude::*;

use super::plural;
use crate::features::cgpa::logic::gpa::format_gpa;
use crate::features::cgpa::model::{CgpaSnapshot, CgpaSource};
use crate::ui::motion::CountUp;
use crate::ui::primitives::{Align, Card, CardVariant, Stack, Text, TextVariant};
use crate::ui::theme::Space;

/// The big number: 4 dp, or a dash with no result yet.
pub(super) fn headline(snapshot: &CgpaSnapshot) -> String {
    snapshot
        .cgpa
        .map_or_else(|| "–".to_owned(), |v| format_gpa(v, 4))
}

#[component]
pub fn CgpaHero(snapshot: CgpaSnapshot) -> Element {
    let value = headline(&snapshot);
    let computed = snapshot.cgpa_source == Some(CgpaSource::Computed);
    let caption = format!(
        "{} earned · {} cleared",
        plural(snapshot.credits_earned, "credit"),
        plural(snapshot.courses_cleared, "course"),
    );
    rsx! {
        Card { variant: CardVariant::Main,
            Stack { gap: Space::Xs, align: Align::Start,
                Text { variant: TextVariant::Caption, "CGPA" }
                span { class: "ui-text ui-text--title", CountUp { value } }
                Text { variant: TextVariant::Caption, "{caption}" }
                if computed {
                    Text { variant: TextVariant::Caption, "Computed from your grades" }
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
        assert_eq!(headline(&s), "8.4521");
    }

    #[test]
    fn headline_never_masked_even_if_home_hides_cgpa() {
        // The hide preference is Home-only; this screen has no mask path.
        let s = CgpaSnapshot {
            cgpa: Some(7.0),
            ..CgpaSnapshot::default()
        };
        assert_eq!(headline(&s), "7.0000");
    }

    #[test]
    fn headline_without_result() {
        assert_eq!(headline(&CgpaSnapshot::default()), "–");
    }
}
