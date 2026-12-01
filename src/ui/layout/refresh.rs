//! Global refresh registry: features register a keyed async refresher; the
//! shell runs them on foreground and pull-to-refresh can run one.

use dioxus::prelude::*;
use std::future::Future;
use std::pin::Pin;

/// Boxed async refresh job.
pub type RefreshFn = std::rc::Rc<dyn Fn() -> Pin<Box<dyn Future<Output = Result<(), String>>>>>;

/// Context value. Copy handle over signals.
#[derive(Clone, Copy, PartialEq)]
pub struct RefreshRegistry {
    /// Keys currently refreshing (drives subtle "updating…" UI).
    pub in_flight: Signal<Vec<&'static str>>,
}

impl RefreshRegistry {
    /// Registers (or replaces) the refresher for `key`. A key marked pending
    /// before registration runs immediately.
    pub fn register(&self, key: &'static str, job: RefreshFn) {
        todo!()
    }
    /// Removes the refresher (call from `use_drop`).
    pub fn unregister(&self, key: &'static str) {
        todo!()
    }
    /// Runs one refresher; concurrent calls for the same key share one run.
    pub async fn refresh(&self, key: &'static str) -> Result<(), String> {
        todo!()
    }
    /// Runs all refreshers concurrently, at most once per `MIN_INTERVAL_SECS`.
    pub async fn refresh_all(&self) {
        todo!()
    }
}

/// Throttle for foreground-triggered refresh.
pub const MIN_INTERVAL_SECS: u64 = 30;

/// Returns the registry from context.
pub fn use_refresh() -> RefreshRegistry {
    todo!()
}
