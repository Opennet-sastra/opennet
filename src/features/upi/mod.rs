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
pub const AMOUNTS: [u32; 5] = [10, 20, 50, 100, 500];
/// The amount picked when the sheet opens.
pub const DEFAULT_AMOUNT: u32 = 50;
/// The website's support page: costs, limits, and a QR for other devices.
pub const SUPPORT_URL: &str = "https://opennet.punith.tech/support/";

/// A UPI payment link for `amount` rupees (NPCI's `upi://pay` format).
pub fn upi_link(amount: u32) -> String {
    format!(
        "upi://pay?pa={}&pn={}&am={amount}.00&cu=INR&tn={}",
        encode(UPI_ID),
        encode(PAYEE),
        encode("Support opennet"),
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
pub async fn pay(amount: u32) -> Opened {
    let link = upi_link(amount);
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

/// Bottom sheet: why support matters, the amounts, and "Pay ₹50 with UPI".
/// - `open`, `on_close`.
/// - `reason`: an optional first line (e.g. why the map paused).
#[component]
pub fn SupportSheet(open: bool, on_close: EventHandler<()>, reason: Option<String>) -> Element {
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
                        spawn(async move {
                            let opened = pay(amount()).await;
                            busy.set(false);
                            note.set(Some(match opened {
                                Opened::UpiApp => "Thank you. Your support keeps friends and the live map running.",
                                Opened::Website => "No UPI app opened, so the support page opened instead.",
                                Opened::Nothing => "Couldn't open a UPI app. Pay from opennet.punith.tech/support.",
                            }));
                        });
                    },
                }
            },
            Stack { gap: Space::Md,
                if let Some(r) = reason {
                    Text { variant: TextVariant::Body, "{r}" }
                }
                Text { variant: TextVariant::Body,
                    "opennet is free, with no ads. Friends and the live map run on servers that cost money every month. Even ₹10 helps."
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

const CSS: &str = ".upi-amounts{display:flex;flex-wrap:wrap;gap:8px}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_is_npci_upi_pay() {
        assert_eq!(
            upi_link(50),
            "upi://pay?pa=6304893370%40nyes&pn=opennet&am=50.00&cu=INR&tn=Support%20opennet"
        );
    }

    #[test]
    fn amounts_stay_small() {
        assert!(AMOUNTS.contains(&DEFAULT_AMOUNT));
        assert!(AMOUNTS.iter().all(|&a| (10..=500).contains(&a)));
    }
}
