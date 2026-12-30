//! Share opennet: a QR code of the permanent download link (a friend scans it
//! and the newest APK downloads, or Google Play opens in the Play build), `WhatsApp` / Telegram links with a ready
//! message, and Copy link. No native code: the share targets are `https` links
//! that open the apps, and copying uses the `WebView` clipboard.

use dioxus::prelude::*;

use crate::features::about::WEBSITE_URL;
use crate::features::app_update::SHARE_URL;
use crate::ui::layout::{use_toast, Screen, TopBar};
use crate::ui::primitives::{
    Button, ButtonVariant, Card, IconName, Section, Stack, Text, TextVariant,
};
use crate::ui::theme::{Space, Tone};

/// What scanning the code does.
const SCAN_HINT: &str = if crate::core::channel::PLAY {
    "Your friend points their phone camera at the code and opennet opens in Google Play. The code never changes."
} else {
    "Your friend points their phone camera at the code and the newest opennet for Android downloads. The code never changes."
};

/// The message friends receive.
pub fn share_message() -> String {
    format!(
        "opennet: the open-source SASTRA student app. Attendance, marks, timetable, \
         exams, mess menu and more, in one place.\n\nDownload (Android): {SHARE_URL}\n\
         Website: {WEBSITE_URL}"
    )
}

/// `https://api.whatsapp.com/send?text=…` (opens the `WhatsApp` app).
pub fn whatsapp_url(message: &str) -> String {
    url::Url::parse_with_params("https://api.whatsapp.com/send", &[("text", message)])
        .map_or_else(|_| String::new(), String::from)
}

/// `https://t.me/share/url?url=…&text=…` (opens Telegram).
pub fn telegram_url(link: &str, text: &str) -> String {
    url::Url::parse_with_params("https://t.me/share/url", &[("url", link), ("text", text)])
        .map_or_else(|_| String::new(), String::from)
}

/// SVG QR code for `link`; `None` if it cannot be encoded.
pub fn qr_svg(link: &str) -> Option<String> {
    use qrcode::render::svg;
    let code = qrcode::QrCode::new(link.as_bytes()).ok()?;
    Some(
        code.render::<svg::Color>()
            .min_dimensions(232, 232)
            .dark_color(svg::Color("#111111"))
            .light_color(svg::Color("#ffffff"))
            .quiet_zone(true)
            .build(),
    )
}

/// Copies `text` to the clipboard from the `WebView` (async API, then the
/// textarea fallback for `WebViews` without clipboard permission).
pub fn copy_to_clipboard(text: &str) {
    let quoted = serde_json::to_string(text).unwrap_or_else(|_| "\"\"".into());
    document::eval(&format!(
        "(async () => {{ const t = {quoted}; \
         try {{ await navigator.clipboard.writeText(t); return; }} catch (e) {{}} \
         const a = document.createElement('textarea'); a.value = t; a.style.position = 'fixed'; \
         a.style.opacity = '0'; document.body.appendChild(a); a.select(); \
         try {{ document.execCommand('copy'); }} finally {{ a.remove(); }} }})();"
    ));
}

/// Share route body.
#[component]
pub fn ShareScreen() -> Element {
    let toast = use_toast();
    let message = share_message();
    let qr = use_hook(|| qr_svg(SHARE_URL));
    let open = move |url: String| {
        if webbrowser::open(&url).is_err() {
            toast.show("Couldn't open the app", Tone::Danger);
        }
    };
    let wa = whatsapp_url(&message);
    let tg = telegram_url(SHARE_URL, "opennet: the open-source SASTRA student app");
    let copy_text = message.clone();
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Share opennet", back: true } },
            Stack { gap: Space::Md,
                Card {
                    Stack { gap: Space::Md,
                        Text { variant: TextVariant::Heading, "Scan to download" }
                        if let Some(svg) = qr {
                            div {
                                class: "ui-qr",
                                style: "--qr:232px",
                                dangerous_inner_html: "{svg}",
                            }
                        }
                        Text { variant: TextVariant::Caption, muted: true,
                            {SCAN_HINT}
                        }
                    }
                }
                Stack { gap: Space::Sm,
                    Button {
                        label: "Share on WhatsApp",
                        icon: IconName::Message,
                        full_width: true,
                        onclick: move |_| open(wa.clone()),
                    }
                    Button {
                        label: "Share on Telegram",
                        icon: IconName::Share,
                        variant: ButtonVariant::Secondary,
                        full_width: true,
                        onclick: move |_| open(tg.clone()),
                    }
                    Button {
                        label: "Copy link and message",
                        icon: IconName::FileText,
                        variant: ButtonVariant::Secondary,
                        full_width: true,
                        onclick: move |_| {
                            copy_to_clipboard(&copy_text);
                            toast.show("Copied. Paste it in any chat.", Tone::Success);
                        },
                    }
                }
                Section { title: "What your friend gets",
                    Card {
                        div { style: "white-space:pre-line",
                            Text { variant: TextVariant::Body, "{message}" }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_encoded() {
        let wa = whatsapp_url("a b&c\nd");
        assert!(wa.starts_with("https://api.whatsapp.com/send?text="));
        assert!(!wa.contains(' ') && !wa.contains('\n'));
        let tg = telegram_url("https://x/y?z=1", "hi there");
        assert!(tg.starts_with("https://t.me/share/url?url=https%3A%2F%2Fx%2Fy%3Fz%3D1&text="));
    }

    #[test]
    fn message_has_both_links() {
        let m = share_message();
        assert!(m.contains(SHARE_URL) && m.contains(WEBSITE_URL));
    }

    #[test]
    fn qr_renders_svg() {
        let svg = qr_svg(SHARE_URL).unwrap();
        assert!(svg.contains("<svg"));
    }
}
