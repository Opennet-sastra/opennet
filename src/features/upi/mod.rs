//! Support opennet with UPI, inside the app: pick an amount, and the phone's
//! UPI app (`GPay`, `PhonePe`, `Paytm`, …) opens with opennet's UPI ID and the
//! amount filled in. Nothing about the payment passes through opennet: the
//! UPI app pays the UPI ID directly.
//!
//! On Android the `upi://pay` link goes to `OpennetAndroid.payUpi`
//! (MainActivity.kt), since `webbrowser` opens only http(s) links there.
//! Elsewhere, or when no UPI app is installed, the website's support page
//! opens instead (it shows a QR for the same payment).

use std::time::Duration;

use dioxus::prelude::*;

use crate::ui::primitives::{
    Button, ButtonVariant, Chip, Sheet, SheetPlacement, Stack, Text, TextVariant,
};
use crate::ui::theme::Space;

/// The UPI ID support is paid to (also on the website's support page).
pub const UPI_ID: &str = "6304893370@nyes";
/// The payee name UPI apps show.
pub const PAYEE: &str = "opennet";
/// Amounts offered, in rupees.
pub const AMOUNTS: [u32; 5] = [10, 20, 100, 500, 1000];
/// The amount picked when the sheet opens.
pub const DEFAULT_AMOUNT: u32 = 20;
/// The website's support page: costs, limits, and a QR for other devices.
pub const SUPPORT_URL: &str = "https://opennet.punith.tech/support/";

/// The payment note: "opennet support 128156078" with a register number (so
/// the owner can tell who paid), else "Support opennet". UPI notes are short;
/// this stays under 40 characters.
pub fn note(reg_no: Option<&str>) -> String {
    match reg_no.map(str::trim) {
        Some(reg) if (6..=12).contains(&reg.len()) && reg.bytes().all(|b| b.is_ascii_digit()) => {
            format!("opennet support {reg}")
        }
        _ => "Support opennet".to_owned(),
    }
}

/// A UPI payment link for `amount` rupees (NPCI's `upi://pay` format), with
/// the payer's register number in the note when known.
pub fn upi_link(amount: u32, reg_no: Option<&str>) -> String {
    format!(
        "upi://pay?pa={}&pn={}&am={amount}.00&cu=INR&tn={}",
        encode(UPI_ID),
        encode(PAYEE),
        encode(&note(reg_no)),
    )
}

/// Percent-encodes everything but unreserved characters.
fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(char::from(b));
            }
            _ => {
                use std::fmt::Write as _;
                let _ = write!(out, "%{b:02X}");
            }
        }
    }
    out
}

/// How a payment was handed off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opened {
    /// A UPI app opened with the payment.
    UpiApp,
    /// No UPI app (or not on Android): the support page opened instead.
    Website,
    /// Neither could be opened.
    Nothing,
}

/// Opens a UPI app to pay `amount` rupees, else the support page.
pub async fn pay(amount: u32, reg_no: Option<String>) -> Opened {
    let link = upi_link(amount, reg_no.as_deref());
    let quoted = serde_json::to_string(&link).unwrap_or_default();
    let mut eval = document::eval(&format!(
        "const b = window.OpennetAndroid;
         if (!b || !b.payUpi) {{ dioxus.send(''); }}
         else {{ try {{ dioxus.send(String(b.payUpi({quoted}))); }} catch (e) {{ dioxus.send('error'); }} }}"
    ));
    let answer = tokio::time::timeout(Duration::from_secs(5), eval.recv::<String>())
        .await
        .ok()
        .and_then(Result::ok)
        .unwrap_or_default();
    if answer == "ok" {
        return Opened::UpiApp;
    }
    if !answer.is_empty() {
        log::info!("upi: no UPI app opened ({answer}), opening the support page");
    }
    match webbrowser::open(SUPPORT_URL) {
        Ok(()) => Opened::Website,
        Err(e) => {
            log::warn!("upi: could not open the support page: {e}");
            Opened::Nothing
        }
    }
}

