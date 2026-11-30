//! Small UI building blocks and shared styles used across views.

use dioxus::prelude::*;

#[component]
pub fn TabButton(title: &'static str, active: bool, onclick: EventHandler<MouseEvent>) -> Element {
    let bg = if active { "#1e3a8a" } else { "#e2e8f0" };
    let fg = if active { "white" } else { "#1e293b" };
    rsx! {
        button {
            style: "background: {bg}; color: {fg}; border: none; padding: 8px 12px; \
                    border-radius: 6px; font-size: 0.85rem; font-weight: 600; cursor: pointer;",
            onclick: move |e| onclick.call(e),
            "{title}"
        }
    }
}

#[component]
pub fn InfoRow(label: &'static str, value: String) -> Element {
    rsx! {
        div {
            style: "display: flex; justify-content: space-between; padding: 8px 0; border-bottom: 1px solid #f1f5f9;",
            span { style: "color: #64748b; font-weight: 500;", "{label}" }
            span { style: "font-weight: 600;", "{value}" }
        }
    }
}

pub fn card_style() -> &'static str {
    "background: white; padding: 16px; border-radius: 8px; box-shadow: 0 1px 3px rgba(0,0,0,0.1); margin-bottom: 12px;"
}

pub fn section_title_style() -> &'static str {
    "font-size: 1.1rem; margin-top: 0; margin-bottom: 12px; color: #1e3a8a; font-weight: 700;"
}

pub fn loading_spinner() -> Element {
    rsx! {
        div {
            style: "text-align: center; padding: 32px; color: #64748b;",
            "🔄 Loading…"
        }
    }
}

pub fn empty_state(msg: &'static str) -> Element {
    rsx! {
        p { style: "color: #94a3b8; font-style: italic;", "{msg}" }
    }
}
