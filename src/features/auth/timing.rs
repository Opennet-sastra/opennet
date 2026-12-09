//! TEMPORARY: per-resource sync timings, to find what makes sync slow. Shown
//! on the Sync status screen and logged. Remove once the sync plan is settled.
//!
//! sastrakit syncs one resource at a time, so the time between two events is
//! the time of the resource that just finished (including the portal
//! client's 0.5–0.8 s pause before each request).

use std::sync::Mutex;
use std::time::Instant;

use sastrakit::Event;

/// One finished resource.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub resource: String,
    pub ok: bool,
    pub ms: u128,
}

/// The last sync of more than one resource, plus the last sign-in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    pub login_ms: Option<u128>,
    pub entries: Vec<Entry>,
    pub total_ms: Option<u128>,
}

struct Live {
    started: Instant,
    last: Instant,
    entries: Vec<Entry>,
}

static REPORT: Mutex<Option<Report>> = Mutex::new(None);
static LIVE: Mutex<Option<Live>> = Mutex::new(None);

/// The latest report (a running sync shows what has finished so far).
pub fn report() -> Report {
    let mut report = REPORT
        .lock()
        .ok()
        .and_then(|r| r.clone())
        .unwrap_or_default();
    if let Some(live) = LIVE.lock().ok().as_ref().and_then(|l| l.as_ref()) {
        report.entries.clone_from(&live.entries);
        report.total_ms = None;
    }
    report
}

/// Records how long `login` took (captcha included).
pub fn record_login(ms: u128) {
    log::info!("sync-timing: login {ms} ms");
    if let Ok(mut r) = REPORT.lock() {
        r.get_or_insert_with(Report::default).login_ms = Some(ms);
    }
}

/// Feeds one sastrakit event. Single-resource syncs (a screen refreshing its
/// own data) are ignored so they don't replace the full report.
pub fn on_event(event: &Event) {
    let Ok(mut live) = LIVE.lock() else { return };
    match event {
        Event::SyncStarted { resources } if resources.len() > 1 => {
            let now = Instant::now();
            *live = Some(Live {
                started: now,
                last: now,
                entries: Vec::new(),
            });
        }
        Event::ResourceUpdated { resource, .. } | Event::ResourceFailed { resource, .. } => {
            if let Some(l) = live.as_mut() {
                let now = Instant::now();
                let ms = now.duration_since(l.last).as_millis();
                let ok = matches!(event, Event::ResourceUpdated { .. });
                log::info!("sync-timing: {resource} {ms} ms ok={ok}");
                l.entries.push(Entry {
                    resource: resource.as_str().to_owned(),
                    ok,
                    ms,
                });
                l.last = now;
            }
        }
        Event::SyncFinished(_) => {
            if let Some(l) = live.take() {
                let total = l.started.elapsed().as_millis();
                log::info!("sync-timing: total {total} ms");
                if let Ok(mut r) = REPORT.lock() {
                    let r = r.get_or_insert_with(Report::default);
                    r.entries = l.entries;
                    r.total_ms = Some(total);
                }
            }
        }
        _ => {}
    }
}
