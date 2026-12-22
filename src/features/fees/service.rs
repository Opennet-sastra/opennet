//! Thin read-only facade over sastrakit for fees. sastrakit owns fetching and
//! persistence: fee dues arrive with the normal sync, payment receipts are
//! fetched only when the Fees screen opens (`fetch_receipts`). This service
//! reads the stored data as a `FeeSnapshot`, turns sastrakit's `ResourceUpdated`
//! events into `FeeUpdate`s, and persists the toast ledger in a small file.
//! No parsing, no scraping, no UI here.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use sastrakit::{Event, FeeDueView, Freshness, ReceiptView, Resource, Sastrakit, SyncOptions};
use tokio::sync::broadcast::{error::RecvError, Receiver};

use super::change::{ChangeKey, NotifyLedger};
use super::model::{
    DemandStatus, FeeCategory, FeeDate, FeeDemand, FeeId, FeeSnapshot, FeeSource, Paise, Receipt,
    ReceiptId,
};

/// Official payment portal; opened in the system browser, never a webview.
pub const PAYMENT_PORTAL_URL: &str = "https://webstream.sastra.edu/sastrapwi/";

/// Fee resources that arrive with the normal sync.
const DUE_RESOURCES: [Resource; 2] = [Resource::FeeDuesSastra, Resource::FeeDuesHostel];

/// Errors shown to the user (banner copy lives in `ui::banners`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FeeError {
    NotSupportedYet,
    SessionExpired,
    /// Network/portal down; cached snapshot stays visible.
    Offline,
    /// Portal markup changed for one source.
    Parse(FeeSource),
}

/// One update pushed by sastrakit after it stores a new fee snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct FeeUpdate {
    /// Monotonic per-user sequence; acknowledged once handled.
    pub seq: u64,
    /// Snapshot before this update (`None` on first-ever fetch).
    pub previous: Option<FeeSnapshot>,
    pub current: FeeSnapshot,
}

/// App-facing fee reader.
#[derive(Clone)]
pub struct FeeService {
    sync: Sastrakit,
    events: Arc<tokio::sync::Mutex<Receiver<Event>>>,
    /// Last snapshot handed out (as `current` of an update, or the initial read).
    last: Arc<Mutex<Option<FeeSnapshot>>>,
    seq: Arc<AtomicU64>,
}

impl FeeService {
    /// Wraps the app-wide `Sastrakit` from context.
    pub fn new(sync: Sastrakit) -> Self {
        let events = Arc::new(tokio::sync::Mutex::new(sync.subscribe()));
        let service = Self {
            sync,
            events,
            last: Arc::new(Mutex::new(None)),
            seq: Arc::new(AtomicU64::new(0)),
        };
        service.remember(service.cached());
        service
    }

    fn remember(&self, snapshot: Option<FeeSnapshot>) -> Option<FeeSnapshot> {
        if let Ok(mut last) = self.last.lock() {
            return std::mem::replace(&mut *last, snapshot);
        }
        None
    }

    /// Last persisted snapshot, shown instantly on launch/offline. `None`
    /// until sastrakit has synced any fee resource.
    pub fn cached(&self) -> Option<FeeSnapshot> {
        read(&self.sync)
    }

    /// Waits for the next stored change to a fee resource and returns it with
    /// the snapshot that was current before. Unchanged content never wakes this.
    pub async fn next_update(&self) -> Result<FeeUpdate, FeeError> {
        let mut events = self.events.lock().await;
        loop {
            match events.recv().await {
                Ok(Event::ResourceUpdated {
                    resource, changes, ..
                }) if is_fee_resource(resource) && !changes.unchanged => {
                    let Some(current) = self.cached() else {
                        continue;
                    };
                    let previous = self.remember(Some(current.clone()));
                    if previous.as_ref() == Some(&current) {
                        continue;
                    }
                    let seq = self.seq.fetch_add(1, Ordering::Relaxed) + 1;
                    return Ok(FeeUpdate {
                        seq,
                        previous,
                        current,
                    });
                }
                Ok(Event::CredentialsInvalid) => return Err(FeeError::SessionExpired),
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return Err(FeeError::Offline),
            }
        }
    }

    /// Tell sastrakit update `seq` was handled. sastrakit has no durable update
    /// queue yet, so there is nothing to acknowledge; changes made while the app
    /// was closed are covered by the baseline snapshot instead.
    pub fn acknowledge(&self, seq: u64) {
        log::debug!("fees: update {seq} handled");
    }

    /// Fetches payment receipts. Called once when the Fees screen opens: the
    /// receipts pages are not part of the general sync.
    pub async fn fetch_receipts(&self) -> Result<(), FeeError> {
        self.run(SyncOptions::only([Resource::PaymentReceipts]))
            .await
    }

