//! sastrakit plumbing: the on-device captcha solver, opening the vault and the
//! kit, sign-out, and the remembered register number.

use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use sastrakit::{
    CaptchaImage, CaptchaSolver, KitConfig, OsVault, PortalError, Sastrakit, Vault, VaultConfig,
};

use crate::ui::theme::prefs::data_dir;

const VAULT_SERVICE: &str = "opennet";
const VAULT_ACCOUNT: &str = "default";
const LAST_REG_FILE: &str = "last-reg-no";

/// On-device OCR. `ort` panics when ONNX Runtime is missing, so contain it; a
/// failed solve becomes `Cancelled`, which sastrakit reports as a login error.
pub struct OcrSolver;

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

/// An open sastrakit plus the vault it seals secrets with. `OsVault::forget`
/// makes the vault unusable, so sign-out drops this and opens a new one.
#[derive(Clone)]
pub struct KitHandle {
    pub kit: Sastrakit,
    vault: Arc<OsVault>,
}

/// Opens the OS vault and sastrakit under the app data dir. Restores a stored
/// account, so `kit.is_logged_in()` is true on a returning launch.
pub fn open_kit() -> Result<KitHandle, String> {
    let base = data_dir().ok_or("The app has no writable data folder on this device.")?;
    let vault = OsVault::open(VaultConfig {
        service: VAULT_SERVICE.into(),
        account: VAULT_ACCOUNT.into(),
        data_dir: base.join("vault"),
    })
    .map_err(|e| format!("Could not open the secure credential store: {e}"))?;
    let vault = Arc::new(vault);
    let sealed: Arc<dyn Vault> = vault.clone();
    let kit = Sastrakit::open(
        KitConfig::new(base.join("sastrakit")),
        sealed,
        Arc::new(OcrSolver),
    )
    .map_err(|e| format!("Could not open the local database: {e}"))?;
    Ok(KitHandle { kit, vault })
}

/// Wipes local data and stored credentials. After this the handle is unusable:
/// call [`open_kit`] again for a fresh one.
pub async fn wipe(handle: &KitHandle) -> Result<(), String> {
    handle
        .kit
        .logout()
        .await
        .map_err(|e| format!("Could not clear local data: {e}"))?;
    // The data is already gone; a key left in the OS store is harmless.
    if let Err(e) = handle.vault.forget() {
        log::warn!("auth: could not delete the vault key: {e}");
    }
    Ok(())
}

fn last_reg_path() -> Option<PathBuf> {
    data_dir().map(|d| d.join(LAST_REG_FILE))
}

/// The register number used for the last sign-in (not secret).
pub fn load_last_reg_no() -> String {
    let text = last_reg_path().and_then(|p| std::fs::read_to_string(p).ok());
    text.unwrap_or_default().trim().to_owned()
}

/// Remembers the register number to prefill next time. Errors are only logged.
pub fn save_last_reg_no(reg_no: &str) {
    let Some(path) = last_reg_path() else { return };
    let result = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&path, reg_no.trim()));
    if let Err(e) = result {
        log::warn!("auth: could not save the register number: {e}");
    }
}
