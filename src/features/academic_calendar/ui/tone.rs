//! Category / day kind -> theme `Tone` and short labels (one place only).

use crate::features::academic_calendar::model::{DayKind, EventCategory};
use crate::ui::Tone;

/// Exam = Danger, Holiday = Info, Fest = Success, Deadline = Warning,
/// Academic = Primary, Notice = Neutral.
pub fn category_tone(category: EventCategory) -> Tone {
    todo!()
}

/// Day-number tint: Holiday/Vacation = Info, Exam = Danger,
/// NoClasses = Warning, Instructional = Neutral.
pub fn day_kind_tone(kind: DayKind) -> Tone {
    todo!()
}

/// Short label for badges ("CIA II", "Holiday", "Fest", "Deadline").
pub fn category_label(category: EventCategory) -> &'static str {
    todo!()
}
