//! Target planner math. C = credits, G = GPA. See docs/features/cgpa.md.

use super::attempts::latest_per_course;
use super::grade::points;
use crate::features::cgpa::model::{Projection, RequiredSgpa, SemesterResult};

/// Slack for float noise when comparing against the 10-point ceiling.
const EPS: f32 = 1e-4;

/// New CGPA after a semester: (G_now*C_now + sgpa*C_next) / (C_now + C_next).
/// `None` when C_now + C_next == 0.
#[allow(clippy::cast_precision_loss)]
pub fn projected_cgpa(
    cgpa_now: f32,
    credits_now: u32,
    sgpa_next: f32,
    credits_next: u32,
) -> Option<Projection> {
    let total = credits_now.checked_add(credits_next)?;
    if total == 0 {
        return None;
    }
    let cgpa = (cgpa_now * credits_now as f32 + sgpa_next * credits_next as f32) / total as f32;
    Some(Projection {
        cgpa,
        total_credits: total,
    })
}

/// SGPA needed next semester for target T: (T*(C_now+C_next) - G_now*C_now) / C_next,
/// classified into AlreadySecured / Need / Unreachable. `None` when C_next == 0 or T outside 0..=10.
#[allow(clippy::cast_precision_loss)]
pub fn required_sgpa(
    cgpa_now: f32,
    credits_now: u32,
    target: f32,
    credits_next: u32,
) -> Option<RequiredSgpa> {
    if credits_next == 0 || !(0.0..=10.0).contains(&target) {
        return None;
    }
    let total = credits_now.checked_add(credits_next)? as f32;
    let required = (target * total - cgpa_now * credits_now as f32) / credits_next as f32;
    if required <= 0.0 {
        Some(RequiredSgpa::AlreadySecured)
    } else if required <= 10.0 + EPS {
        Some(RequiredSgpa::Need(required.min(10.0)))
    } else {
        let best = projected_cgpa(cgpa_now, credits_now, 10.0, credits_next)?;
        Some(RequiredSgpa::Unreachable {
            best_possible: best.cgpa,
        })
    }
}

/// CGPA if one past semester's SGPA were replaced (what-if on a semester):
/// recomputes from the other semesters' (sgpa, credits) plus (new_sgpa, new_credits).
/// Weights are the GPA-bearing credits of each semester's counted attempts.
#[allow(clippy::cast_precision_loss)]
pub fn cgpa_replacing(
    semesters: &[SemesterResult],
    semester: u32,
    new_sgpa: f32,
    new_credits: u32,
) -> Option<f32> {
    let mut points_sum = new_sgpa * new_credits as f32;
    let mut credits_sum = new_credits as f32;
    for s in semesters.iter().filter(|s| s.semester != semester) {
        let counted = latest_per_course(&s.attempts);
        let credits: u32 = counted
            .iter()
            .filter(|a| a.credits > 0 && points(&a.grade).is_some())
            .map(|a| a.credits)
            .sum();
        if let (Some(g), true) = (s.computed_sgpa, credits > 0) {
            points_sum += g * credits as f32;
            credits_sum += credits as f32;
        }
    }
    (credits_sum > 0.0).then(|| points_sum / credits_sum)
}

/// Highest CGPA reachable after `remaining_credits` more credits all at grade S.
pub fn best_reachable(cgpa_now: f32, credits_now: u32, remaining_credits: u32) -> Option<f32> {
    projected_cgpa(cgpa_now, credits_now, 10.0, remaining_credits).map(|p| p.cgpa)
}

