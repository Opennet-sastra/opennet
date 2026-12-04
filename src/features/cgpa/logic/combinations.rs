//! Grade combinations reaching a target SGPA for a given credit mix.
//!
//! Combinations never suggest F: the scale used is D (5) up to S (10), so a low target
//! simply yields "D everywhere" rather than advising a failure.

use std::cmp::Ordering;

use super::grade::{points, step};
use crate::features::cgpa::model::{
    CombinationRow, CombinationStrategy, Grade, GradeCombination,
};

/// Grades the search may hand out, worst first.
const LADDER: [Grade; 6] = [
    Grade::D,
    Grade::C,
    Grade::B,
    Grade::A,
    Grade::APlus,
    Grade::S,
];

const STRATEGIES: [CombinationStrategy; 3] = [
    CombinationStrategy::Balanced,
    CombinationStrategy::HeavyFirst,
    CombinationStrategy::LightFirst,
];

/// Slack when turning `target * credits` into whole points (float noise only).
const EPS: f32 = 1e-3;

/// Multiset of course credits for next semester, e.g. [4, 4, 3, 3, 2]; zeros dropped.
/// Sorted heaviest first.
pub fn credit_mix(credits: &[u32]) -> Vec<u32> {
    let mut mix: Vec<u32> = credits.iter().copied().filter(|c| *c > 0).collect();
    mix.sort_unstable_by(|a, b| b.cmp(a));
    mix
}

/// A plausible mix for a bare credit total (no course list): courses of 3 credits plus the
/// remainder as one smaller course.
pub fn mix_for_total(total: u32) -> Vec<u32> {
    let mut mix = vec![3; (total / 3) as usize];
    if total % 3 > 0 {
        mix.push(total % 3);
    }
    mix
}

fn grade_points(grade: &Grade) -> u32 {
    points(grade).map_or(0, u32::from)
}

/// Course indices (into the heaviest-first `mix`) in the order a strategy hands out grades.
fn order(len: usize, strategy: CombinationStrategy) -> Vec<usize> {
    match strategy {
        CombinationStrategy::HeavyFirst => (0..len).collect(),
        CombinationStrategy::LightFirst => (0..len).rev().collect(),
        CombinationStrategy::Balanced => {
            let (mut lo, mut hi) = (0_usize, len);
            let mut out = Vec::with_capacity(len);
            let mut heavy = true;
            while lo < hi {
                if heavy {
                    out.push(lo);
                    lo += 1;
                } else {
                    hi -= 1;
                    out.push(hi);
                }
                heavy = !heavy;
            }
            out
        }
    }
}

/// One combination for `strategy`: greedy smallest grade >= remaining ideal points,
/// then tighten (downgrade while still >= target). `None` if even all-S misses target.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn combination(
    target_sgpa: f32,
    mix: &[u32],
    strategy: CombinationStrategy,
) -> Option<GradeCombination> {
    let mut mix: Vec<u32> = mix.iter().copied().filter(|c| *c > 0).collect();
    mix.sort_unstable_by(|a, b| b.cmp(a));
    let total_credits: u32 = mix.iter().sum();
    if total_credits == 0 || !target_sgpa.is_finite() || target_sgpa > 10.0 {
        return None;
    }
    // Whole points needed over the whole semester.
    let need = (target_sgpa * total_credits as f32 - EPS).ceil().max(0.0) as u32;
    if need > 10 * total_credits {
        return None;
    }

    let order = order(mix.len(), strategy);
    let mut grades: Vec<Grade> = vec![Grade::D; mix.len()];
    let mut assigned = 0_u32;
    let mut remaining_credits = total_credits;
    for &i in &order {
        let still_needed = i64::from(need) - i64::from(assigned);
        let pick = LADDER
            .iter()
            .find(|g| {
                // points >= still_needed / remaining_credits, in whole numbers
                i64::from(grade_points(g)) * i64::from(remaining_credits) >= still_needed
            })
            .unwrap_or(&Grade::S)
            .clone();
        assigned += mix[i] * grade_points(&pick);
        remaining_credits -= mix[i];
        grades[i] = pick;
    }
    if assigned < need {
        return None;
    }

    // Tighten: take a step down wherever the total stays on target; repeat until stable.
    let mut changed = true;
    while changed {
        changed = false;
        for &i in &order {
            let Some(lower) = step(&grades[i], false).filter(|g| *g != Grade::F) else {
                continue;
            };
            let loss = mix[i] * (grade_points(&grades[i]) - grade_points(&lower));
            if assigned - loss >= need {
                assigned -= loss;
                grades[i] = lower;
                changed = true;
            }
        }
    }

    Some(build(&mix, &grades, total_credits, assigned))
}

