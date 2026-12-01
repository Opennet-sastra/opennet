//! Home screen: owns `HomeState`, lays out widgets, handles navigation and refresh.

use dioxus::prelude::*;

use crate::features::home::model::HomeTarget;

/// Home tab root. Choose the first-year variant at the route level, not here.
#[component]
pub fn HomeScreen() -> Element {
    todo!()
}

/// Map a widget target to the app route and navigate.
pub fn navigate(_target: HomeTarget) {
    todo!()
}
