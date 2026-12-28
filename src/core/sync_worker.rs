//! Portal syncs off the UI thread.
//!
//! `spawn`ed Dioxus tasks are polled on the UI thread, so a sastrakit sync
//! started from a screen used to parse every portal page there: while it ran
//! (seconds, for a full refresh) taps, scrolling and pull-to-refresh froze.
//! [`sync`] runs it on one long-lived worker thread with its own runtime
//! instead and hands back the report. sastrakit's events still reach the
//! screens' subscriptions (its broadcast channel works across threads).

use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;

use sastrakit::{Sastrakit, SyncOptions, SyncReport};
use tokio::sync::{mpsc, oneshot};

type Job = Box<dyn FnOnce() -> Pin<Box<dyn Future<Output = ()>>> + Send>;

/// The worker's queue; `None` when its thread could not start.
fn queue() -> Option<&'static mpsc::UnboundedSender<Job>> {
    static QUEUE: OnceLock<Option<mpsc::UnboundedSender<Job>>> = OnceLock::new();
    QUEUE
        .get_or_init(|| {
            let (tx, mut rx) = mpsc::unbounded_channel::<Job>();
            let started = std::thread::Builder::new()
                .name("opennet-sync".into())
                .spawn(move || {
                    let runtime = match tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                    {
                        Ok(rt) => rt,
                        Err(e) => {
                            log::error!("sync worker: no runtime: {e}");
                            return;
                        }
                    };
                    // Jobs run side by side (a screen's sync need not wait
                    // for a full refresh); each is local to this thread.
                    let local = tokio::task::LocalSet::new();
                    local.block_on(&runtime, async move {
                        while let Some(job) = rx.recv().await {
                            tokio::task::spawn_local(job());
                        }
                    });
                });
            match started {
                Ok(_) => Some(tx),
                Err(e) => {
                    log::error!("sync worker: could not start: {e}");
                    None
                }
            }
        })
        .as_ref()
}

/// Runs the future `make` builds on the worker thread and hands back its
/// output (here, if the worker is unavailable). `None` if the job died.
async fn on_worker<T, F, Fut>(make: F) -> Option<T>
where
    F: FnOnce() -> Fut + Send + 'static,
    Fut: Future<Output = T> + 'static,
    T: Send + 'static,
{
    let (tx, rx) = oneshot::channel();
    let job: Job = Box::new(move || {
        Box::pin(async move {
            let _ = tx.send(make().await);
        })
    });
    match queue() {
        Some(queue) => {
            if let Err(mpsc::error::SendError(job)) = queue.send(job) {
                job().await;
            }
        }
        None => job().await,
    }
    rx.await.ok()
}

/// `kit.sync(options)` on the worker thread. The demo's data is always
/// up to date, so there it reports success without asking anyone.
pub async fn sync(kit: &Sastrakit, options: SyncOptions) -> sastrakit::Result<SyncReport> {
    if super::demo::active() {
        return Ok(SyncReport {
            updated: options
                .resources
                .unwrap_or_else(|| sastrakit::SYNC_PRIORITY.to_vec()),
            ..SyncReport::default()
        });
    }
    let (job_kit, job_options) = (kit.clone(), options.clone());
    match on_worker(move || async move { job_kit.sync(job_options).await }).await {
        Some(result) => result,
        None => kit.sync(options).await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn jobs_run_on_the_worker_side_by_side() {
        let name = on_worker(|| async { std::thread::current().name().map(str::to_owned) }).await;
        assert_eq!(name.flatten().as_deref(), Some("opennet-sync"));

        // The first job waits for the second: run one after the other, they
        // would never finish.
        let (tx, rx) = oneshot::channel::<u8>();
        let first = on_worker(move || async move { rx.await.unwrap_or(0) });
        let second = on_worker(move || async move { tx.send(7).is_ok() });
        let both = async { tokio::join!(first, second) };
        let (got, sent) = tokio::time::timeout(std::time::Duration::from_secs(5), both)
            .await
            .expect("jobs ran one at a time");
        assert_eq!((got, sent), (Some(7), Some(true)));
    }
}
