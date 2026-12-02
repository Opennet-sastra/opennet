//! TEMPORARY sastrakit smoke test: log in, sync, show what came back.
//!
//! Replaces the placeholder sign-in screen until the real auth feature is built on
//! `sastrakit`. The vault below is NOT encryption — test builds only.

use std::sync::Arc;

use async_trait::async_trait;
use dioxus::prelude::*;
use sastrakit::{
    CaptchaImage, CaptchaSolver, KitConfig, PortalError, Sastrakit, Sealed, SyncOptions, Vault,
    VaultError,
};

use crate::ui::layout::{Route, Screen, TopBar};
use crate::ui::primitives::{Button, ButtonVariant};

/// Test-only "vault": XOR, so the password is not stored as plain text. Not encryption.
struct TestVault;

impl Vault for TestVault {
    fn encrypt(&self, plaintext: &[u8]) -> Result<Sealed, VaultError> {
        Ok(Sealed {
            ciphertext: plaintext.iter().map(|b| b ^ 0x5A).collect(),
            nonce: Vec::new(),
            key_alias: "opennet-test-insecure".into(),
        })
    }

    fn decrypt(&self, sealed: &Sealed) -> Result<Vec<u8>, VaultError> {
        Ok(sealed.ciphertext.iter().map(|b| b ^ 0x5A).collect())
    }
}

/// On-device OCR. `ort` panics when ONNX Runtime is missing, so contain it.
struct OcrSolver;

#[async_trait]
impl CaptchaSolver for OcrSolver {
    async fn solve(&self, image: &CaptchaImage, _attempt: u32) -> Result<String, PortalError> {
        let bytes = image.bytes.clone();
        std::panic::catch_unwind(move || sastrakit_captcha::solve_captcha_bytes(&bytes))
            .ok()
            .and_then(Result::ok)
            .ok_or(PortalError::Cancelled)
    }
}

fn open_kit() -> Result<Sastrakit, String> {
    let dir = crate::ui::theme::prefs::data_dir()
        .ok_or("no app data dir")?
        .join("sastrakit");
    Sastrakit::open(
        KitConfig::new(dir),
        Arc::new(TestVault),
        Arc::new(OcrSolver),
    )
    .map_err(|e| e.to_string())
}

/// One line per resource: name, status, rows.
#[allow(clippy::map_unwrap_or)] // pre-existing; newer clippy flags it
fn status_lines(kit: &Sastrakit) -> Vec<(String, String, String)> {
    kit.sync_status()
        .map(|rows| {
            rows.into_iter()
                .map(|s| {
                    (
                        s.resource.as_str().to_string(),
                        s.last_status.unwrap_or_else(|| "never".into()),
                        s.row_count.map_or_else(|| "-".into(), |n| n.to_string()),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

#[component]
pub fn KitTest() -> Element {
    let mut reg = use_signal(String::new);
    let mut pw = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut message = use_signal(String::new);
    let mut rows = use_signal(Vec::<(String, String, String)>::new);

    // Show whatever is already stored (offline-first) on open.
    use_hook(move || {
        if let Ok(kit) = open_kit() {
            if kit.is_logged_in() {
                message.set("Signed in (cached). Tap Sync to refresh.".into());
            }
            rows.set(status_lines(&kit));
        }
    });

    let run = move |_| {
        busy.set(true);
        message.set("Logging in and syncing… (about a minute)".into());
        spawn(async move {
            let result = async {
                let kit = open_kit()?;
                if !kit.is_logged_in() {
                    kit.login(reg().trim(), &pw())
                        .await
                        .map_err(|e| format!("login failed: {e}"))?;
                }
                let report = kit
                    .sync(SyncOptions::default())
                    .await
                    .map_err(|e| format!("sync failed: {e}"))?;
                rows.set(status_lines(&kit));
                Ok::<_, String>(format!(
                    "Sync done: {} updated, {} failed, {} skipped",
                    report.updated.len(),
                    report.failed.len(),
                    report.skipped.len()
                ))
            }
            .await;
            message.set(result.unwrap_or_else(|e| e));
            busy.set(false);
        });
    };

    let logout = move |_| {
        spawn(async move {
            if let Ok(kit) = open_kit() {
                let _ = kit.logout().await;
            }
            rows.set(Vec::new());
            message.set("Logged out, local data wiped.".into());
        });
    };

    rsx! {
        Screen {
            header: rsx! { TopBar { title: "sastrakit test" } },
            div { style: "display:flex;flex-direction:column;gap:8px;padding:12px",
                input { placeholder: "Register number", value: "{reg}", oninput: move |e| reg.set(e.value()) }
                input { r#type: "password", placeholder: "Password", value: "{pw}", oninput: move |e| pw.set(e.value()) }
                Button { label: "Log in & sync", full_width: true, disabled: busy(), onclick: run }
                Button { label: "Log out (wipe)", variant: ButtonVariant::Secondary, full_width: true, onclick: logout }
                Button {
                    label: "Continue to app",
                    variant: ButtonVariant::Secondary,
                    full_width: true,
                    onclick: move |_| { navigator().replace(Route::Home {}); },
                }
                p { "{message}" }
                table { style: "width:100%;font-size:13px",
                    tr { th { "resource" } th { "status" } th { "rows" } }
                    for (name, status, count) in rows() {
                        tr { td { "{name}" } td { "{status}" } td { "{count}" } }
                    }
                }
            }
        }
    }
}
