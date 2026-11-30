//! Headline card: CGPA (4 dp), credits earned, courses cleared, "computed" badge
//! when the portal value was missing. Respects the Home "hide GPA" preference.

use dioxus::prelude::*;

use crate::features::cgpa::model::CgpaSnapshot;

#[component]
pub fn CgpaHero(snapshot: CgpaSnapshot, hidden: bool) -> Element {
    todo!()
}