fn build(mix: &[u32], grades: &[Grade], total_credits: u32, points_total: u32) -> GradeCombination {
    let mut rows: Vec<CombinationRow> = Vec::new();
    for (credits, grade) in mix.iter().zip(grades) {
        match rows
            .iter_mut()
            .find(|r| r.credits == *credits && r.grade == *grade)
        {
            Some(r) => r.count += 1,
            None => rows.push(CombinationRow {
                credits: *credits,
                grade: grade.clone(),
                count: 1,
            }),
        }
    }
    rows.sort_by(|a, b| {
        b.credits
            .cmp(&a.credits)
            .then(grade_points(&b.grade).cmp(&grade_points(&a.grade)))
    });
    #[allow(clippy::cast_precision_loss)]
    let achieved_sgpa = points_total as f32 / total_credits as f32;
    GradeCombination {
        rows,
        total_credits,
        achieved_sgpa,
    }
}

/// Up to `max` distinct combinations across all strategies, closest to target first.
pub fn combinations(target_sgpa: f32, mix: &[u32], max: usize) -> Vec<GradeCombination> {
    let mut out: Vec<GradeCombination> = Vec::new();
    for strategy in STRATEGIES {
        if let Some(c) = combination(target_sgpa, mix, strategy) {
            if !out.iter().any(|o| o.rows == c.rows) {
                out.push(c);
            }
        }
    }
    // Stable: ties keep strategy order.
    out.sort_by(|a, b| {
        a.achieved_sgpa
            .partial_cmp(&b.achieved_sgpa)
            .unwrap_or(Ordering::Equal)
    });
    out.truncate(max);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total_points(c: &GradeCombination) -> u32 {
        c.rows
            .iter()
            .map(|r| r.count * r.credits * grade_points(&r.grade))
            .sum()
    }

    fn course_count(c: &GradeCombination) -> u32 {
        c.rows.iter().map(|r| r.count).sum()
    }

    #[test]
    fn credit_mix_drops_zeros_and_sorts_desc() {
        assert_eq!(credit_mix(&[3, 0, 4, 2, 4, 0]), vec![4, 4, 3, 2]);
        assert!(credit_mix(&[]).is_empty());
        assert!(credit_mix(&[0, 0]).is_empty());
    }

    #[test]
    fn mix_for_total_splits_into_threes() {
        assert_eq!(mix_for_total(0), Vec::<u32>::new());
        assert_eq!(mix_for_total(9), vec![3, 3, 3]);
        assert_eq!(mix_for_total(10), vec![3, 3, 3, 1]);
        assert_eq!(mix_for_total(2), vec![2]);
    }

    #[test]
    fn every_strategy_meets_the_target() {
        let mix = [4, 4, 3, 3, 2];
        for strategy in STRATEGIES {
            for target in [5.0_f32, 6.5, 7.25, 8.0, 8.5, 9.0, 9.6, 10.0] {
                let c = combination(target, &mix, strategy)
                    .unwrap_or_else(|| panic!("{strategy:?} {target}"));
                assert_eq!(c.total_credits, 16);
                assert_eq!(course_count(&c), 5);
                assert!(
                    c.achieved_sgpa + 1e-4 >= target,
                    "{strategy:?} {target}: got {}",
                    c.achieved_sgpa
                );
                assert_eq!(total_points(&c) as f32 / 16.0, c.achieved_sgpa);
            }
        }
    }

    #[test]
    fn result_is_tight_no_course_can_be_lowered() {
        let mix = [4, 4, 3, 3, 2];
        for strategy in STRATEGIES {
            let target = 8.2;
            let c = combination(target, &mix, strategy).expect("reachable");
            let need = (target * 16.0 - EPS).ceil() as u32;
            for r in &c.rows {
                let Some(lower) = step(&r.grade, false).filter(|g| *g != Grade::F) else {
                    continue;
                };
                let loss = r.credits * (grade_points(&r.grade) - grade_points(&lower));
                assert!(
                    total_points(&c) - loss < need,
                    "{strategy:?}: {r:?} could drop to {lower:?}"
                );
            }
        }
    }

    #[test]
    fn all_s_is_the_only_way_to_a_ten() {
        let c = combination(10.0, &[4, 3, 3], CombinationStrategy::Balanced).expect("reachable");
        assert_eq!(
            c.rows,
            vec![
                CombinationRow {
                    credits: 4,
                    grade: Grade::S,
                    count: 1
                },
                CombinationRow {
                    credits: 3,
                    grade: Grade::S,
                    count: 2
                },
            ]
        );
        assert!((c.achieved_sgpa - 10.0).abs() < 1e-6);
    }

    #[test]
    fn unreachable_target_gives_nothing() {
        assert!(combination(10.5, &[4, 4], CombinationStrategy::Balanced).is_none());
        assert!(combinations(10.5, &[4, 4], 3).is_empty());
        assert!(combination(f32::NAN, &[4], CombinationStrategy::Balanced).is_none());
    }

    #[test]
    fn empty_mix_gives_nothing() {
        assert!(combination(8.0, &[], CombinationStrategy::HeavyFirst).is_none());
        assert!(combination(8.0, &[0, 0], CombinationStrategy::HeavyFirst).is_none());
        assert!(combinations(8.0, &[], 3).is_empty());
    }

    #[test]
    fn low_targets_never_suggest_failing() {
        let c = combination(2.0, &[4, 3], CombinationStrategy::Balanced).expect("reachable");
        assert!(c.rows.iter().all(|r| r.grade == Grade::D));
        assert!((c.achieved_sgpa - 5.0).abs() < 1e-6);
        let c = combination(0.0, &[3], CombinationStrategy::LightFirst).expect("reachable");
        assert_eq!(c.rows[0].grade, Grade::D);
    }

    #[test]
    fn single_course_picks_the_smallest_sufficient_grade() {
        let c = combination(8.5, &[4], CombinationStrategy::Balanced).expect("reachable");
        assert_eq!(c.rows.len(), 1);
        assert_eq!(c.rows[0].grade, Grade::APlus);
        let c = combination(8.0, &[4], CombinationStrategy::Balanced).expect("reachable");
        assert_eq!(c.rows[0].grade, Grade::A);
    }

    #[test]
    fn rows_group_equal_courses_and_are_sorted() {
        let c = combination(8.0, &[3, 4, 3, 4], CombinationStrategy::HeavyFirst).expect("ok");
        let mut sorted = c.rows.clone();
        sorted.sort_by(|a, b| {
            b.credits
                .cmp(&a.credits)
                .then(grade_points(&b.grade).cmp(&grade_points(&a.grade)))
        });
        assert_eq!(c.rows, sorted);
        // No (credits, grade) pair repeats.
        for (i, a) in c.rows.iter().enumerate() {
            for b in &c.rows[i + 1..] {
                assert!(!(a.credits == b.credits && a.grade == b.grade));
            }
        }
        assert_eq!(course_count(&c), 4);
    }

    #[test]
    fn input_order_does_not_matter() {
        let a = combinations(8.4, &[2, 4, 3, 4, 3], 3);
        let b = combinations(8.4, &[4, 4, 3, 3, 2], 3);
        assert_eq!(a, b);
    }

    #[test]
    fn combinations_are_distinct_limited_and_closest_first() {
        let list = combinations(8.3, &[4, 4, 3, 3, 2], 3);
        assert!(!list.is_empty() && list.len() <= 3);
        for (i, a) in list.iter().enumerate() {
            assert!(a.achieved_sgpa + 1e-4 >= 8.3);
            for b in &list[i + 1..] {
                assert_ne!(a.rows, b.rows);
            }
        }
        assert!(list
            .windows(2)
            .all(|w| w[0].achieved_sgpa <= w[1].achieved_sgpa));
        assert_eq!(combinations(8.3, &[4, 4, 3, 3, 2], 1).len(), 1);
        assert!(combinations(8.3, &[4, 4, 3, 3, 2], 0).is_empty());
    }

    #[test]
    fn exact_integer_targets_are_met_exactly() {
        // 16 credits * 8.0 = 128 points exactly.
        let c = combination(8.0, &[4, 4, 3, 3, 2], CombinationStrategy::Balanced).expect("ok");
        assert_eq!(total_points(&c), 128);
    }
}
