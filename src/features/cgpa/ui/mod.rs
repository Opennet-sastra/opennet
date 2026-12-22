//! CGPA UI: the screen plus one component per section. Built on `crate::ui` primitives.

mod arrears_notice;
mod calculator;
mod calculator_row;
pub(crate) mod combination_table;
pub(crate) mod grade_distribution;
pub(crate) mod hero;
mod planner;
mod screen;
mod semester_sheet;
pub(crate) mod semester_timeline;
pub(crate) mod sgpa_trend;

pub use screen::CgpaScreen;

use super::model::Grade;
use crate::ui::theme::Tone;

/// Colour role of a grade: S/A+ success, A/B primary, C/D warning, F/Ab danger.
pub(crate) fn grade_tone(grade: &Grade) -> Tone {
    match grade {
        Grade::S | Grade::APlus => Tone::Success,
        Grade::A | Grade::B => Tone::Primary,
        Grade::C | Grade::D => Tone::Warning,
        Grade::F | Grade::Absent => Tone::Danger,
        Grade::Other(_) => Tone::Neutral,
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
    fn plurals() {
        assert_eq!(plural(0, "course"), "0 courses");
        assert_eq!(plural(1, "course"), "1 course");
        assert_eq!(plural(24, "credit"), "24 credits");
    }
}
