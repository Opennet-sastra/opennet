//! Headline card: total due, overdue part, processing, next due date, Pay now.

use dioxus::prelude::*;

/// Card(Elevated) with Text(total due), Badge(Danger "₹X overdue") when
/// overdue > 0, Badge(Info "₹Y processing") when processing > 0, next-due
/// line, and Button("Pay now") -> `service::open_payment_portal`.
/// Shows "No dues" (Success) when due == 0.
#[component]
pub fn BalanceCard() -> Element {
    todo!()
}
