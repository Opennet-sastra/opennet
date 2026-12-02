//! One update/news item card.

use dioxus::prelude::*;
use sastrakit_legacy::BannerItem;

#[component]
pub fn BannerCard(item: BannerItem) -> Element {
    rsx! {
        div {
            style: "padding: 10px 0; border-bottom: 1px solid #f1f5f9; display: flex; justify-content: space-between; align-items: flex-start;",
            div {
                style: "flex: 1;",
                p { style: "margin: 0; font-size: 0.9rem; color: #1e293b;", "{item.title}" }
            }
            if let Some(url) = &item.url {
                a {
                    href: "{url}",
                    target: "_blank",
                    style: "font-size: 0.75rem; color: #2563eb; margin-left: 12px; white-space: nowrap;",
                    "View →"
                }
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// PUBLIC: Curriculum
// ─────────────────────────────────────────────────────────────────────────────
