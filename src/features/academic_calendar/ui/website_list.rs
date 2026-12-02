//! Calendar PDFs listed on the public website. Current view until the Supabase-backed calendar screen is implemented.

use crate::ui::legacy::{card_style, empty_state, loading_spinner, section_title_style};
use dioxus::prelude::*;
use sastrakit_legacy::CalendarEntry;

#[component]
pub fn CalendarView(list: Vec<CalendarEntry>, loading: bool) -> Element {
    rsx! {
        div { style: "{card_style()}",
            h2 { style: "{section_title_style()}", "📅 Academic Calendar" }
            if loading && list.is_empty() {
                { loading_spinner() }
            } else if list.is_empty() {
                { empty_state("Calendar data not loaded yet. Tap ↺ Refresh above.") }
            } else {
                div {
                    for entry in &list {
                        div {
                            style: "display: flex; justify-content: space-between; align-items: flex-start; \
                                    padding: 10px 0; border-bottom: 1px solid #f1f5f9;",
                            div { style: "flex: 1; padding-right: 12px;",
                                div { style: "font-size: 0.9rem; font-weight: 600; color: #1e293b;", "{entry.event}" }
                                if !entry.date_range.is_empty() {
                                    div { style: "font-size: 0.8rem; color: #64748b; margin-top: 2px;", "📅 {entry.date_range}" }
                                }
                            }
                            if let Some(pdf_url) = &entry.pdf_url {
                                a {
                                    href: "{pdf_url}",
                                    target: "_blank",
                                    style: "font-size: 0.75rem; background: #2563eb; color: white; \
                                            padding: 4px 10px; border-radius: 4px; text-decoration: none; white-space: nowrap;",
                                    "📄 PDF"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
