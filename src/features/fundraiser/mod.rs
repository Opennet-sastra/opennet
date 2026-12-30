//! Fundraiser: a short, warm pitch and one button that opens the UPI
//! support sheet (`features::upi`).
//!
//! In the store builds the screen has no prices, no payment and no link: it
//! says in words that support is on the website. Google Play allows that much
//! and suspends apps that open another way to pay (docs/google-play.md).

pub(crate) mod ui;

pub use ui::FundraiserScreen;
