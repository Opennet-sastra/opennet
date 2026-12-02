//! Loading the public-website data (updates, curriculum, faculty, calendar).

// `AppState` is a bundle of signal handles; async tasks need their own copy.
#![allow(clippy::large_types_passed_by_value)]

use dioxus::prelude::*;
use sastrakit_legacy::SyncService;

use super::AppState;

/// Fetch public data. `refresh` = user pressed "Refresh" (different messages,
/// and open detail pages are closed so they never show stale data).
pub async fn load_public(svc: SyncService, app: AppState, refresh: bool) {
    let AppState {
        mut public,
        mut public_loading,
        mut public_status,
        ..
    } = app;
    public_loading.set(true);
    public_status.set(
        if refresh {
            "Refreshing public information..."
        } else {
            "Loading public information..."
        }
        .into(),
    );

    match svc.refresh_public().await {
        Ok(()) => {
            public.set(svc.get_public_data());
            if refresh {
                app.clear_drilldowns();
            }
            public_status.set(
                if refresh {
                    "Public information refreshed successfully."
                } else {
                    "Public information loaded."
                }
                .into(),
            );
        }
        Err(err) => public_status.set(if refresh {
            format!("Public refresh failed: {err}")
        } else {
            format!("Failed to load public information: {err}")
        }),
    }
    public_loading.set(false);
}
