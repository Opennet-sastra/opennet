//! sastrakit plumbing: the on-device captcha solver, opening the vault and the
//! kit, sign-out, and the remembered register number.

use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use sastrakit::{
    CaptchaImage, CaptchaSolver, KitConfig, OsVault, PortalError, Resource, Sastrakit, SyncOptions,
    Vault, VaultConfig, SYNC_PRIORITY,
};

use super::accounts;
use crate::ui::theme::prefs::data_dir;

/// Resources never pulled by a general sync, only when their screen opens.
/// `HostelLogs` asks the portal for a whole semester of check-ins and is the
/// slowest resource by far.
pub const ON_OPEN_ONLY: [Resource; 1] = [Resource::HostelLogs];

/// Results-page resources (portal page 28: grades, SGPA and CGPA). They
/// change once a semester, when results are published, so general syncs
/// fetch them only while that semester's results are missing.
pub const PER_SEMESTER: [Resource; 2] = [Resource::Grades, Resource::SemesterResults];

/// The first sync after sign-in: everything except [`ON_OPEN_ONLY`].
pub fn login_sync() -> SyncOptions {
    SyncOptions {
        resources: Some(
            SYNC_PRIORITY
                .iter()
                .copied()
                .filter(|r| !ON_OPEN_ONLY.contains(r))
                .collect(),
        ),
        force: false,
    }
}

/// Options for a general sync (pull-to-refresh, "Sync now"): like
/// [`login_sync`], but [`PER_SEMESTER`] only while results are due.
/// `force` also refreshes fresh data.
pub fn general_sync(kit: &Sastrakit, force: bool) -> SyncOptions {
    let current = kit
        .profile()
        .ok()
        .flatten()
        .and_then(|p| p.current_semester);
    let latest = kit.semester_results().ok().and_then(|rows| {
        rows.iter()
            .filter(|r| r.sgpa.is_some())
            .map(|r| r.semester_no)
            .max()
    });
    let due = results_due(current, latest);
    let mut options = login_sync();
    if let Some(list) = options.resources.as_mut() {
        list.retain(|r| due || !PER_SEMESTER.contains(r));
    }
    options.force = force;
    options
}

/// Results are due when the last finished semester (`current - 1`) has no
/// SGPA stored yet. Unknown current semester: due (fetch to find out).
pub fn results_due(current_semester: Option<u8>, latest_with_sgpa: Option<u8>) -> bool {
    let Some(current) = current_semester else {
        return true;
    };
    latest_with_sgpa.unwrap_or(0) < current.saturating_sub(1)
}

const VAULT_SERVICE: &str = "opennet";
const VAULT_ACCOUNT: &str = "default";
const LAST_REG_FILE: &str = "last-reg-no";

/// On-device OCR. Inference is CPU-bound (~25 ms, ~180 ms on the first solve
/// while the model is prepared), so it runs on its own thread instead of
/// blocking the async executor the UI shares. A failed solve becomes
/// `Cancelled`, which sastrakit reports as a login error.
pub struct OcrSolver;

#[async_trait]
impl CaptchaSolver for OcrSolver {
    async fn solve(&self, image: &CaptchaImage, _attempt: u32) -> Result<String, PortalError> {
        let bytes = image.bytes.clone();
        let (tx, rx) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            let _ = tx.send(sastrakit_captcha::solve_captcha_bytes(&bytes));
        });
        rx.await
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
    /// `None` in the demo, which has no real secrets.
    vault: Option<Arc<OsVault>>,
}

/// Opens the OS vault and sastrakit for account slot `slot` (see
/// [`super::accounts`]). Restores a stored account, so `kit.is_logged_in()` is
/// true on a returning launch.
pub fn open_kit(slot: &str) -> Result<KitHandle, String> {
    let base = data_dir().ok_or("The app has no writable data folder on this device.")?;
    let (vault_dir, kit_dir) = accounts::slot_dirs(&base, slot);
    if crate::features::demo::active() {
        return Ok(KitHandle {
            kit: crate::features::demo::open_kit(&kit_dir)?,
            vault: None,
        });
    }
    let vault_account = if slot == accounts::LEGACY_SLOT {
        VAULT_ACCOUNT
    } else {
        slot
    };
    let vault = OsVault::open(VaultConfig {
        service: VAULT_SERVICE.into(),
        account: vault_account.into(),
        data_dir: vault_dir,
    })
    .map_err(|e| format!("Could not open the secure credential store: {e}"))?;
    let vault = Arc::new(vault);
    let sealed: Arc<dyn Vault> = vault.clone();
    let kit = Sastrakit::open(KitConfig::new(kit_dir), sealed, Arc::new(OcrSolver))
        .map_err(|e| format!("Could not open the local database: {e}"))?;
    Ok(KitHandle {
        kit,
        vault: Some(vault),
    })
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
    if let Some(Err(e)) = handle.vault.as_ref().map(|v| v.forget()) {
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

/// Deletes a removed slot's folder (after [`wipe`]). Errors are only logged.
pub fn delete_slot(slot: &str) {
    let Some(root) = data_dir().and_then(|base| accounts::slot_root(&base, slot)) else {
        return;
    };
    if let Err(e) = std::fs::remove_dir_all(&root) {
        if e.kind() != std::io::ErrorKind::NotFound {
            log::warn!("auth: could not delete account folder: {e}");
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn results_due_only_until_last_semester_is_stored() {
        // 5th semester running: 4th-semester results are expected.
        assert!(results_due(Some(5), Some(3)));
        assert!(!results_due(Some(5), Some(4)));
        assert!(results_due(Some(5), None));
        // First semester: nothing published yet.
        assert!(!results_due(Some(1), None));
        // Profile not synced: fetch to find out.
        assert!(results_due(None, Some(4)));
    }
    use super::*;

    /// A 30×10 all-white PNG: decodes, runs the model, reads no text.
    const BLANK_PNG: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x1e, 0x00, 0x00, 0x00, 0x0a, 0x08, 0x00, 0x00, 0x00, 0x00, 0x86,
        0x1c, 0xb1, 0xf3, 0x00, 0x00, 0x00, 0x12, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0xfc,
        0xcf, 0x80, 0x0f, 0x30, 0x31, 0x8c, 0x4a, 0x63, 0x01, 0x00, 0x41, 0x2c, 0x01, 0x13, 0xe3,
        0x1f, 0x5c, 0xbe, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];

    async fn solve(bytes: &[u8]) -> Result<String, PortalError> {
        let image = CaptchaImage {
            bytes: bytes.to_vec(),
        };
        OcrSolver.solve(&image, 1).await
    }

    #[tokio::test]
    async fn unreadable_captchas_cancel_the_login() {
        // Runs the real model on the worker thread; a blank image has no text.
        assert!(matches!(
            solve(BLANK_PNG).await,
            Err(PortalError::Cancelled)
        ));
        assert!(matches!(
            solve(b"not an image").await,
            Err(PortalError::Cancelled)
        ));
    }
}
