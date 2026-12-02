//! opennet: the open-source SASTRA student app.
//!
//! Layout (see docs/features/README.md):
//! - `ui`: design system + app shell (theme, primitives, routing, tab bar).
//! - `screens`: one component per route (placeholders until each feature lands).
//! - `app`: the old single-page sastrakit test UI. No longer launched; kept
//!   while the login/sync flows move into features. Delete when unused.
//! - `features`: one folder per feature (model / logic / service / state / ui).
//! - `core`: platform services that are not a feature (captcha OCR, logging).

#![allow(non_snake_case)]

#[allow(dead_code)]
mod app;
mod core;
mod features;
mod kit_test;
mod screens;
mod ui;

fn main() {
    core::init_logging();
    dioxus::launch(ui::layout::AppRoot);
}
