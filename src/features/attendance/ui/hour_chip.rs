//! One hour cell.

use dioxus::prelude::*;

use crate::features::attendance::model::{
    HourCell, HourOverride, HourStatus, LocalDate, PlannedSlot,
};
use crate::ui::primitives::{Badge, BadgeFill};
use crate::ui::theme::Tone;

/// Colour role of an hour: present green, absent red, a break (lunch, free
/// hour, no timetable) warning yellow, a class not marked yet neutral. An
/// absence the student marked before the portal posted it looks like a class
/// not marked yet (neutral); the hover text still says what it is.
pub fn hour_tone(cell: &HourCell) -> Tone {
    if cell.override_kind == HourOverride::ManualAbsent {
        return Tone::Neutral;
    }
    match cell.effective {
        HourStatus::Present => Tone::Success,
        HourStatus::Absent => Tone::Danger,
        HourStatus::NotScheduled if is_unmarked_class(cell) => Tone::Neutral,
        HourStatus::NotScheduled => Tone::Warning,
    }
}

/// Solid for what the portal posted; not solid for the student's own marks
/// (OD = green outline; absent-not-posted-yet = the neutral circle of a class
/// not marked yet), so they're never confused with portal values.
pub fn hour_solid(cell: &HourCell) -> bool {
    cell.effective != HourStatus::NotScheduled
        && !matches!(
            cell.override_kind,
            HourOverride::Od | HourOverride::ManualAbsent
        )
}

/// Look of an hour that isn't solid: a yellow dotted circle for breaks
/// (lunch, free hour, no timetable; like the calendar's "No classes"), a
/// thin neutral circle for a timetabled class the portal hasn't marked yet
/// (also for an absence the student marked before it was posted). Present /
/// absent are solid, so the fill doesn't apply to them (outline for OD).
pub fn hour_fill(cell: &HourCell) -> BadgeFill {
    if cell.override_kind == HourOverride::ManualAbsent {
        return BadgeFill::Plain;
    }
    match cell.effective {
        HourStatus::NotScheduled if is_unmarked_class(cell) => BadgeFill::Plain,
        HourStatus::NotScheduled => BadgeFill::Dotted,
        _ => BadgeFill::Outline,
    }
}

/// A class on the timetable that the portal hasn't marked yet.
fn is_unmarked_class(cell: &HourCell) -> bool {
    cell.effective == HourStatus::NotScheduled && matches!(cell.planned, PlannedSlot::Class(_))
}

/// Words for an hour, shown in the expanded day card and as hover /
/// screen-reader text, e.g. "Hour 2 (9:45–10:45): Present · Operating Systems".
pub fn hour_description(cell: &HourCell) -> String {
    let course = cell.course_name.as_deref().or(cell.course_code.as_deref());
    let status = match (cell.effective, cell.override_kind) {
        (HourStatus::Present, HourOverride::Od) => with_course("On duty", course),
        (HourStatus::Present, _) if cell.portal_od => with_course("On duty", course),
        (HourStatus::Absent, HourOverride::ManualAbsent) => {
            with_course("Absent (not posted yet)", course)
        }
        (HourStatus::Present, _) => with_course("Present", course),
        (HourStatus::Absent, _) => with_course("Absent", course),
        // Nothing marked: say what the timetable expected in this slot.
        (HourStatus::NotScheduled, _) => match &cell.planned {
            PlannedSlot::Free => "Free hour".to_string(),
            PlannedSlot::Lunch => "Lunch".to_string(),
            PlannedSlot::Class(name) => format!("Not marked yet · {name}"),
            PlannedSlot::Unknown => "No class marked".to_string(),
        },
    };
    let time = cell
        .time_label
        .as_deref()
        .map(|t| format!(" ({t})"))
        .unwrap_or_default();
    format!("Hour {}{time}: {status}", cell.period.0)
}

/// "Present" or "Present · Operating Systems".
fn with_course(status: &str, course: Option<&str>) -> String {
    match course {
        Some(c) => format!("{status} · {c}"),
        None => status.to_string(),
    }
}

