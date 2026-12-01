//! Greeting: "Hello, {name}" plus register number. Display only.

use dioxus::prelude::*;

use crate::features::home::model::Greeting;

/// Greeting card; renders a `crate::ui::Skeleton` when `greeting` is `None`.
#[component]
pub fn GreetingCard(greeting: Option<Greeting>) -> Element {
    todo!()
}
