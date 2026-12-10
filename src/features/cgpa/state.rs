//! Reactive CGPA state. Derived from the app-wide `Sastrakit` handle, so a sastrakit
//! sync that updates grades re-renders the screen and the Home tile automatically.

use dioxus::prelude::*;
use sastrakit::{Event, Resource, Sastrakit, SyncOptions};
use tokio::sync::broadcast::error::RecvError;

use super::logic::calculator::{included_credits, included_mix, merge_registered};
use super::logic::combinations::{combinations, mix_for_total};
use super::logic::planner::required_sgpa;
use super::model::{CalcRow, CgpaSnapshot, GradeCombination, RequiredSgpa};
use super::service::{self, Draft};

/// Most combinations the planner lists.
const MAX_COMBINATIONS: usize = 3;

/// Which in-screen tab is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CgpaTab {
    #[default]
    Overview, // hero, SGPA trend, semester timeline, distribution
    Calculator, // running-semester SGPA calculator + planner
}

/// Planner direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PlannerMode {
    #[default]
    Project, // expected SGPA -> projected CGPA
    Required, // target CGPA -> required SGPA (+ grade combinations)
}

/// Handles the CGPA UI reads; `Copy` so sections can take it by value.
#[derive(Clone, Copy, PartialEq)]
pub struct CgpaState {
    pub snapshot: Memo<CgpaSnapshot>,
    pub tab: Signal<CgpaTab>,
    pub expanded_semester: Signal<Option<u32>>,
    pub rows: Signal<Vec<CalcRow>>,
    pub planner_mode: Signal<PlannerMode>,
    pub planner_target: Signal<Option<f32>>,
    pub planner_credits: Signal<Option<u32>>,
    pub required: Memo<Option<RequiredSgpa>>,
    pub combinations: Memo<Vec<GradeCombination>>,
}

/// History the planner builds on: (CGPA, credits earned). Without a CGPA there is no
/// history, so the next semester stands alone.
pub fn history(snapshot: &CgpaSnapshot) -> (f32, u32) {
    match snapshot.cgpa {
        Some(g) => (g, snapshot.credits_earned),
        None => (0.0, 0),
    }
}

/// Next-semester credits: the typed value, else the calculator's included credits.
pub fn next_credits(planner_credits: Option<u32>, rows: &[CalcRow]) -> Option<u32> {
    planner_credits
        .or_else(|| Some(included_credits(rows)))
        .filter(|c| *c > 0)
}

/// Credit mix for the combination search: the calculator's courses when they add up to the
/// planned credits, else a generic split of the planned total.
pub fn planner_mix(planner_credits: Option<u32>, rows: &[CalcRow]) -> Vec<u32> {
    let mix = included_mix(rows);
    let from_rows: u32 = mix.iter().sum();
    match planner_credits {
        Some(total) if total != from_rows => mix_for_total(total),
        _ => mix,
    }
}

