//! Single tappable promotion line (e.g. Lost and Found, cafe pre-order), config-gated.

use dioxus::prelude::*;

use crate::features::home::model::HomeTarget;

/// Promo banner; hidden when `label` is `None`.
#[component]
pub fn PromoBanner(
    label: Option<String>,
    target: HomeTarget,
    on_open: EventHandler<HomeTarget>,
) -> Element {
    todo!()
}
