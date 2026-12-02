//! Academic updates and news/events from the public website.

use dioxus::prelude::*;
use sastrakit_legacy::BannerItem;

use super::banner_card::BannerCard;
use crate::ui::legacy::{card_style, empty_state, loading_spinner, section_title_style};

#[component]
pub fn UpdatesView(
    academic_updates: Vec<BannerItem>,
    news_events: Vec<BannerItem>,
    loading: bool,
) -> Element {
    rsx! {
        div {
            if loading && academic_updates.is_empty() && news_events.is_empty() {
                { loading_spinner() }
            } else {
                // Academic Updates
                div { style: "{card_style()}",
                    h2 { style: "{section_title_style()}", "📢 Academic Updates" }
                    if academic_updates.is_empty() {
                        { empty_state("No academic updates available.") }
                    } else {
                        div {
                            for item in &academic_updates {
                                BannerCard { item: item.clone() }
                            }
                        }
                    }
                }
                // News & Events
                div { style: "{card_style()}",
                    h2 { style: "{section_title_style()}", "📰 News & Events" }
                    if news_events.is_empty() {
                        { empty_state("No news & events available.") }
                    } else {
                        div {
                            for item in &news_events {
                                BannerCard { item: item.clone() }
                            }
                        }
                    }
                }
            }
        }
    }
}
