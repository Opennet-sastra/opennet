//! Evaluate the running-semester SGPA calculator.

use super::attempts::normalize_code;
use super::grade::points;
use super::planner::projected_cgpa;
use crate::features::cgpa::model::{CalcOutcome, CalcRow, RowSource};

/// SGPA over included rows; MissingCredits before MissingGrades; projects CGPA with
/// `logic::planner::projected_cgpa` when `credits_now > 0`, else projected = sgpa.
///
/// Included rows with 0 credits are non-credit courses and need no grade. When nothing
/// with credits is included, the outcome is `MissingGrades` with no row ids (nothing to
/// compute yet).
#[allow(clippy::cast_precision_loss)]
pub fn evaluate(rows: &[CalcRow], cgpa_now: Option<f32>, credits_now: u32) -> CalcOutcome {
    let included: Vec<&CalcRow> = rows.iter().filter(|r| r.included).collect();

    let missing_credits: Vec<u64> = included
        .iter()
        .filter(|r| r.credits.is_none())
        .map(|r| r.id)
        .collect();
    if !missing_credits.is_empty() {
        return CalcOutcome::MissingCredits {
            row_ids: missing_credits,
        };
    }

    let graded: Vec<&&CalcRow> = included
        .iter()
        .filter(|r| r.credits.unwrap_or(0) > 0)
        .collect();
    let missing_grades: Vec<u64> = graded
        .iter()
        .filter(|r| r.grade.as_ref().and_then(points).is_none())
        .map(|r| r.id)
        .collect();
    if !missing_grades.is_empty() || graded.is_empty() {
        return CalcOutcome::MissingGrades {
            row_ids: missing_grades,
        };
    }

    let (mut weighted, mut credits) = (0_u64, 0_u32);
    for r in graded {
        let c = r.credits.unwrap_or(0);
        let p = r.grade.as_ref().and_then(points).unwrap_or(0);
        weighted += u64::from(c) * u64::from(p);
        credits += c;
    }
    let sgpa = weighted as f32 / credits as f32;
    let projected_cgpa = match cgpa_now {
        Some(g) if credits_now > 0 => {
            projected_cgpa(g, credits_now, sgpa, credits).map_or(sgpa, |p| p.cgpa)
        }
        _ => sgpa,
    };
    CalcOutcome::Ready {
        sgpa,
        credits,
        projected_cgpa,
    }
}

/// Credits of the included rows (missing credits count as 0). Prefills the planner.
pub fn included_credits(rows: &[CalcRow]) -> u32 {
    rows.iter()
        .filter(|r| r.included)
        .map(|r| r.credits.unwrap_or(0))
        .sum()
}

/// Credit multiset of the included rows, heaviest first (input of the combination search).
pub fn included_mix(rows: &[CalcRow]) -> Vec<u32> {
    let credits: Vec<u32> = rows
        .iter()
        .filter(|r| r.included)
        .filter_map(|r| r.credits)
        .collect();
    super::combinations::credit_mix(&credits)
}

fn row_key(row: &CalcRow) -> Option<String> {
    row.code
        .as_deref()
        .map(normalize_code)
        .filter(|c| !c.is_empty())
}

