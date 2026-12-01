//! opennet: the open-source SASTRA student app.
//!
//! Layout (see docs/features/README.md):
//! - `app`: root component, app-wide state, navigation.
//! - `features`: one folder per feature (model / logic / service / state / ui).
//! - `ui`: design system shared by every feature (theme, primitives, layout).
//! - `core`: platform services that are not a feature (captcha OCR, logging).

#![allow(non_snake_case)]

mod app;
mod core;
mod features;
mod ui;

fn main() {
    core::init_logging();
    dioxus::launch(app::App);
}