    /// Ask sastrakit to refresh dues and receipts now (pull-to-refresh); the
    /// result is stored and announced through `next_update`.
    pub async fn request_refresh(&self) -> Result<(), FeeError> {
        self.run(SyncOptions::only([
            Resource::FeeDuesSastra,
            Resource::FeeDuesHostel,
            Resource::PaymentReceipts,
        ]))
        .await
    }

    async fn run(&self, options: SyncOptions) -> Result<(), FeeError> {
        let report = crate::core::sync_worker::sync(&self.sync, options)
            .await
            .map_err(|e| match e {
                sastrakit::Error::NotLoggedIn => FeeError::SessionExpired,
                _ => FeeError::Offline,
            })?;
        match report.failed.iter().find(|(r, _)| is_fee_resource(*r)) {
            Some((_, kind)) => Err(map_kind(*kind)),
            None => Ok(()),
        }
    }

    /// Latest per-source error, if the last attempt failed.
    pub fn last_error(&self) -> Option<FeeError> {
        let status = self.sync.sync_status().ok()?;
        status
            .iter()
            .filter(|s| is_fee_resource(s.resource) && s.freshness == Freshness::Failed)
            .find_map(|s| {
                Some(match s.last_status.as_deref() {
                    Some("SessionExpired" | "InvalidCredentials") => FeeError::SessionExpired,
                    Some("LayoutChanged" | "Parse") => FeeError::Parse(source_of(s.resource)),
                    _ => FeeError::Offline,
                })
            })
    }

    /// Toast ledger, stored in a small file next to the app's other settings.
    pub fn load_ledger(&self) -> NotifyLedger {
        let Some(path) = self.ledger_path() else {
            return NotifyLedger::default();
        };
        let text = std::fs::read_to_string(path).unwrap_or_default();
        parse_ledger(&text)
    }

    /// Persist the toast ledger.
    pub fn save_ledger(&self, ledger: &NotifyLedger) {
        let Some(path) = self.ledger_path() else {
            log::warn!("fees: no data dir; ledger not saved");
            return;
        };
        let result = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&path, render_ledger(ledger)));
        if let Err(e) = result {
            log::warn!("fees: could not save ledger: {e}");
        }
    }

    fn ledger_path(&self) -> Option<std::path::PathBuf> {
        let student = self.sync.student_id()?;
        Some(crate::ui::theme::prefs::data_dir()?.join(format!("fee-ledger-{}", student.0)))
    }
}

fn is_fee_resource(r: Resource) -> bool {
    DUE_RESOURCES.contains(&r) || r == Resource::PaymentReceipts
}

fn source_of(r: Resource) -> FeeSource {
    match r {
        Resource::FeeDuesHostel => FeeSource::Hostel,
        Resource::PaymentReceipts => FeeSource::Receipts,
        _ => FeeSource::Campus,
    }
}

fn map_kind(kind: sastrakit::ErrorKind) -> FeeError {
    use sastrakit::ErrorKind as K;
    match kind {
        K::SessionExpired | K::InvalidCredentials | K::Auth => FeeError::SessionExpired,
        K::Unsupported => FeeError::NotSupportedYet,
        _ => FeeError::Offline,
    }
}

fn category_of(label: Option<&str>) -> FeeCategory {
    match label.map(str::to_ascii_lowercase).as_deref() {
        Some("tuition") => FeeCategory::Tuition,
        Some("hostel") => FeeCategory::Hostel,
        Some("mess") => FeeCategory::Mess,
        Some("exam") => FeeCategory::Exam,
        _ => FeeCategory::Other,
    }
}

fn date_of(d: Option<chrono::NaiveDate>) -> Option<FeeDate> {
    use chrono::Datelike;
    let d = d?;
    Some(FeeDate {
        year: u16::try_from(d.year()).ok()?,
        month: u8::try_from(d.month()).ok()?,
        day: u8::try_from(d.day()).ok()?,
    })
}

/// A demand with its outstanding amount; fully paid rows are not demands.
fn demand_from_view(v: &FeeDueView) -> Option<FeeDemand> {
    let outstanding = v.amount_paise.saturating_sub(v.paid_paise.unwrap_or(0));
    if outstanding <= 0 {
        return None;
    }
    let status = match v.status.as_deref().map(str::to_ascii_lowercase).as_deref() {
        Some(s) if s.contains("process") || s.contains("verif") => DemandStatus::Processing,
        Some(s) if s.contains("waive") => DemandStatus::Waived,
        _ => DemandStatus::Pending,
    };
    Some(FeeDemand {
        id: FeeId(v.demand_key.clone()),
        source: if v.source.as_deref() == Some("hostel") {
            FeeSource::Hostel
        } else {
            FeeSource::Campus
        },
        category: category_of(v.category.as_deref()),
        title: v.fee_type.clone(),
        amount: Paise(outstanding),
        due: date_of(v.due_date),
        status,
    })
}

