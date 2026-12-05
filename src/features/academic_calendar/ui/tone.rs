//! Category / day kind -> theme `Tone` and short labels (one place only).

use crate::features::academic_calendar::model::{DayKind, EventCategory};
use crate::ui::Tone;

/// Holiday = Info, Fest = Success, Deadline = Warning,
/// Academic = Primary, Notice = Neutral.
pub fn category_tone(category: EventCategory) -> Tone {
    match category {
        EventCategory::Holiday => Tone::Info,
        EventCategory::Fest => Tone::Success,
        EventCategory::Deadline => Tone::Warning,
        EventCategory::Academic => Tone::Primary,
        EventCategory::Notice => Tone::Neutral,
    }
}

/// Day colour, chosen so class days and days off never look alike:
/// Instructional = Success (green), Holiday = Danger (red),
/// NoClasses = Warning (amber: CIA days, fests, between semesters).
pub fn day_kind_tone(kind: DayKind) -> Tone {
    match kind {
        DayKind::Holiday => Tone::Danger,
        DayKind::NoClasses => Tone::Warning,
        DayKind::Instructional => Tone::Success,
    }
}

/// Legend text for a day kind.
pub fn day_kind_label(kind: DayKind) -> &'static str {
    match kind {
        DayKind::Instructional => "Class day",
        DayKind::Holiday => "Holiday",
        DayKind::NoClasses => "No classes",
    }
}

/// Short label for badges ("Holiday", "Fest", "Deadline").
pub fn category_label(category: EventCategory) -> &'static str {
    match category {
        EventCategory::Holiday => "Holiday",
        EventCategory::Fest => "Fest",
        EventCategory::Deadline => "Deadline",
        EventCategory::Academic => "Academic",
        EventCategory::Notice => "Notice",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories_map_to_the_documented_tones() {
        assert_eq!(category_tone(EventCategory::Holiday), Tone::Info);
        assert_eq!(category_tone(EventCategory::Fest), Tone::Success);
        assert_eq!(category_tone(EventCategory::Deadline), Tone::Warning);
        assert_eq!(category_tone(EventCategory::Academic), Tone::Primary);
        assert_eq!(category_tone(EventCategory::Notice), Tone::Neutral);
        assert_eq!(day_kind_tone(DayKind::Holiday), Tone::Danger);
        assert_eq!(day_kind_tone(DayKind::NoClasses), Tone::Warning);
        assert_eq!(day_kind_tone(DayKind::Instructional), Tone::Success);
    }
}
