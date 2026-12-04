//! Internal total out of 50. Formulas in docs/features/internal-marks.md.

use crate::features::internal_marks::model::{
    Component, ComponentKind, CourseKind, InternalTotal, MarkValue,
};

/// Per user spec: max internal = 50.
pub const INTERNAL_MAX: f32 = 50.0;

/// Default recorded max of one mid-term when the portal omits it.
pub const DEFAULT_MID_MAX: f32 = 20.0;

/// Slack so values like 47.499998 (f32 sums) still round as intended.
const EPS: f32 = 1e-4;

/// Scored value of an entered component; `None` when no mark exists yet.
pub(crate) fn entered(c: &Component) -> Option<f32> {
    match c.value {
        MarkValue::Scored(v) => Some(v),
        MarkValue::Absent => Some(0.0),
        MarkValue::NotEntered => None,
    }
}

fn is_mid(c: &Component) -> bool {
    matches!(c.kind, ComponentKind::MidTerm { .. })
}

fn fraction(c: &Component) -> f32 {
    match entered(c) {
        Some(v) if c.max > 0.0 => v / c.max,
        _ => 0.0,
    }
}

/// Round half up (47.5 -> 48, 47.2 -> 47) without going negative.
pub fn round_half_up(value: f32) -> f32 {
    (value.max(0.0) + 0.5 + EPS).floor()
}

/// Theory: best two mid-terms (ranked by fraction scored/max) + assignment component(s).
/// Lab: sum of all counted components. Both capped at `INTERNAL_MAX`; Absent counts 0.
pub fn total(kind: CourseKind, components: &[Component]) -> InternalTotal {
    let mut scored = 0.0_f32;
    let mut max = 0.0_f32;
    let mut complete = true;

    let mut count = |c: &Component| match entered(c) {
        Some(v) => {
            scored += v;
            max += c.max;
        }
        None => complete = false,
    };

    match kind {
        CourseKind::Theory => {
            for c in best_mids(components, 2) {
                count(c);
            }
            for c in components
                .iter()
                .filter(|c| c.kind == ComponentKind::Assignment)
            {
                count(c);
            }
        }
        CourseKind::Lab => {
            for c in components
                .iter()
                .filter(|c| matches!(c.kind, ComponentKind::Practical | ComponentKind::Assignment))
            {
                count(c);
            }
        }
    }

    // A theory mid-term row without a mark also means the total is not final.
    if kind == CourseKind::Theory && components.iter().any(|c| is_mid(c) && entered(c).is_none()) {
        complete = false;
    }
    let max = max.min(INTERNAL_MAX);
    InternalTotal {
        scored: scored.min(max),
        max,
        complete,
    }
}

