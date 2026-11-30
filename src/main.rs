#![allow(non_snake_case)]

mod app;
mod campus;
mod captcha;
mod components;
mod views;

fn main() {
    init_logging();
    dioxus::launch(app::App);
}

/// sastrakit logs through the `log` facade; install a platform logger so its
/// output shows up (`RUST_LOG=debug` on desktop, logcat on Android).
fn init_logging() {
    #[cfg(target_os = "android")]
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    #[cfg(not(target_os = "android"))]
    env_logger::init();
}
