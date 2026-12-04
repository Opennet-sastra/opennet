//! `Banner` listing open arrears and unrecognised grades (never hidden silently).

use dioxus::prelude::*;

use crate::features::cgpa::logic::grade::label;
use crate::features::cgpa::model::CourseAttempt;
use crate::ui::primitives::Stack;
use crate::ui::theme::{Space, Tone};
use crate::ui::Banner;

/// "CSE301 (F), MAT101 (Ab)".
fn listing(attempts: &[CourseAttempt]) -> String {
    attempts
        .iter()
        .map(|a| format!("{} ({})", a.code, label(&a.grade)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Banner texts: (arrears message, unknown-grade message), each only when non-empty.
pub(super) fn messages(
    arrears: &[CourseAttempt],
    unknown: &[CourseAttempt],
) -> (Option<String>, Option<String>) {
    let arrear_msg = (!arrears.is_empty()).then(|| {
        format!(
            "Open arrears: {}. They count as 0 points until cleared.",
            listing(arrears)
        )
    });
    let unknown_msg = (!unknown.is_empty()).then(|| {
        format!(
            "Grades not recognised, left out of GPA: {}.",
            listing(unknown)
        )
    });
    (arrear_msg, unknown_msg)
}

#[component]
pub fn ArrearsNotice(arrears: Vec<CourseAttempt>, unknown: Vec<CourseAttempt>) -> Element {
    let (arrear_msg, unknown_msg) = messages(&arrears, &unknown);
    if arrear_msg.is_none() && unknown_msg.is_none() {
        return rsx! {};
    }
    rsx! {
        Stack { gap: Space::Sm,
            if let Some(message) = arrear_msg {
                Banner { tone: Tone::Danger, message }
            }
            if let Some(message) = unknown_msg {
                Banner { tone: Tone::Warning, message }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::cgpa::logic::attempts::test_util::att;

    #[test]
    fn nothing_to_say_when_empty() {
        assert_eq!(messages(&[], &[]), (None, None));
    }

    #[test]
    fn lists_codes_with_their_grades() {
        let arrears = [att("CSE301", 3, "", 4, "F"), att("MAT101", 1, "", 4, "ab")];
        let unknown = [att("PHY1", 1, "", 2, "WH")];
        let (a, u) = messages(&arrears, &unknown);
        let a = a.expect("arrear message");
        assert!(a.contains("CSE301 (F), MAT101 (Ab)"), "{a}");
        let u = u.expect("unknown message");
        assert!(u.contains("PHY1 (WH)"), "{u}");
    }
}