/// Create state from the shared portal signal; loads the draft once, saves it on change.
pub fn use_cgpa_state(portal: Sastrakit) -> CgpaState {
    // Bumped whenever sastrakit stores new grades/courses, so memos below re-read the cache.
    let mut version = use_signal(|| 0_u32);
    {
        let kit = portal.clone();
        use_future(move || {
            let kit = kit.clone();
            async move {
                let mut events = kit.subscribe();
                loop {
                    match events.recv().await {
                        Ok(Event::ResourceUpdated { resource, .. })
                            if matches!(
                                resource,
                                Resource::Grades
                                    | Resource::SemesterResults
                                    | Resource::Courses
                                    | Resource::Profile
                            ) =>
                        {
                            version += 1;
                        }
                        Ok(_) | Err(RecvError::Lagged(_)) => {}
                        Err(RecvError::Closed) => break,
                    }
                }
            }
        });
    }

    let snapshot = {
        let kit = portal.clone();
        use_memo(move || {
            version();
            service::snapshot(&kit)
        })
    };

    // Load the draft first; nothing is saved before this has run, so the initial empty
    // state can never overwrite it.
    let draft = use_hook(|| service::load_draft().unwrap_or_default());
    let fresh_rows = {
        let kit = portal.clone();
        move || {
            service::current_semester(&kit)
                .map(|s| service::registered_rows(&kit, s))
                .unwrap_or_default()
        }
    };
    let mut rows = use_signal({
        let fresh_rows = fresh_rows.clone();
        let draft_rows = draft.rows.clone();
        move || merge_registered(&draft_rows, &fresh_rows())
    });
    let planner_mode = use_signal(PlannerMode::default);
    let planner_target = use_signal(|| draft.planner_target);
    let planner_credits = use_signal(|| draft.planner_credits);

    // New registrations from a sync: merge, keeping the user's edits.
    use_effect(move || {
        version();
        let fresh = fresh_rows();
        if fresh.is_empty() {
            return;
        }
        let merged = merge_registered(&rows.peek(), &fresh);
        if merged != *rows.peek() {
            rows.set(merged);
        }
    });

    // Persist edits.
    use_effect(move || {
        service::save_draft(&Draft {
            rows: rows(),
            planner_target: planner_target(),
            planner_credits: planner_credits(),
        });
    });

    let required = use_memo(move || {
        let target = planner_target()?;
        let next = next_credits(planner_credits(), &rows.read())?;
        let (cgpa_now, credits_now) = history(&snapshot.read());
        required_sgpa(cgpa_now, credits_now, target, next)
    });

    let combinations = use_memo(move || {
        if planner_mode() != PlannerMode::Required {
            return Vec::new();
        }
        let Some(RequiredSgpa::Need(sgpa)) = required() else {
            return Vec::new();
        };
        let mix = planner_mix(planner_credits(), &rows.read());
        combinations(sgpa, &mix, MAX_COMBINATIONS)
    });

    CgpaState {
        snapshot,
        tab: use_signal(CgpaTab::default),
        expanded_semester: use_signal(|| None),
        rows,
        planner_mode,
        planner_target,
        planner_credits,
        required,
        combinations,
    }
}

/// Pull-to-refresh: ask sastrakit to sync grades now (it owns retries/priority).
pub async fn refresh() {
    let Some(kit) = try_consume_context::<crate::features::auth::state::AuthState>()
        .and_then(|auth| auth.kit())
    else {
        return;
    };
    let options = SyncOptions::only([
        Resource::Grades,
        Resource::SemesterResults,
        Resource::Courses,
    ]);
    if let Err(e) = crate::core::sync_worker::sync(&kit, options).await {
        log::warn!("cgpa: refresh failed: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::cgpa::model::{Grade, RowSource};

    fn row(id: u64, credits: Option<u32>, included: bool) -> CalcRow {
        CalcRow {
            id,
            code: None,
            name: String::new(),
            credits,
            credits_editable: false,
            grade: Some(Grade::A),
            included,
            source: RowSource::Manual,
            internal_out_of_50: None,
        }
    }

    #[test]
    fn history_without_cgpa_is_empty() {
        let mut s = CgpaSnapshot::default();
        s.credits_earned = 40;
        assert_eq!(history(&s), (0.0, 0));
        s.cgpa = Some(8.2);
        assert_eq!(history(&s), (8.2, 40));
    }

    #[test]
    fn next_credits_prefers_typed_value() {
        let rows = [row(1, Some(4), true), row(2, Some(3), true)];
        assert_eq!(next_credits(None, &rows), Some(7));
        assert_eq!(next_credits(Some(20), &rows), Some(20));
        assert_eq!(next_credits(None, &[]), None);
        assert_eq!(next_credits(Some(0), &rows), None);
    }

    #[test]
    fn mix_uses_rows_unless_total_differs() {
        let rows = [row(1, Some(3), true), row(2, Some(4), true)];
        assert_eq!(planner_mix(None, &rows), vec![4, 3]);
        assert_eq!(planner_mix(Some(7), &rows), vec![4, 3]);
        assert_eq!(planner_mix(Some(6), &rows), vec![3, 3]);
        assert_eq!(planner_mix(Some(8), &[]), vec![3, 3, 2]);
    }
}
