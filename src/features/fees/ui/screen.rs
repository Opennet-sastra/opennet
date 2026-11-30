//! Fees screen root (pushed from Home's Fee tile / quick link / toast tap).

use dioxus::prelude::*;

/// Layout: Screen { TopBar("Fees", back) -> PullRefresh -> FeeBanners ->
/// BalanceCard -> DueList -> ReceiptFilter -> ReceiptList }.
/// On mount: scrolls to `state.focus` if set, then clears it.
/// On leave: `state::mark_viewed`.
/// States: Loading (Skeleton cards), Ready, Ready+refreshing (spinner in
/// PullRefresh), Failed with no cache (EmptyState + Retry), no demands
/// (BalanceCard shows "No dues" + receipts still listed).
#[component]
pub fn FeesScreen() -> Element {
    todo!()
}
