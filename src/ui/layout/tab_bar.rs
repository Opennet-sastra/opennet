//! Bottom navigation bar.

use super::app_tab::AppTab;
use dioxus::prelude::*;

/// Fixed bottom bar on `surface` with a top hairline border; height 56px +
/// bottom safe-area inset.
/// - `tabs`: visible tabs (from `TabVisibility::visible_tabs`).
/// - `active`: highlighted tab (from `Route::tab`).
/// - `onselect(tab)`: navigate to `tab.root()`; re-selecting the active tab
///   pops that tab back to its root (and scrolls to top).
#[component]
pub fn TabBar(
    tabs: Vec<AppTab>,
    active: Option<AppTab>,
    onselect: EventHandler<AppTab>,
) -> Element {
    todo!()
}

/// One tab: icon + caption; active = primary colour + short scale pop
/// (CSS transition, disabled under reduced motion).
#[component]
fn TabBarItem(tab: AppTab, active: bool, onselect: EventHandler<AppTab>) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
