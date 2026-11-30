//! Pure override rules.

use super::model::{HourKey, OverrideStore, ToggleOutcome};
use crate::features::attendance::model::{DayRecord, HourStatus, LocalDate};

/// OD may be placed on Absent or NotScheduled hours, not Present, not future.
pub fn can_mark_od(raw: HourStatus, date: LocalDate, today: LocalDate) -> bool {
    todo!()
}

/// Manual absent only on NotScheduled hours of past/today dates.
pub fn can_mark_manual_absent(raw: HourStatus, date: LocalDate, today: LocalDate) -> bool {
    todo!()
}

/// Adds or removes an OD mark (records original status); OD and manual
/// absent on the same hour are mutually exclusive.
pub fn toggle_od(
    store: &mut OverrideStore,
    key: HourKey,
    raw: HourStatus,
    now_unix: i64,
    today: LocalDate,
) -> ToggleOutcome {
    todo!()
}

/// Adds or removes a manual absent.
pub fn toggle_manual_absent(
    store: &mut OverrideStore,
    key: HourKey,
    raw: HourStatus,
    now_unix: i64,
    today: LocalDate,
) -> ToggleOutcome {
    todo!()
}

/// True when an OD was placed on a NotScheduled hour that the portal now
/// reports as Present/Absent (the portal value wins; mark shown as superseded).
pub fn is_od_superseded(store: &OverrideStore, key: HourKey, raw_now: HourStatus) -> bool {
    todo!()
}

/// After a refresh: drop manual absents the portal has since posted, keep
/// superseded ODs flagged, drop overrides for dates no longer in the grid's semester.
pub fn reconcile(store: &mut OverrideStore, days: &[DayRecord]) {
    todo!()
}

/// Applies OD / manual-absent flags to the merged grid (sets effective + override_kind).
pub fn apply_to_grid(store: &OverrideStore, days: &mut [DayRecord]) {
    todo!()
}

/// Counts for the absent-dates sheet header: (absent hours, absent days, OD hours).
pub fn absence_counts(days: &[DayRecord]) -> (u32, u32, u32) {
    todo!()
}