#[cfg(test)]
mod tests {
    use super::super::attempts::test_util::att;
    use super::super::gpa::semesters;
    use super::*;

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "{a} != {b}");
    }

    fn proj(g: f32, cn: u32, s: f32, cx: u32) -> Projection {
        projected_cgpa(g, cn, s, cx).expect("projection")
    }

    #[test]
    fn projection_blends_by_credits() {
        let p = proj(8.0, 60, 9.0, 20);
        close(p.cgpa, (8.0 * 60.0 + 9.0 * 20.0) / 80.0);
        assert_eq!(p.total_credits, 80);
    }

    #[test]
    fn projection_without_history_is_the_sgpa() {
        close(proj(0.0, 0, 7.5, 24).cgpa, 7.5);
    }

    #[test]
    fn projection_with_no_credits_is_none() {
        assert_eq!(projected_cgpa(8.0, 0, 9.0, 0), None);
        close(proj(8.0, 10, 9.0, 0).cgpa, 8.0);
    }

    #[test]
    fn required_sgpa_is_the_inverse_of_projection() {
        let Some(RequiredSgpa::Need(r)) = required_sgpa(8.0, 60, 8.5, 20) else {
            panic!("expected Need");
        };
        close(r, (8.5 * 80.0 - 8.0 * 60.0) / 20.0);
        close(proj(8.0, 60, r, 20).cgpa, 8.5);
    }

    #[test]
    fn already_secured_when_required_is_not_positive() {
        // (6*80 - 9*60) / 20 = -3: even an SGPA of 0 keeps CGPA >= 6.
        assert_eq!(
            required_sgpa(9.0, 60, 6.0, 20),
            Some(RequiredSgpa::AlreadySecured)
        );
        // Exactly 0 needed.
        assert_eq!(
            required_sgpa(8.0, 20, 4.0, 20),
            Some(RequiredSgpa::AlreadySecured)
        );
    }

    #[test]
    fn unreachable_reports_best_possible() {
        let Some(RequiredSgpa::Unreachable { best_possible }) = required_sgpa(7.0, 60, 9.5, 20)
        else {
            panic!("expected Unreachable");
        };
        close(best_possible, (7.0 * 60.0 + 10.0 * 20.0) / 80.0);
    }

    #[test]
    fn exactly_ten_is_reachable() {
        // (8 * 20 + 10 * 20) / 40 = 9.0
        let Some(RequiredSgpa::Need(r)) = required_sgpa(8.0, 20, 9.0, 20) else {
            panic!("expected Need");
        };
        close(r, 10.0);
    }

    #[test]
    fn required_rejects_bad_input() {
        assert_eq!(required_sgpa(8.0, 60, 8.5, 0), None);
        assert_eq!(required_sgpa(8.0, 60, -0.1, 20), None);
        assert_eq!(required_sgpa(8.0, 60, 10.1, 20), None);
        assert_eq!(required_sgpa(8.0, 60, f32::NAN, 20), None);
    }

    #[test]
    fn required_without_history_equals_target() {
        let Some(RequiredSgpa::Need(r)) = required_sgpa(0.0, 0, 8.0, 24) else {
            panic!("expected Need");
        };
        close(r, 8.0);
    }

    #[test]
    fn target_zero_is_always_secured() {
        assert_eq!(
            required_sgpa(5.0, 10, 0.0, 10),
            Some(RequiredSgpa::AlreadySecured)
        );
    }

    #[test]
    fn best_reachable_uses_grade_s() {
        close(
            best_reachable(8.0, 60, 20).expect("value"),
            (480.0 + 200.0) / 80.0,
        );
        assert_eq!(best_reachable(8.0, 0, 0), None);
    }

    #[test]
    fn replacing_a_semester_reweights() {
        let rows = vec![
            att("A1", 1, "NOV 2022", 4, "S"),
            att("B1", 2, "MAY 2023", 4, "C"),
            att("C1", 3, "NOV 2023", 2, "A"),
        ];
        let sems = semesters(&rows, &[]);
        // Replace semester 2 (C = 6) by SGPA 9 over 4 credits.
        close(
            cgpa_replacing(&sems, 2, 9.0, 4).expect("value"),
            (40.0 + 36.0 + 16.0) / 10.0,
        );
        // New credits may differ from the old ones.
        close(
            cgpa_replacing(&sems, 2, 10.0, 2).expect("value"),
            (40.0 + 20.0 + 16.0) / 8.0,
        );
    }

    #[test]
    fn replacing_an_unknown_semester_keeps_all_and_adds_new() {
        let sems = semesters(&[att("A1", 1, "", 4, "S")], &[]);
        close(cgpa_replacing(&sems, 9, 6.0, 4).expect("value"), 8.0);
    }

    #[test]
    fn replacing_the_only_semester_with_nothing_is_none() {
        let sems = semesters(&[att("A1", 1, "", 4, "S")], &[]);
        assert_eq!(cgpa_replacing(&sems, 1, 8.0, 0), None);
        assert_eq!(cgpa_replacing(&[], 1, 8.0, 0), None);
    }

    #[test]
    fn replacing_counts_failed_credits_of_other_semesters() {
        let sems = semesters(&[att("A1", 1, "", 4, "F"), att("B1", 2, "", 4, "S")], &[]);
        close(cgpa_replacing(&sems, 2, 10.0, 4).expect("value"), 5.0);
    }
}
