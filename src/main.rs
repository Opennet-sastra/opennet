//! opennet: the open-source SASTRA student app.
//!
//! Layout (see docs/features/README.md):
//! - `ui`: design system + app shell (theme, primitives, routing, tab bar).
//! - `screens`: one component per route (placeholders until each feature lands).
//! - `features`: one folder per feature (model / logic / service / state / ui).
//! - `core`: platform services that are not a feature (captcha OCR, logging).

#![allow(non_snake_case)]

mod core;
mod features;
mod kit_test;
mod screens;
mod ui;

fn main() {
    core::init_logging();
    dioxus::launch(ui::layout::AppRoot);
}