/// Colour by effective status; OD / manual-absent / superseded styles. In
/// MarkOd / MarkAbsent mode a tap calls overrides::logic::toggle_* and shows a
/// toast on Rejected. Reasons for absences are set from the course's
/// "Absent dates" list (`AbsenceReasonSheet`).
#[component]
pub fn HourChip(
    date: LocalDate,
    cell: HourCell,
    /// In an edit mode: called on tap (the card doesn't expand then).
    on_tap: Option<EventHandler<HourCell>>,
) -> Element {
    let tone = hour_tone(&cell);
    let solid = hour_solid(&cell);
    let title = hour_description(&cell);
    let tap_cell = cell.clone();
    rsx! {
        span {
            title: "{title}",
            aria_label: "{title}",
            role: if on_tap.is_some() { "button" } else { "img" },
            class: if on_tap.is_some() { "ui-press" } else { "" },
            onclick: move |e| {
                if let Some(handler) = on_tap {
                    e.stop_propagation();
                    handler.call(tap_cell.clone());
                }
            },
            Badge {
                label: cell.period.0.to_string(),
                tone,
                solid,
                fill: hour_fill(&cell),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::timetable::model::PeriodNo;

    fn cell(effective: HourStatus, kind: HourOverride, name: Option<&str>) -> HourCell {
        HourCell {
            portal_od: false,
            period: PeriodNo(3),
            raw: effective,
            effective,
            override_kind: kind,
            course_code: None,
            course_name: name.map(str::to_string),
            time_label: None,
            planned: PlannedSlot::Unknown,
        }
    }

    #[test]
    fn fills_by_kind_of_hour() {
        let mut c = cell(HourStatus::NotScheduled, HourOverride::None, None);
        // Breaks and "no timetable": yellow dotted circle.
        for planned in [PlannedSlot::Free, PlannedSlot::Lunch, PlannedSlot::Unknown] {
            c.planned = planned;
            assert_eq!(hour_fill(&c), BadgeFill::Dotted);
            assert_eq!(hour_tone(&c), Tone::Warning);
        }
        // A timetabled class not marked yet: thin neutral circle.
        c.planned = PlannedSlot::Class("OS".into());
        assert_eq!(hour_fill(&c), BadgeFill::Plain);
        assert_eq!(hour_tone(&c), Tone::Neutral);
        // Present / absent keep their solid colours; the fill doesn't apply.
        let p = cell(HourStatus::Present, HourOverride::None, None);
        assert_eq!(hour_fill(&p), BadgeFill::Outline);
        assert_eq!(hour_tone(&p), Tone::Success);
        let a = cell(HourStatus::Absent, HourOverride::None, None);
        assert_eq!(hour_fill(&a), BadgeFill::Outline);
        assert_eq!(hour_tone(&a), Tone::Danger);
        // Absent marked by the student, not posted yet: same as not marked.
        let m = cell(HourStatus::Absent, HourOverride::ManualAbsent, None);
        assert_eq!(hour_fill(&m), BadgeFill::Plain);
        assert_eq!(hour_tone(&m), Tone::Neutral);
    }

    #[test]
    fn own_marks_are_outlined_portal_values_solid() {
        let mut c = cell(HourStatus::Present, HourOverride::None, None);
        assert!(hour_solid(&c));
        c.override_kind = HourOverride::Od;
        assert!(!hour_solid(&c));
        let mut m = cell(HourStatus::Absent, HourOverride::ManualAbsent, None);
        assert!(!hour_solid(&m));
        m.override_kind = HourOverride::None;
        assert!(hour_solid(&m));
        // A superseded OD shows the portal's value, solid.
        let s = cell(HourStatus::Present, HourOverride::OdSuperseded, None);
        assert!(hour_solid(&s));
        assert!(!hour_solid(&cell(
            HourStatus::NotScheduled,
            HourOverride::None,
            None
        )));
    }

    #[test]
    fn description_names_hour_status_and_course() {
        let c = cell(
            HourStatus::Absent,
            HourOverride::None,
            Some("Operating Systems"),
        );
        assert_eq!(hour_description(&c), "Hour 3: Absent · Operating Systems");
        let c = cell(HourStatus::Present, HourOverride::None, None);
        assert_eq!(hour_description(&c), "Hour 3: Present");
        let c = cell(HourStatus::Present, HourOverride::Od, None);
        assert_eq!(hour_description(&c), "Hour 3: On duty");
    }

    #[test]
    fn description_shows_the_time_when_known() {
        let mut c = cell(HourStatus::Present, HourOverride::None, Some("OS"));
        c.time_label = Some("9:45–10:45".into());
        assert_eq!(hour_description(&c), "Hour 3 (9:45–10:45): Present · OS");
    }

    #[test]
    fn grey_hours_say_what_the_timetable_planned() {
        let mut c = cell(HourStatus::NotScheduled, HourOverride::None, None);
        assert_eq!(hour_description(&c), "Hour 3: No class marked");
        c.planned = PlannedSlot::Free;
        assert_eq!(hour_description(&c), "Hour 3: Free hour");
        c.planned = PlannedSlot::Lunch;
        assert_eq!(hour_description(&c), "Hour 3: Lunch");
        c.planned = PlannedSlot::Class("Computer Networks".into());
        assert_eq!(
            hour_description(&c),
            "Hour 3: Not marked yet · Computer Networks"
        );
    }
}
