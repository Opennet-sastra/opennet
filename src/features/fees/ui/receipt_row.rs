//! One receipt row.

use dioxus::prelude::*;

use crate::features::fees::model::ReceiptId;

/// ListRow: particulars, subtitle = date + "Receipt <no>", value = amount;
/// "New" Badge when unseen; highlighted when focused.
#[component]
pub fn ReceiptRow(id: ReceiptId) -> Element {
    todo!()
}
