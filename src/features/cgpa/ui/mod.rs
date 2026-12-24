//! CGPA UI: the screen plus one component per section. Built on `crate::ui` primitives.

mod arrears_notice;
pub(crate) mod calculator;
mod calculator_row;
pub(crate) mod combination_table;
pub(crate) mod grade_distribution;
pub(crate) mod hero;
mod planner;
mod screen;
pub(crate) mod semester_sheet;
pub(crate) mod semester_timeline;
pub(crate) mod sgpa_trend;

pub use screen::CgpaScreen;

use dioxus::prelude::*;

use super::logic::grade::{is_arrear, label};
use super::model::Grade;
use crate::ui::primitives::{Text, TextVariant};
use crate::ui::theme::Tone;

/// Colour of a grade in the distribution chart and the calculator: S/A+ success, A/B primary, C/D warning, F/Ab danger.
pub(crate) fn grade_tone(grade: &Grade) -> Tone {
    match grade {
        Grade::S | Grade::APlus => Tone::Success,
        Grade::A | Grade::B => Tone::Primary,
        Grade::C | Grade::D => Tone::Warning,
        Grade::F | Grade::Absent => Tone::Danger,
        Grade::Other(_) => Tone::Neutral,
    }
}

/// A grade in a list: bold text, coloured only for a fail or an absence so
/// those are what stands out.
#[component]
pub(crate) fn GradeText(grade: Grade) -> Element {
    rsx! {
        Text { variant: TextVariant::Heading, tone: grade_text_tone(&grade), "{label(&grade)}" }
    }
}

/// Danger for an arrear, the plain text colour for every other grade.
pub(crate) fn grade_text_tone(grade: &Grade) -> Tone {
    if is_arrear(grade) {
        Tone::Danger
    } else {
        Tone::Neutral
    }
}

/// Plural-aware count: `plural(1, "course")` is "1 course", `plural(2, "course")` "2 courses".
pub(crate) fn plural(n: u32, noun: &str) -> String {
    if n == 1 {
        format!("{n} {noun}")
    } else {
        format!("{n} {noun}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::cgpa::model::grade::GRADE_ORDER;

    #[test]
    fn grade_tones_follow_the_handoff() {
        let tones: Vec<_> = GRADE_ORDER.iter().map(grade_tone).collect();
        assert_eq!(
            tones,
            [
                Tone::Success,
                Tone::Success,
                Tone::Primary,
                Tone::Primary,
                Tone::Warning,
                Tone::Warning,
                Tone::Danger,
                Tone::Danger
            ]
        );
        assert_eq!(grade_tone(&Grade::Other("W".into())), Tone::Neutral);
    }

    #[test]
    fn only_arrears_are_coloured_in_lists() {
        for grade in GRADE_ORDER.iter() {
            let coloured = grade_text_tone(grade) != Tone::Neutral;
            assert_eq!(coloured, matches!(grade, Grade::F | Grade::Absent));
        }
    }

    #[test]
    fn plurals() {
        assert_eq!(plural(0, "course"), "0 courses");
        assert_eq!(plural(1, "course"), "1 course");
        assert_eq!(plural(24, "credit"), "24 credits");
    }
}
