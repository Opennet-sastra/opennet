//! The Supabase project compiled into this build, and one shared HTTP client.
//!
//! `SUPABASE_URL` and `SUPABASE_ANON_KEY` are read at **compile time**
//! (`option_env!`), like the release workflow does (docs/releasing.md). The
//! anon key is public by design: every table is protected by row level security.

use std::sync::{Arc, OnceLock};
use std::time::Duration;

/// Project URL (no trailing slash) and anon key.
#[derive(Clone, Debug)]
pub struct SupabaseConfig {
    pub url: String,
    pub anon_key: String,
}

impl SupabaseConfig {
    /// The compiled-in project, or `None` when this build was made without it.
    /// The demo gets an address that can't exist, never the real project.
    pub fn from_build_env() -> Option<Self> {
        if super::demo::active() {
            return Some(Self {
                url: "https://demo.invalid".to_owned(),
                anon_key: "demo".to_owned(),
            });
        }
        let url = option_env!("SUPABASE_URL")?.trim().trim_end_matches('/');
        let anon_key = option_env!("SUPABASE_ANON_KEY")?.trim();
        (!url.is_empty() && !anon_key.is_empty()).then(|| Self {
            url: url.to_owned(),
            anon_key: anon_key.to_owned(),
        })
    }
}

/// Finds no host: every request made with it fails before it leaves the device.
struct NoHosts;

impl reqwest::dns::Resolve for NoHosts {
    fn resolve(&self, _name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        Box::pin(std::future::ready(Err("no network in the demo".into())))
    }
}

/// The demo's client.
fn no_network() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .no_proxy()
            .dns_resolver(Arc::new(NoHosts))
            .build()
            .expect("HTTP client")
    })
}

/// Shared client (connection pool), 15 s timeout. In the demo: one that can't
/// reach anything.
pub fn http() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    if super::demo::active() {
        return no_network();
    }
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            // A blocked address may just stay silent: leave time for `reach`.
            .connect_timeout(Duration::from_secs(6))
            // Phones drop idle connections (sleep, Wi-Fi ↔ mobile data)
            // without telling us; don't reuse one that has sat for long.
            .pool_idle_timeout(Duration::from_secs(20))
            .tcp_keepalive(Duration::from_secs(15))
            .build()
            .expect("HTTP client")
    })
}
