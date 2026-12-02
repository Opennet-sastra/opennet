//! Hostel details card. Current working view of the raw portal data; replaced by this feature's `screen.rs` once implemented.

use crate::ui::legacy::InfoRow;
use dioxus::prelude::*;

#[component]
pub fn HostelView(hostel: Option<sastrakit_legacy::HostelDetails>) -> Element {
    if let Some(h) = hostel {
        rsx! {
            div {
                h2 { style: "font-size: 1.1rem; margin-top: 0;", "Hostel Details" }
                InfoRow { label: "Hostel Name", value: h.hostel_name }
                InfoRow { label: "Room No", value: h.room_no }
                InfoRow { label: "Allocation Date", value: h.allocation_date }
                InfoRow { label: "Mess Name", value: h.mess_name }
            }
        }
    } else {
        rsx! { p { "No hostel allocation found." } }
    }
}
