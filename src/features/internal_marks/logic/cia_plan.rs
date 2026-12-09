//! "What do I need on the next mid-term to reach internal T?"

use super::totals::{assignment_max, entered, mid_max, round_half_up};
use crate::features::internal_marks::model::{Component, ComponentKind, NextCia};

/// Number of mid-terms a theory course has (3; best two count).
pub const MIDS_PER_COURSE: usize = 3;

const EPS: f32 = 1e-4;

/// Entered mid-term marks (absent = 0), best first.
fn written_mids(components: &[Component]) -> Vec<f32> {
    let mut v: Vec<f32> = components
        .iter()
        .filter(|c| matches!(c.kind, ComponentKind::MidTerm { .. }))
        .filter_map(entered)
        .collect();
    v.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    v
}

/// Assignment mark: the portal's when any is entered, else the user's input
/// clamped to the budget (0 when neither exists).
fn assignment_mark(components: &[Component], input: Option<f32>, mid: f32) -> f32 {
    let portal: Vec<f32> = components
        .iter()
        .filter(|c| c.kind == ComponentKind::Assignment)
        .filter_map(entered)
        .collect();
    if portal.is_empty() {
        input.unwrap_or(0.0).clamp(0.0, assignment_max(mid))
    } else {
        portal.iter().sum()
    }
}

/// Required next paper mark for internal target `target` (integer, rounded total):
/// need x >= target - 0.5 - other - assignment (x recorded scale), then
/// paper = ceil(x * 50 / mid_max). `assignment` overrides a missing assignment mark.
pub fn next_cia(components: &[Component], target: u8, assignment: Option<f32>) -> NextCia {
    let m = mid_max(components);
    let a = assignment_mark(components, assignment, m);
    let mids = written_mids(components);
    let need = f32::from(target) - 0.5 - a;

    let x = match mids.as_slice() {
        [] => need / 2.0,
        [m1] => need - m1,
        [m1, m2] => {
            let x = need - m1;
            if x <= *m2 + EPS {
                return NextCia::Achieved;
            }
            x
        }
        [m1, m2, ..] => {
            return if round_half_up(m1 + m2 + a) >= f32::from(target) {
                NextCia::Achieved
            } else {
                NextCia::NoneLeft
            };
        }
    };

    let paper = (x * 50.0 / m - EPS).ceil();
    if paper <= 0.0 {
        NextCia::Achieved
    } else if paper > 50.0 {
        NextCia::Unreachable
    } else {
        NextCia::Need { paper: paper as u8 }
    }
}

/// Highest integer internal reachable if every remaining paper scores 50/50.
pub fn max_reachable(components: &[Component], assignment: Option<f32>) -> u8 {
    let m = mid_max(components);
    let a = assignment_mark(components, assignment, m);
    let mut mids = written_mids(components);
    for _ in mids.len()..MIDS_PER_COURSE {
        mids.push(m);
    }
    mids.sort_by(|x, y| y.partial_cmp(x).unwrap_or(std::cmp::Ordering::Equal));
    let best: f32 = mids.iter().take(2).sum();
    round_half_up(best + a).min(50.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::internal_marks::logic::totals::tests::{assignment, comp, mid};
    use crate::features::internal_marks::model::MarkValue;

    #[test]
    fn zero_written_assumes_two_equal_papers() {
        // target 40, A = 9: x = (39.5 - 9) / 2 = 15.25 -> P = ceil(38.125) = 39.
        let cs = vec![assignment(9.0)];
        assert_eq!(next_cia(&cs, 40, None), NextCia::Need { paper: 39 });
    }

    #[test]
    fn one_written() {
        // x = 40 - 0.5 - 16 - 9 = 14.5 -> P = ceil(36.25) = 37.
        let cs = vec![mid(1, 16.0, 20.0), assignment(9.0)];
        assert_eq!(next_cia(&cs, 40, None), NextCia::Need { paper: 37 });
    }

    #[test]
    fn two_written_achieved_or_needs_more() {
        let done = vec![mid(1, 18.0, 20.0), mid(2, 16.0, 20.0), assignment(9.0)];
        // 18 + 16 + 9 = 43 >= 39.5
        assert_eq!(next_cia(&done, 40, None), NextCia::Achieved);
        // target 45: x = 44.5 - 18 - 9 = 17.5 -> P = ceil(43.75) = 44.
        assert_eq!(next_cia(&done, 45, None), NextCia::Need { paper: 44 });
        assert_eq!(next_cia(&done, 50, None), NextCia::Unreachable);
    }

    #[test]
    fn three_written() {
        let cs = vec![
            mid(1, 18.0, 20.0),
            mid(2, 16.0, 20.0),
            mid(3, 10.0, 20.0),
            assignment(9.0),
        ];
        assert_eq!(next_cia(&cs, 43, None), NextCia::Achieved);
        assert_eq!(next_cia(&cs, 44, None), NextCia::NoneLeft);
    }

    #[test]
    fn user_assignment_input_used_only_when_portal_has_none() {
        let cs = vec![mid(1, 16.0, 20.0)];
        // A clamped to 10: x = 39.5 - 16 - 10 = 13.5 -> P = 34.
        assert_eq!(next_cia(&cs, 40, Some(99.0)), NextCia::Need { paper: 34 });
        let with_portal = vec![mid(1, 16.0, 20.0), assignment(5.0)];
        assert_eq!(
            next_cia(&with_portal, 40, Some(10.0)),
            next_cia(&with_portal, 40, None)
        );
    }

    #[test]
    fn absent_mid_counts_as_zero_written() {
        let cs = vec![
            comp(
                ComponentKind::MidTerm { n: Some(1) },
                MarkValue::Absent,
                20.0,
            ),
            mid(2, 16.0, 20.0),
        ];
        // two written (16, 0): x = 39.5 - 16 - 0 = 23.5 > 0 -> P = ceil(58.75) > 50.
        assert_eq!(next_cia(&cs, 40, None), NextCia::Unreachable);
    }

    #[test]
    fn max_reachable_assumes_full_marks() {
        let cs = vec![mid(1, 10.0, 20.0), assignment(8.0)];
        // best two: 20 + 20 (two remaining), + 8 = 48.
        assert_eq!(max_reachable(&cs, None), 48);
    }
}
