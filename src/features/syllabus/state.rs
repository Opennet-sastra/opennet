//! Reactive state, provided once app-wide so Settings can show usage and the
//! background pass can update badges without the screen being open.

use dioxus::prelude::*;

use super::logic::matching;
use super::logic::status::{status_of, Transfers};
use super::model::{Course, NetworkKind, StoragePolicy, StorageUsage, SyllabusKey, SyllabusRow};
use super::service::{OpenTarget, SyllabusError, SyllabusService};

/// Loading lifecycle of the course list.
#[derive(Clone, Debug, PartialEq)]
pub enum LoadState {
    /// First load, no cached index and no stored files.
    Loading,
    /// Rows to show; `refreshing` = index refresh in flight.
    Ready {
        refreshing: bool,
        last_error: Option<SyllabusError>,
    },
    /// Failed with nothing cached or stored.
    Failed(SyllabusError),
}

/// App-wide syllabus state.
#[derive(Clone, Copy, PartialEq)]
pub struct SyllabusState {
    pub load: Signal<LoadState>,
    pub rows: Signal<Vec<SyllabusRow>>,
    pub transfers: Signal<Transfers>,
    pub usage: Signal<StorageUsage>,
    pub policy: Signal<StoragePolicy>,
}

/// One row per current course (matched to the index), then the index rows
/// that match no course.
fn build_rows(service: &SyllabusService, transfers: &Transfers) -> Vec<SyllabusRow> {
    let manifest = service.manifest();
    let (pairs, extra) =
        matching::match_courses(&service.current_courses(), &service.cached_index());
    let extra = extra.into_iter().map(|r| {
        let course = Course {
            code: r.course_code.clone().unwrap_or_default(),
            name: r.title.clone(),
            ..Course::default()
        };
        (false, course, Some(r))
    });
    pairs
        .into_iter()
        .map(|(c, r)| (true, c, r))
        .chain(extra)
        .map(|(is_current, course, remote)| {
            let key = remote.as_ref().map_or_else(
                || matching::key_for(Some(&course.code), &course.name),
                |r| r.key.clone(),
            );
            let stored = manifest.entries.get(&key);
            SyllabusRow {
                is_current,
                status: status_of(&key, stored, remote.as_ref(), transfers),
                retention: stored.map(|e| e.retention),
                // No marks/timetable source of Theory/Lab is wired yet: no badge.
                kind: matching::kind_for(&course.code, &[]),
                key,
                course,
                remote,
            }
        })
        .collect()
}

/// Builds the state, paints from the manifest + cached index immediately,
/// then refreshes and runs `sync_offline` in the background.
pub fn use_syllabus_provider(service: SyllabusService) -> SyllabusState {
    let state = SyllabusState {
        load: use_signal(|| LoadState::Loading),
        rows: use_signal(Vec::new),
        transfers: use_signal(Transfers::default),
        usage: use_signal(StorageUsage::default),
        policy: use_signal(|| service.policy()),
    };
    use_context_provider(|| service.clone());
    use_context_provider(|| state);

    use_hook(move || {
        state.sync_views(&service);
        let mut load = state.load;
        load.set(LoadState::Ready {
            refreshing: true,
            last_error: None,
        });
        spawn(async move {
            let mut last_error = service.index(false).await.err();
            // No network-kind signal from sastrakit yet (S5): assume unmetered;
            // failed downloads are logged and retried on the next pass.
            if let Err(e) = service.sync_offline(NetworkKind::Unmetered).await {
                last_error = last_error.or(Some(e));
            }
            state.sync_views(&service);
            load.set(LoadState::Ready {
                refreshing: false,
                last_error,
            });
        });
    });
    state
}

/// Reads the provided state.
pub fn use_syllabus() -> SyllabusState {
    use_context::<SyllabusState>()
}

impl SyllabusState {
    fn service() -> Option<SyllabusService> {
        try_consume_context::<SyllabusService>()
    }

    /// Recomputes rows, usage and policy from the service.
    fn sync_views(self, service: &SyllabusService) {
        let (mut rows, mut usage, mut policy) = (self.rows, self.usage, self.policy);
        rows.set(build_rows(service, &self.transfers.peek()));
        usage.set(service.usage());
        policy.set(service.policy());
    }

    /// Pull-to-refresh: index refresh, then the offline pass.
    pub fn refresh(&self) {
        let Some(service) = Self::service() else {
            return;
        };
        let state = *self;
        let mut load = state.load;
        load.set(LoadState::Ready {
            refreshing: true,
            last_error: None,
        });
        spawn(async move {
            let mut last_error = service.index(true).await.err();
            if let Err(e) = service.sync_offline(NetworkKind::Unmetered).await {
                last_error = last_error.or(Some(e));
            }
            state.sync_views(&service);
            load.set(LoadState::Ready {
                refreshing: false,
                last_error,
            });
        });
    }

    /// Resolves a local file for the viewer (downloads if needed and online).
    pub async fn open(&self, key: SyllabusKey) -> Result<OpenTarget, SyllabusError> {
        let Some(service) = Self::service() else {
            return Err(SyllabusError::Storage("syllabus store unavailable".into()));
        };
        let result = service.open(&key).await;
        self.sync_views(&service);
        result
    }

    /// Toggles "Keep offline".
    pub fn set_pinned(&self, key: SyllabusKey, pinned: bool) {
        let Some(service) = Self::service() else {
            return;
        };
        let state = *self;
        spawn(async move {
            if let Err(e) = service.set_pinned(&key, pinned).await {
                log::warn!("syllabus: pin change failed: {e:?}");
            }
            state.sync_views(&service);
        });
    }

    /// Manual download / retry / update for one row.
    pub fn download(&self, key: SyllabusKey) {
        let Some(service) = Self::service() else {
            return;
        };
        let state = *self;
        let mut transfers = state.transfers;
        spawn(async move {
            let Some(remote) = service.cached_index().into_iter().find(|r| r.key == key) else {
                transfers.write().failed.insert(key, "Not on portal".into());
                state.sync_views(&service);
                return;
            };
            transfers.write().failed.remove(&key);
            transfers.write().progress.insert(key.clone(), (0, None));
            let progress_key = key.clone();
            let result = service
                .download(
                    &remote,
                    super::model::Retention::Cached,
                    move |got, total| {
                        transfers
                            .write()
                            .progress
                            .insert(progress_key.clone(), (got, total));
                    },
                )
                .await;
            {
                let mut t = transfers.write();
                t.progress.remove(&key);
                if let Err(e) = result {
                    t.failed.insert(key, format!("{e:?}"));
                }
            }
            state.sync_views(&service);
        });
    }

    /// Settings actions.
    pub fn set_policy(&self, policy: StoragePolicy) {
        let Some(service) = Self::service() else {
            return;
        };
        if let Err(e) = service.set_policy(policy) {
            log::warn!("syllabus: saving policy failed: {e:?}");
        }
        self.sync_views(&service);
    }
    pub fn clear_cached(&self) {
        let Some(service) = Self::service() else {
            return;
        };
        if let Err(e) = service.clear_cached() {
            log::warn!("syllabus: clearing cache failed: {e:?}");
        }
        self.sync_views(&service);
    }
    pub fn remove_all(&self) {
        let Some(service) = Self::service() else {
            return;
        };
        if let Err(e) = service.remove_all() {
            log::warn!("syllabus: removing files failed: {e:?}");
        }
        self.sync_views(&service);
    }
}
