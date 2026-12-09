//! Global refresh registry: features register a keyed async refresher; the
//! shell runs them on foreground and pull-to-refresh can run one.

use dioxus::prelude::*;
use std::future::Future;
use std::pin::Pin;
use std::time::{Duration, Instant};
use tokio::sync::oneshot;

/// Boxed async refresh job.
pub type RefreshFn = std::rc::Rc<dyn Fn() -> Pin<Box<dyn Future<Output = Result<(), String>>>>>;

/// Context value. Copy handle over signals.
#[derive(Clone, Copy, PartialEq)]
pub struct RefreshRegistry {
    /// Keys currently refreshing (drives subtle "updating…" UI).
    pub in_flight: Signal<Vec<&'static str>>,
    jobs: Signal<Vec<(&'static str, RefreshFn)>>,
    /// Keys refreshed before their refresher existed.
    pending: Signal<Vec<&'static str>>,
    /// Callers waiting on an in-flight run of the same key.
    waiters: Signal<Vec<(&'static str, oneshot::Sender<Result<(), String>>)>>,
    last_all: Signal<Option<Instant>>,
}

impl RefreshRegistry {
    /// Creates an empty registry (provided once by the app root).
    pub fn new() -> Self {
        Self {
            in_flight: Signal::new(Vec::new()),
            jobs: Signal::new(Vec::new()),
            pending: Signal::new(Vec::new()),
            waiters: Signal::new(Vec::new()),
            last_all: Signal::new(None),
        }
    }

    /// Registers (or replaces) the refresher for `key`. A key marked pending
    /// before registration runs immediately.
    pub fn register(&self, key: &'static str, job: RefreshFn) {
        let mut jobs = self.jobs;
        let mut pending = self.pending;
        {
            let mut jobs = jobs.write();
            jobs.retain(|(k, _)| *k != key);
            jobs.push((key, job));
        }
        let was_pending = pending.peek().contains(&key);
        if was_pending {
            pending.write().retain(|k| *k != key);
            let this = *self;
            spawn(async move {
                let _ = this.refresh(key).await;
            });
        }
    }

    /// Removes the refresher (call from `use_drop`).
    pub fn unregister(&self, key: &'static str) {
        let mut jobs = self.jobs;
        jobs.write().retain(|(k, _)| *k != key);
    }

    /// Runs one refresher; concurrent calls for the same key share one run.
    pub async fn refresh(&self, key: &'static str) -> Result<(), String> {
        let mut in_flight = self.in_flight;
        let mut waiters = self.waiters;
        let mut pending = self.pending;
        if in_flight.peek().contains(&key) {
            let (tx, rx) = oneshot::channel();
            waiters.write().push((key, tx));
            return rx.await.unwrap_or(Ok(()));
        }
        let job = self
            .jobs
            .peek()
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, j)| j.clone());
        let Some(job) = job else {
            let mut p = pending.write();
            if !p.contains(&key) {
                p.push(key);
            }
            return Ok(());
        };
        in_flight.write().push(key);
        let result = job().await;
        in_flight.write().retain(|k| *k != key);
        let mut w = waiters.write();
        let mut i = 0;
        while i < w.len() {
            if w[i].0 == key {
                let (_, tx) = w.remove(i);
                let _ = tx.send(result.clone());
            } else {
                i += 1;
            }
        }
        result
    }

    /// Runs all refreshers concurrently, at most once per `MIN_INTERVAL_SECS`.
    pub async fn refresh_all(&self) {
        let mut last_all = self.last_all;
        let due = last_all
            .peek()
            .is_none_or(|t| t.elapsed() >= Duration::from_secs(MIN_INTERVAL_SECS));
        if !due {
            return;
        }
        *last_all.write() = Some(Instant::now());
        let keys: Vec<&'static str> = self.jobs.peek().iter().map(|(k, _)| *k).collect();
        let this = *self;
        for k in keys {
            spawn(async move {
                let _ = this.refresh(k).await;
            });
        }
    }
}

impl Default for RefreshRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Throttle for foreground-triggered refresh.
pub const MIN_INTERVAL_SECS: u64 = 30;

/// Returns the registry from context (provided by the app root).
pub fn use_refresh() -> RefreshRegistry {
    use_hook(|| {
        try_consume_context::<RefreshRegistry>()
            .unwrap_or_else(|| dioxus::core::provide_root_context(RefreshRegistry::new()))
    })
}