/// Bottom sheet: the amounts and "Pay ₹20 with UPI".
/// - `open`, `on_close`.
/// - `reason`: why support matters, when the screen behind doesn't say it.
#[component]
pub fn SupportSheet(open: bool, on_close: EventHandler<()>, reason: Option<String>) -> Element {
    // The register number in my Google account's email: it goes in the
    // payment note so the owner knows who paid.
    let reg_no = try_use_context::<crate::features::account::state::AccountState>()
        .and_then(|a| a.user())
        .and_then(|u| crate::features::friends::cloud::student_reg(&u.email));
    let mut amount = use_signal(|| DEFAULT_AMOUNT);
    let mut busy = use_signal(|| false);
    let mut note = use_signal(|| None::<&'static str>);
    let chips = AMOUNTS.iter().map(|&a| {
        rsx! {
            Chip {
                key: "{a}",
                label: format!("₹{a}"),
                selected: amount() == a,
                onclick: move |_| amount.set(a),
            }
        }
    });
    rsx! {
        Sheet {
            open,
            on_close: move |()| {
                note.set(None);
                on_close.call(());
            },
            title: "Support opennet",
            placement: SheetPlacement::Bottom,
            footer: rsx! {
                Button {
                    label: format!("Pay ₹{} with UPI", amount()),
                    variant: ButtonVariant::Primary,
                    full_width: true,
                    loading: busy(),
                    onclick: move |_| {
                        busy.set(true);
                        let reg_no = reg_no.clone();
                        spawn(async move {
                            let opened = pay(amount(), reg_no).await;
                            busy.set(false);
                            note.set(Some(match opened {
                                Opened::UpiApp => "Thank you. We add your support by hand once the payment arrives, usually within a day.",
                                Opened::Website => "No UPI app opened, so the support page opened instead.",
                                Opened::Nothing => "Couldn't open a UPI app. Pay from opennet.punith.tech/support.",
                            }));
                        });
                    },
                }
            },
            Stack { gap: Space::Lg,
                if let Some(r) = reason {
                    Text { variant: TextVariant::Caption, "{r}" }
                }
                div { class: "upi-amounts", {chips} }
                Text { variant: TextVariant::Caption,
                    "Opens GPay, PhonePe, Paytm or any UPI app with the amount filled in. You pay {UPI_ID} directly; no fees."
                }
                if let Some(n) = note() {
                    Text { variant: TextVariant::Body, "{n}" }
                }
            }
        }
        style { {CSS} }
    }
}

const CSS: &str = ".upi-amounts{display:flex;flex-wrap:wrap;gap:var(--space-sm)}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_is_npci_upi_pay() {
        assert_eq!(
            upi_link(50, None),
            "upi://pay?pa=6304893370%40nyes&pn=opennet&am=50.00&cu=INR&tn=Support%20opennet"
        );
    }

    #[test]
    fn note_carries_the_reg_no() {
        assert_eq!(note(Some("128156078")), "opennet support 128156078");
        assert_eq!(
            upi_link(20, Some("128156078")),
            "upi://pay?pa=6304893370%40nyes&pn=opennet&am=20.00&cu=INR&tn=opennet%20support%20128156078"
        );
        assert!(note(Some("128156078")).len() < 40);
    }

    #[test]
    fn note_without_a_usable_reg_no_is_plain() {
        assert_eq!(note(None), "Support opennet");
        assert_eq!(note(Some("")), "Support opennet");
        assert_eq!(note(Some("abc&tn=x")), "Support opennet");
    }

    #[test]
    fn amounts_start_at_ten_and_default_to_twenty() {
        assert_eq!(AMOUNTS, [10, 20, 100, 500, 1000]);
        assert_eq!(DEFAULT_AMOUNT, 20);
        assert!(AMOUNTS.contains(&DEFAULT_AMOUNT));
        assert!(AMOUNTS.iter().all(|&a| (10..=1000).contains(&a)));
    }
}
