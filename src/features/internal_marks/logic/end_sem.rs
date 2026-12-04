//! End-semester marks needed per grade, given the internal total.

use super::totals::round_half_up;
use crate::features::internal_marks::model::targets::THRESHOLDS;
use crate::features::internal_marks::model::{EndSemTarget, GradeThreshold};

/// Overall % = internal(/50) + end_sem(/100) / 2.
pub fn overall(internal: f32, end_sem: f32) -> f32 {
    internal + end_sem / 2.0
}

/// Needed end-sem (/100) for one threshold: 2 * (min_total - round_half_up(internal)) (matches the official lookup table), clamped 0..=100.
pub fn target(internal: f32, threshold: GradeThreshold) -> EndSemTarget {
    let raw = 2.0 * (threshold.min_total - round_half_up(internal));
    EndSemTarget {
        grade: threshold.grade,
        required: raw.clamp(0.0, 100.0).ceil() as u8,
        attainable: raw <= 100.0,
        secured: raw <= 0.0,
    }
}

/// Targets for every grade in `THRESHOLDS` order.
pub fn targets(internal: f32) -> Vec<EndSemTarget> {
    THRESHOLDS.iter().map(|t| target(internal, *t)).collect()
}

/// Best grade still attainable (first attainable target), if any.
pub fn best_attainable(internal: f32) -> Option<&'static str> {
    targets(internal)
        .into_iter()
        .find(|t| t.attainable)
        .map(|t| t.grade)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Official table row: internal -> end-sem for S, A+, A, B, C, D (None = unattainable).
    fn row(internal: f32) -> Vec<Option<u8>> {
        targets(internal)
            .into_iter()
            .map(|t| t.attainable.then_some(t.required))
            .collect()
    }

    #[test]
    fn matches_official_table() {
        let n = None;
        let s = Some;
        assert_eq!(row(0.0), vec![n, n, n, n, n, s(100)]);
        assert_eq!(row(5.0), vec![n, n, n, n, s(100), s(90)]);
        assert_eq!(row(16.0), vec![n, n, n, s(100), s(78), s(68)]);
        assert_eq!(row(25.0), vec![n, n, s(100), s(82), s(60), s(50)]);
        assert_eq!(row(36.0), vec![n, s(100), s(78), s(60), s(38), s(28)]);
        assert_eq!(row(41.0), vec![s(100), s(90), s(68), s(50), s(28), s(18)]);
        assert_eq!(row(47.0), vec![s(88), s(78), s(56), s(38), s(16), s(6)]);
    }

    #[test]
    fn rounds_internal_half_up_and_flags_secured() {
        // 47.5 behaves as 48.
        assert_eq!(target(47.5, THRESHOLDS[5]).required, 4);
        let t = target(50.0, THRESHOLDS[5]);
        assert!(t.secured && t.attainable && t.required == 0);
    }

    #[test]
    fn overall_and_best() {
        assert_eq!(overall(40.0, 80.0), 80.0);
        assert_eq!(best_attainable(0.0), Some("D"));
        assert_eq!(best_attainable(41.0), Some("S"));
    }
}
