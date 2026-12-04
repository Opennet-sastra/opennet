//! Predicted internal total with hypothetical marks for missing components.

use super::cia_plan::MIDS_PER_COURSE;
use super::totals::{assignment_max, entered, mid_max, scale_paper, total};
use crate::features::internal_marks::model::{
    Component, ComponentKind, CourseKind, CourseMarks, InternalTotal, MarkValue, WhatIf,
};

fn entered_mids(course: &CourseMarks) -> usize {
    course
        .components
        .iter()
        .filter(|c| matches!(c.kind, ComponentKind::MidTerm { .. }) && entered(c).is_some())
        .count()
}

fn has_assignment(course: &CourseMarks) -> bool {
    course
        .components
        .iter()
        .any(|c| c.kind == ComponentKind::Assignment && entered(c).is_some())
}

/// Number of mid-terms still to be entered (MIDS_PER_COURSE - entered/absent ones).
pub fn missing_mids(course: &CourseMarks) -> usize {
    MIDS_PER_COURSE.saturating_sub(entered_mids(course))
}

/// Whether the what-if section applies (theory course with something missing).
pub fn applies(course: &CourseMarks) -> bool {
    course.kind == CourseKind::Theory
        && (missing_mids(course) > 0
            || (!has_assignment(course) && assignment_max(mid_max(&course.components)) > 0.0))
}

fn synthetic(id: String, kind: ComponentKind, value: f32, max: f32) -> Component {
    Component {
        id,
        label: String::new(),
        kind,
        value: MarkValue::Scored(value),
        max,
    }
}

/// Total with each missing paper scaled via `scale_paper`, assignment clamped to its budget,
/// then the normal best-two rule. Entered marks are never replaced.
pub fn predict(course: &CourseMarks, inputs: &WhatIf) -> InternalTotal {
    let m = mid_max(&course.components);
    let a_max = assignment_max(m);
    let fill_assignment = !has_assignment(course) && a_max > 0.0;

    // Keep every entered component; drop placeholder rows the portal lists
    // without a mark so a slot is never counted twice.
    let mut components: Vec<Component> = course
        .components
        .iter()
        .filter(|c| {
            entered(c).is_some()
                || !(matches!(c.kind, ComponentKind::MidTerm { .. })
                    || (fill_assignment && c.kind == ComponentKind::Assignment))
        })
        .cloned()
        .collect();

    for i in 0..missing_mids(course) {
        let paper = f32::from(inputs.missing_papers.get(i).copied().unwrap_or(0).min(50));
        components.push(synthetic(
            format!("what-if::mid{i}"),
            ComponentKind::MidTerm { n: None },
            scale_paper(paper, m),
            m,
        ));
    }
    if fill_assignment {
        let a = inputs.assignment.unwrap_or(0.0).clamp(0.0, a_max);
        components.push(synthetic(
            "what-if::assignment".into(),
            ComponentKind::Assignment,
            a,
            a_max,
        ));
    }
    total(course.kind, &components)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::internal_marks::logic::totals::tests::{assignment, comp, mid};

    fn course(components: Vec<Component>) -> CourseMarks {
        let t = total(CourseKind::Theory, &components);
        CourseMarks {
            code: "CS1".into(),
            name: "CS".into(),
            kind: CourseKind::Theory,
            components,
            total: t,
        }
    }

    #[test]
    fn missing_counts() {
        let c = course(vec![mid(1, 16.0, 20.0), mid(2, 12.0, 20.0)]);
        assert_eq!(missing_mids(&c), 1);
        assert!(applies(&c));
        let done = course(vec![
            mid(1, 16.0, 20.0),
            mid(2, 12.0, 20.0),
            mid(3, 1.0, 20.0),
            assignment(9.0),
        ]);
        assert_eq!(missing_mids(&done), 0);
        assert!(!applies(&done));
    }

    #[test]
    fn predicts_with_scaled_paper_and_assignment() {
        let c = course(vec![mid(1, 16.0, 20.0), mid(2, 12.0, 20.0)]);
        // third paper 40/50 -> 16/20; best two = 16 + 16; assignment 8 -> 40.
        let p = predict(
            &c,
            &WhatIf {
                missing_papers: vec![40],
                assignment: Some(8.0),
            },
        );
        assert_eq!(p.scored, 40.0);
        assert_eq!(p.max, 50.0);
    }

    #[test]
    fn not_entered_row_is_replaced_not_doubled() {
        let c = course(vec![
            mid(1, 16.0, 20.0),
            mid(2, 12.0, 20.0),
            comp(
                ComponentKind::MidTerm { n: Some(3) },
                MarkValue::NotEntered,
                20.0,
            ),
            assignment(9.0),
        ]);
        let p = predict(
            &c,
            &WhatIf {
                missing_papers: vec![50],
                assignment: None,
            },
        );
        assert_eq!(p.scored, 16.0 + 20.0 + 9.0);
        // A zero input must not count the placeholder as an extra mid.
        let z = predict(&c, &WhatIf::default());
        assert_eq!(z.scored, 16.0 + 12.0 + 9.0);
    }

    #[test]
    fn entered_marks_are_never_replaced() {
        let c = course(vec![
            mid(1, 16.0, 20.0),
            mid(2, 12.0, 20.0),
            mid(3, 0.0, 20.0),
        ]);
        let p = predict(
            &c,
            &WhatIf {
                missing_papers: vec![50],
                assignment: None,
            },
        );
        // No missing mids: extra input ignored; best two of 16, 12, 0.
        assert_eq!(p.scored, 28.0);
    }
}
