//! sastrakit on the demo's database, without a network and without the OS
//! key store.

use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use sastrakit::storage::Sealed;
use sastrakit::{
    CaptchaImage, CaptchaSolver, HttpClient, HttpRequest, HttpResponse, KitConfig, PortalError,
    Registry, Sastrakit, Vault, VaultError,
};

/// Opens the demo's sastrakit in `dir`: no page to sync, no way out.
pub fn open_kit(dir: &Path) -> Result<Sastrakit, String> {
    let config = KitConfig {
        http: Some(Arc::new(NoNetwork)),
        registry: Registry::empty(),
        ..KitConfig::new(dir)
    };
    Sastrakit::open(config, Arc::new(PlainVault), Arc::new(NoSolver))
        .map_err(|e| format!("Could not open the demo database: {e}"))
}

/// Refuses every request.
pub(super) struct NoNetwork;

#[async_trait]
impl HttpClient for NoNetwork {
    async fn send(&self, _request: HttpRequest) -> Result<HttpResponse, PortalError> {
        Err(PortalError::Network {
            context: "the demo".into(),
            detail: "no network in the demo".into(),
        })
    }
}

struct NoSolver;

#[async_trait]
impl CaptchaSolver for NoSolver {
    async fn solve(&self, _image: &CaptchaImage, _attempt: u32) -> Result<String, PortalError> {
        Err(PortalError::Cancelled)
    }
}

/// Keeps the demo's made-up "secrets" as they are, so the demo adds nothing
/// to the device's key store.
pub struct PlainVault;

impl Vault for PlainVault {
    fn encrypt(&self, plaintext: &[u8]) -> Result<Sealed, VaultError> {
        Ok(Sealed {
            ciphertext: plaintext.to_vec(),
            nonce: Vec::new(),
            key_alias: "demo".into(),
        })
    }

    fn decrypt(&self, sealed: &Sealed) -> Result<Vec<u8>, VaultError> {
        Ok(sealed.ciphertext.clone())
    }
}