/// Merge fresh registered courses into an existing draft: keep the user's grade/credit
/// edits and manual rows (matched by code), drop registered rows no longer present.
///
/// Registered rows come first in the fresh order, then the draft's manual rows. Rows that
/// were not in the draft get new ids. Credits typed by the user are kept until the portal
/// provides its own.
pub fn merge_registered(draft: &[CalcRow], fresh: &[CalcRow]) -> Vec<CalcRow> {
    let mut next_id = draft
        .iter()
        .chain(fresh)
        .map(|r| r.id)
        .max()
        .map_or(1, |m| m + 1);
    let mut used: Vec<u64> = Vec::new();
    let mut out: Vec<CalcRow> = Vec::new();

    for f in fresh {
        let existing = row_key(f).and_then(|key| {
            draft
                .iter()
                .find(|d| d.source == RowSource::Registered && row_key(d).as_deref() == Some(&key))
        });
        let mut row = f.clone();
        match existing {
            Some(d) => {
                row.id = d.id;
                row.grade.clone_from(&d.grade);
                row.included = d.included;
                if f.credits.is_none() {
                    row.credits = d.credits;
                }
            }
            None => {
                row.id = next_id;
                next_id += 1;
            }
        }
        // Ids must stay unique even if the draft and fresh lists collide.
        if used.contains(&row.id) {
            row.id = next_id;
            next_id += 1;
        }
        used.push(row.id);
        out.push(row);
    }
    for d in draft.iter().filter(|d| d.source == RowSource::Manual) {
        let mut row = d.clone();
        if used.contains(&row.id) {
            row.id = next_id;
            next_id += 1;
        }
        used.push(row.id);
        out.push(row);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::cgpa::model::Grade;

    fn row(id: u64, credits: Option<u32>, grade: Option<Grade>) -> CalcRow {
        CalcRow {
            id,
            code: Some(format!("C{id}")),
            name: format!("Course {id}"),
            credits,
            credits_editable: credits.is_none(),
            grade,
            included: true,
            source: RowSource::Registered,
            internal_out_of_50: None,
        }
    }

    fn manual(id: u64, credits: Option<u32>, grade: Option<Grade>) -> CalcRow {
        CalcRow {
            code: None,
            source: RowSource::Manual,
            credits_editable: true,
            ..row(id, credits, grade)
        }
    }

    fn ready(o: &CalcOutcome) -> (f32, u32, f32) {
        match o {
            CalcOutcome::Ready {
                sgpa,
                credits,
                projected_cgpa,
            } => (*sgpa, *credits, *projected_cgpa),
            other => panic!("expected Ready, got {other:?}"),
        }
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "{a} != {b}");
    }

    #[test]
    fn computes_weighted_sgpa() {
        let rows = [
            row(1, Some(4), Some(Grade::S)),
            row(2, Some(3), Some(Grade::A)),
            row(3, Some(2), Some(Grade::C)),
        ];
        let (sgpa, credits, projected) = ready(&evaluate(&rows, None, 0));
        close(sgpa, 76.0 / 9.0);
        assert_eq!(credits, 9);
        close(projected, sgpa);
    }

    #[test]
    fn projects_with_history() {
        let rows = [row(1, Some(4), Some(Grade::S))];
        let (sgpa, _, projected) = ready(&evaluate(&rows, Some(8.0), 60));
        close(sgpa, 10.0);
        close(projected, (8.0 * 60.0 + 40.0) / 64.0);
    }

    #[test]
    fn history_without_cgpa_projects_the_sgpa() {
        let rows = [row(1, Some(4), Some(Grade::B))];
        let (sgpa, _, projected) = ready(&evaluate(&rows, None, 60));
        close(projected, sgpa);
        let (sgpa, _, projected) = ready(&evaluate(&rows, Some(9.0), 0));
        close(projected, sgpa);
    }

    #[test]
    fn missing_credits_are_reported_before_missing_grades() {
        let rows = [
            row(1, None, None),
            row(2, Some(3), None),
            row(3, None, Some(Grade::A)),
        ];
        assert_eq!(
            evaluate(&rows, None, 0),
            CalcOutcome::MissingCredits {
                row_ids: vec![1, 3]
            }
        );
    }

    #[test]
    fn missing_grades_name_the_rows() {
        let rows = [
            row(1, Some(4), Some(Grade::A)),
            row(2, Some(3), None),
            row(5, Some(2), None),
        ];
        assert_eq!(
            evaluate(&rows, None, 0),
            CalcOutcome::MissingGrades {
                row_ids: vec![2, 5]
            }
        );
    }

    #[test]
    fn excluded_rows_are_ignored_entirely() {
        let mut skipped = row(2, None, None);
        skipped.included = false;
        let rows = [row(1, Some(4), Some(Grade::A)), skipped];
        let (sgpa, credits, _) = ready(&evaluate(&rows, None, 0));
        close(sgpa, 8.0);
        assert_eq!(credits, 4);
    }

    #[test]
    fn fail_grade_counts_zero_points() {
        let rows = [
            row(1, Some(4), Some(Grade::S)),
            row(2, Some(4), Some(Grade::F)),
        ];
        close(ready(&evaluate(&rows, None, 0)).0, 5.0);
    }

    #[test]
    fn zero_credit_rows_need_no_grade_and_do_not_count() {
        let rows = [row(1, Some(4), Some(Grade::B)), row(2, Some(0), None)];
        let (sgpa, credits, _) = ready(&evaluate(&rows, None, 0));
        close(sgpa, 7.0);
        assert_eq!(credits, 4);
    }

    #[test]
    fn nothing_to_compute() {
        assert_eq!(
            evaluate(&[], None, 0),
            CalcOutcome::MissingGrades { row_ids: vec![] }
        );
        let rows = [row(1, Some(0), None)];
        assert_eq!(
            evaluate(&rows, None, 0),
            CalcOutcome::MissingGrades { row_ids: vec![] }
        );
    }

    #[test]
    fn unknown_grade_counts_as_missing() {
        let rows = [row(1, Some(3), Some(Grade::Other("W".into())))];
        assert_eq!(
            evaluate(&rows, None, 0),
            CalcOutcome::MissingGrades { row_ids: vec![1] }
        );
    }

    #[test]
    fn manual_rows_count_like_registered_ones() {
        let rows = [
            row(1, Some(4), Some(Grade::A)),
            manual(2, Some(2), Some(Grade::S)),
        ];
        close(ready(&evaluate(&rows, None, 0)).0, 52.0 / 6.0);
    }

    #[test]
    fn merge_keeps_user_edits_by_code() {
        let mut edited = row(7, Some(4), Some(Grade::A));
        edited.included = false;
        let draft = [edited];
        let mut fresh_row = row(1, Some(4), None);
        fresh_row.code = Some("c 7".into());
        fresh_row.name = "Renamed".into();
        // Same code after normalisation ("C7").
        let draft_code = [CalcRow {
            code: Some("C7".into()),
            ..draft[0].clone()
        }];
        let merged = merge_registered(&draft_code, &[fresh_row]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].id, 7);
        assert_eq!(merged[0].grade, Some(Grade::A));
        assert!(!merged[0].included);
        assert_eq!(merged[0].name, "Renamed");
    }

    #[test]
    fn merge_drops_registered_rows_that_vanished_and_adds_new_ones() {
        let draft = [row(1, Some(3), Some(Grade::B)), row(2, Some(3), None)];
        let fresh = [row(2, Some(3), None), {
            let mut r = row(9, Some(2), None);
            r.code = Some("NEW".into());
            r
        }];
        let merged = merge_registered(&draft, &fresh);
        let codes: Vec<_> = merged.iter().filter_map(|r| r.code.clone()).collect();
        assert_eq!(codes, ["C2", "NEW"]);
        let ids: Vec<_> = merged.iter().map(|r| r.id).collect();
        assert_eq!(ids, [2, 10]);
    }

    #[test]
    fn merge_keeps_manual_rows() {
        let draft = [manual(5, Some(2), Some(Grade::S)), row(1, Some(3), None)];
        let merged = merge_registered(&draft, &[row(1, Some(3), None)]);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[1].source, RowSource::Manual);
        assert_eq!(merged[1].grade, Some(Grade::S));
    }

    #[test]
    fn merge_ids_stay_unique() {
        let draft = [manual(1, Some(2), None)];
        let fresh = [row(1, Some(3), None), row(2, Some(3), None)];
        let merged = merge_registered(&draft, &fresh);
        let mut ids: Vec<_> = merged.iter().map(|r| r.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 3);
    }

    #[test]
    fn merge_keeps_typed_credits_until_the_portal_has_them() {
        let mut typed = row(1, Some(3), Some(Grade::B));
        typed.credits_editable = true;
        let fresh_without = row(1, None, None);
        let merged = merge_registered(&[typed.clone()], &[fresh_without]);
        assert_eq!(merged[0].credits, Some(3));
        assert!(merged[0].credits_editable);
        let fresh_with = row(1, Some(4), None);
        let merged = merge_registered(&[typed], &[fresh_with]);
        assert_eq!(merged[0].credits, Some(4));
        assert!(!merged[0].credits_editable);
    }

    #[test]
    fn included_credits_and_mix() {
        let mut off = row(3, Some(5), None);
        off.included = false;
        let rows = [
            row(1, Some(3), None),
            row(2, Some(4), None),
            off,
            row(4, None, None),
            row(5, Some(0), None),
        ];
        assert_eq!(included_credits(&rows), 7);
        assert_eq!(included_mix(&rows), vec![4, 3]);
        assert_eq!(included_credits(&[]), 0);
        assert!(included_mix(&[]).is_empty());
    }

    #[test]
    fn merge_into_empty_draft_takes_fresh() {
        let fresh = [row(1, Some(3), None), row(2, Some(4), None)];
        let merged = merge_registered(&[], &fresh);
        assert_eq!(merged.len(), 2);
        assert_ne!(merged[0].id, merged[1].id);
    }
}
