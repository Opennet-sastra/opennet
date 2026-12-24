//! Grade histogram over latest attempts.

use std::collections::BTreeMap;

use crate::features::cgpa::model::grade::GRADE_ORDER;
use crate::features::cgpa::model::{CourseAttempt, Grade, GradeBucket, GradeDistribution};

/// Count each grade in `GRADE_ORDER` overall and per semester; `Other` grades are not bucketed.
pub fn distribution(latest: &[CourseAttempt]) -> GradeDistribution {
    let buckets: Vec<GradeBucket> = GRADE_ORDER
        .iter()
        .map(|grade| {
            let mut per_semester: BTreeMap<u32, u32> = BTreeMap::new();
            for a in latest.iter().filter(|a| a.grade == *grade) {
                *per_semester.entry(a.semester).or_default() += 1;
            }
            GradeBucket {
                grade: grade.clone(),
                total: per_semester.values().sum(),
                by_semester: per_semester.into_iter().collect(),
            }
        })
        .collect();
    let max_count = buckets.iter().map(|b| b.total).max().unwrap_or(0).max(1);
    GradeDistribution { buckets, max_count }
}

/// Grades of one semester: (grade, count) with count > 0, in `GRADE_ORDER`.
pub fn semester_grades(semester_attempts: &[CourseAttempt]) -> Vec<(Grade, u32)> {
    GRADE_ORDER
        .iter()
        .filter_map(|grade| {
            let n = semester_attempts
                .iter()
                .filter(|a| a.grade == *grade)
                .count();
            (n > 0).then(|| (grade.clone(), u32::try_from(n).unwrap_or(u32::MAX)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::attempts::test_util::att;
    use super::*;

    #[test]
    fn buckets_follow_grade_order_with_ab_last() {
        let d = distribution(&[]);
        let order: Vec<_> = d.buckets.iter().map(|b| b.grade.clone()).collect();
        assert_eq!(order, GRADE_ORDER.to_vec());
        assert_eq!(order.last(), Some(&Grade::Absent));
        assert_eq!(d.max_count, 1, "never zero, so bars can scale");
    }

    #[test]
    fn counts_overall_and_per_semester() {
        let rows = [
            att("A1", 1, "", 3, "S"),
            att("A2", 1, "", 3, "S"),
            att("B1", 2, "", 3, "S"),
            att("B2", 2, "", 3, "B"),
            att("B3", 2, "", 3, "Ab"),
            att("B4", 2, "", 3, "W"),
        ];
        let d = distribution(&rows);
        assert_eq!(d.buckets[0].total, 3);
        assert_eq!(d.buckets[0].by_semester, vec![(1, 2), (2, 1)]);
        assert_eq!(d.buckets[3].total, 1);
        assert_eq!(d.buckets[7].total, 1);
        assert_eq!(d.max_count, 3);
        let total: u32 = d.buckets.iter().map(|b| b.total).sum();
        assert_eq!(total, 5, "W is not bucketed");
    }

    #[test]
    fn pills_skip_empty_grades() {
        let rows = [
            att("A1", 1, "", 3, "B"),
            att("A2", 1, "", 3, "S"),
            att("A3", 1, "", 3, "B"),
            att("A4", 1, "", 3, "W"),
        ];
        assert_eq!(semester_grades(&rows), vec![(Grade::S, 1), (Grade::B, 2)]);
        assert!(semester_grades(&[]).is_empty());
    }
}