fn receipt_from_view(v: &ReceiptView) -> Receipt {
    Receipt {
        id: ReceiptId(v.receipt_no.clone()),
        date: date_of(v.paid_on),
        particulars: v
            .fee_type
            .clone()
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| "Payment".to_string()),
        category: category_of(v.category.as_deref()),
        amount: Paise(v.amount_paise),
    }
}

/// Ledger file: first line `baselined=0|1`, then `<unix>\t<key>` per entry.
fn render_ledger(ledger: &NotifyLedger) -> String {
    let mut out = format!("baselined={}\n", u8::from(ledger.baselined));
    for (key, at) in &ledger.seen {
        out.push_str(&format!("{at}\t{}\n", key.0));
    }
    out
}

fn parse_ledger(text: &str) -> NotifyLedger {
    let mut ledger = NotifyLedger::default();
    for line in text.lines() {
        if let Some(flag) = line.strip_prefix("baselined=") {
            ledger.baselined = flag.trim() == "1";
        } else if let Some((at, key)) = line.split_once('\t') {
            if let Ok(at) = at.parse::<i64>() {
                ledger.seen.push((ChangeKey(key.to_string()), at));
            }
        }
    }
    ledger
}

/// Open the payment portal in the system browser.
pub fn open_payment_portal() -> Result<(), String> {
    webbrowser::open(PAYMENT_PORTAL_URL).map_err(|e| format!("Could not open the browser: {e}"))
}

/// The persisted fee snapshot (also read by the background fee reminder);
/// `None` until sastrakit has synced any fee resource.
pub fn read(sync: &Sastrakit) -> Option<FeeSnapshot> {
    let view = sync.fees().ok()?;
    let status = sync.sync_status().ok()?;
    let fee_status = |r: Resource| status.iter().find(|s| s.resource == r);
    let mut fresh_sources = Vec::new();
    let mut fetched_at = 0_i64;
    let mut ever_synced = false;
    for (resource, source) in [
        (Resource::FeeDuesSastra, FeeSource::Campus),
        (Resource::FeeDuesHostel, FeeSource::Hostel),
        (Resource::PaymentReceipts, FeeSource::Receipts),
    ] {
        let Some(s) = fee_status(resource) else {
            continue;
        };
        if let Some(at) = s.last_success_at {
            ever_synced = true;
            fetched_at = fetched_at.max(at);
            if s.freshness != Freshness::Failed {
                fresh_sources.push(source);
            }
        }
    }
    if !ever_synced && view.dues.is_empty() && view.receipts.is_empty() {
        return None;
    }
    Some(FeeSnapshot {
        demands: view.dues.iter().filter_map(demand_from_view).collect(),
        receipts: view.receipts.iter().map(receipt_from_view).collect(),
        fresh_sources,
        fetched_at_unix: fetched_at,
    })
}

/// Today's IST date (the only clock read in the feature).
pub fn today_ist() -> super::model::FeeDate {
    use chrono::Datelike;
    let ist = chrono::FixedOffset::east_opt(5 * 3600 + 1800).map_or_else(
        || chrono::Utc::now().date_naive(),
        |tz| chrono::Utc::now().with_timezone(&tz).date_naive(),
    );
    date_of(Some(ist)).unwrap_or(FeeDate {
        year: u16::try_from(ist.year()).unwrap_or(2000),
        month: 1,
        day: 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ledger_round_trips() {
        let ledger = NotifyLedger {
            seen: vec![
                (ChangeKey("amt:a:5".into()), 10),
                (ChangeKey("rcpt:9".into()), 20),
            ],
            baselined: true,
        };
        assert_eq!(parse_ledger(&render_ledger(&ledger)), ledger);
        assert_eq!(parse_ledger(""), NotifyLedger::default());
    }

    #[test]
    fn paid_rows_are_not_demands() {
        let mut v = FeeDueView {
            demand_key: "k".into(),
            source: Some("hostel".into()),
            category: Some("mess".into()),
            fee_type: "Mess".into(),
            academic_year: None,
            amount_paise: 1000,
            paid_paise: Some(400),
            due_date: None,
            status: None,
            semester: None,
        };
        let d = demand_from_view(&v).expect("outstanding");
        assert_eq!(d.amount, Paise(600));
        assert_eq!(d.source, FeeSource::Hostel);
        assert_eq!(d.category, FeeCategory::Mess);
        v.paid_paise = Some(1000);
        assert!(demand_from_view(&v).is_none());
    }
}