/// Best `n` mid-terms by scored/max (entered or absent ones only).
pub fn best_mids(components: &[Component], n: usize) -> Vec<&Component> {
    let mut mids: Vec<&Component> = components
        .iter()
        .filter(|c| is_mid(c) && entered(c).is_some())
        .collect();
    // Stable, descending by fraction.
    mids.sort_by(|a, b| {
        fraction(b)
            .partial_cmp(&fraction(a))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    mids.truncate(n);
    mids
}

/// Recorded max per mid-term for this course (first entered mid's max, else default).
pub fn mid_max(components: &[Component]) -> f32 {
    components
        .iter()
        .find(|c| is_mid(c) && entered(c).is_some() && c.max > 0.0)
        .or_else(|| components.iter().find(|c| is_mid(c) && c.max > 0.0))
        .map_or(DEFAULT_MID_MAX, |c| c.max)
}

/// Assignment budget: 50 - 2 * mid_max, never negative.
pub fn assignment_max(mid_max: f32) -> f32 {
    (INTERNAL_MAX - 2.0 * mid_max).max(0.0)
}

/// Mid-term paper mark (out of 50) -> recorded mark: paper * mid_max / 50.
pub fn scale_paper(paper: f32, mid_max: f32) -> f32 {
    paper * mid_max / 50.0
}

/// "43", "7.5": whole numbers without a decimal point, else one decimal.
pub fn format_mark(value: f32) -> String {
    if (value - value.round()).abs() < 0.05 {
        format!("{:.0}", value.round())
    } else {
        format!("{value:.1}")
    }
}

/// Integer internal shown to the user: round-half-up of the total.
pub fn rounded(total: InternalTotal) -> u8 {
    round_half_up(total.scored).min(255.0) as u8
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn comp(kind: ComponentKind, value: MarkValue, max: f32) -> Component {
        Component {
            id: format!("X::{kind:?}"),
            label: String::new(),
            kind,
            value,
            max,
        }
    }

    pub fn mid(n: u8, v: f32, max: f32) -> Component {
        comp(
            ComponentKind::MidTerm { n: Some(n) },
            MarkValue::Scored(v),
            max,
        )
    }

    pub fn assignment(v: f32) -> Component {
        comp(ComponentKind::Assignment, MarkValue::Scored(v), 10.0)
    }

    fn total_of(scored: f32) -> InternalTotal {
        InternalTotal {
            scored,
            max: 50.0,
            complete: true,
        }
    }

    #[test]
    fn best_two_by_fraction_plus_assignment() {
        let cs = vec![
            mid(1, 14.0, 20.0),
            mid(2, 18.0, 20.0),
            mid(3, 10.0, 20.0),
            assignment(9.0),
        ];
        let t = total(CourseKind::Theory, &cs);
        assert_eq!(t.scored, 41.0);
        assert_eq!(t.max, 50.0);
        assert!(t.complete);
    }

    #[test]
    fn ranks_by_fraction_not_raw() {
        // 9/10 = 0.9 beats 15/20 = 0.75 even though raw is lower.
        let cs = vec![mid(1, 15.0, 20.0), mid(2, 9.0, 10.0), mid(3, 12.0, 20.0)];
        let best = best_mids(&cs, 2);
        assert_eq!(best[0].max, 10.0);
        assert_eq!(best[1].value, MarkValue::Scored(15.0));
    }

    #[test]
    fn not_entered_skipped_and_incomplete() {
        let cs = vec![
            mid(1, 14.0, 20.0),
            comp(
                ComponentKind::MidTerm { n: Some(2) },
                MarkValue::NotEntered,
                20.0,
            ),
        ];
        let t = total(CourseKind::Theory, &cs);
        assert_eq!(t.scored, 14.0);
        assert_eq!(t.max, 20.0);
        assert!(!t.complete);
    }

    #[test]
    fn absent_counts_zero() {
        let cs = vec![
            mid(1, 14.0, 20.0),
            comp(
                ComponentKind::MidTerm { n: Some(2) },
                MarkValue::Absent,
                20.0,
            ),
        ];
        let t = total(CourseKind::Theory, &cs);
        assert_eq!(t.scored, 14.0);
        assert_eq!(t.max, 40.0);
    }

    #[test]
    fn lab_sums_and_caps_both_max_and_scored() {
        let cs = vec![
            comp(ComponentKind::Practical, MarkValue::Scored(40.0), 40.0),
            comp(ComponentKind::Assignment, MarkValue::Scored(15.0), 20.0),
        ];
        let t = total(CourseKind::Lab, &cs);
        assert_eq!(t.max, 50.0);
        assert_eq!(t.scored, 50.0);
    }

    #[test]
    fn rounding_half_up() {
        assert_eq!(rounded(total_of(47.5)), 48);
        assert_eq!(rounded(total_of(47.2)), 47);
        assert_eq!(rounded(total_of(0.0)), 0);
    }

    #[test]
    fn formats_marks() {
        assert_eq!(format_mark(43.0), "43");
        assert_eq!(format_mark(7.5), "7.5");
        assert_eq!(format_mark(14.02), "14");
    }

    #[test]
    fn budgets_and_scaling() {
        assert_eq!(assignment_max(20.0), 10.0);
        assert_eq!(assignment_max(30.0), 0.0);
        assert_eq!(scale_paper(40.0, 20.0), 16.0);
        assert_eq!(mid_max(&[]), DEFAULT_MID_MAX);
        assert_eq!(mid_max(&[mid(1, 5.0, 25.0)]), 25.0);
    }
}
