//! Absent dates for one course.

use dioxus::prelude::*;

use crate::features::attendance::logic::course_absences;
use crate::features::attendance::model::{
    DayRecord, HourCell, HourOverride, HourStatus, LocalDate,
};
use crate::features::attendance::overrides::logic::{absence_counts, reason_text};
use crate::features::attendance::overrides::model::{AbsenceReason, HourKey};
use crate::features::timetable::logic::short_date_label;
use crate::ui::primitives::{Chip, Icon, IconName, Sheet, Stack, Text, TextVariant};
use crate::ui::theme::{Space, Tone};

/// Words and colour for one listed hour.
pub fn absence_status(cell: &HourCell) -> (&'static str, Tone) {
    match (cell.effective, cell.override_kind) {
        (HourStatus::Present, HourOverride::Od) => ("On duty", Tone::Success),
        (HourStatus::Absent, HourOverride::ManualAbsent) => ("Not posted yet", Tone::Warning),
        _ => ("Absent", Tone::Danger),
    }
}

/// "Hour 3 · 10:00 – 10:50", or just "Hour 3" without a timetable.
pub fn hour_line(cell: &HourCell) -> String {
    match &cell.time_label {
        Some(t) => format!("Hour {} · {t}", cell.period.0),
        None => format!("Hour {}", cell.period.0),
    }
}

/// The totals on top: (number, what it counts). On duty only when there is any.
fn totals(absent: u32, days: u32, od: u32) -> Vec<(u32, &'static str)> {
    let mut out = vec![
        (
            absent,
            if absent == 1 {
                "hour missed"
            } else {
                "hours missed"
            },
        ),
        (days, if days == 1 { "day" } else { "days" }),
    ];
    if od > 0 {
        out.push((od, "on duty"));
    }
    out
}

/// A picture for the status, so it does not rest on colour.
fn status_icon(cell: &HourCell) -> IconName {
    match (cell.effective, cell.override_kind) {
        (HourStatus::Present, HourOverride::Od) => IconName::Check,
        (HourStatus::Absent, HourOverride::ManualAbsent) => IconName::Clock,
        _ => IconName::Close,
    }
}

/// Sheet listing one course's missed hours (and OD-covered ones), newest day
/// first, with header counts (absent hours, days, OD hours). `days` is the
/// hour-wise grid with the student's marks applied. With `on_od`, each hour
/// the portal marked absent has a "Mark OD" chip; tapping an OD chip undoes it.
/// With `on_reason`, tapping an absent hour asks why (`reasons` shows the
/// saved ones under each hour). One card of hours per date.
#[component]
pub fn AbsentDatesSheet(
    course_code: String,
    course_name: String,
    days: Vec<DayRecord>,
    #[props(default)] reasons: Vec<(HourKey, AbsenceReason)>,
    on_od: Option<EventHandler<(LocalDate, HourCell)>>,
    on_reason: Option<EventHandler<(LocalDate, HourCell)>>,
    on_close: EventHandler<()>,
) -> Element {
    let missed = course_absences(&days, &course_code);
    let (absent_hours, absent_days, od_hours) = absence_counts(&missed);
    rsx! {
        style { "{CSS}" }
        Sheet { open: true, on_close, title: "Absent dates", subtitle: course_name,
            Stack { gap: Space::Lg,
                div { class: "ab-sum",
                    for (n, what) in totals(absent_hours, absent_days, od_hours) {
                        div { key: "{what}", class: "ab-sum__item",
                            span { class: "ab-sum__num", "{n}" }
                            span { class: "ab-sum__what", "{what}" }
                        }
                    }
                }
                for day in missed {
                    section { key: "{day.date:?}", class: "ab-day",
                        h3 { class: "ab-day__date", "{short_date_label(day.date)}" }
                        div { class: "ab-hours",
                            for cell in day.hours {
                                Hour {
                                    key: "{cell.period.0}",
                                    date: day.date,
                                    reason: reasons
                                        .iter()
                                        .find(|(k, _)| k.date == day.date && k.period == cell.period)
                                        .map(|(_, r)| reason_text(r).to_string()),
                                    cell,
                                    on_od,
                                    on_reason,
                                }
                            }
                        }
                    }
                }
                if od_hours > 0 {
                    Text { variant: TextVariant::Caption,
                        "On duty (OD) hours count as present here until the portal catches up."
                    }
                }
            }
        }
    }
}

/// One missed hour: tap the text to note why, the chip to mark on duty.
#[component]
fn Hour(
    date: LocalDate,
    cell: HourCell,
    reason: Option<String>,
    on_od: Option<EventHandler<(LocalDate, HourCell)>>,
    on_reason: Option<EventHandler<(LocalDate, HourCell)>>,
) -> Element {
    let (status, tone) = absence_status(&cell);
    let od = cell.override_kind == HourOverride::Od;
    // OD is for hours the portal marked absent, not ones you marked yourself.
    let on_od = on_od.filter(|_| od || cell.override_kind == HourOverride::None);
    // Only real absences get a reason (not OD hours).
    let on_reason = on_reason.filter(|_| cell.effective == HourStatus::Absent);
    let text = rsx! {
        span { class: "ab-hour__top",
            span { class: "ab-hour__name", "Hour {cell.period.0}" }
            if let Some(time) = &cell.time_label {
                span { class: "ab-hour__time", "{time}" }
            }
        }
        span { class: "ab-hour__sub",
            span { style: "color:{tone.text_var()}", "{status}" }
            if let Some(reason) = &reason {
                " · {reason}"
            } else if on_reason.is_some() {
                " · "
                span { class: "ab-hour__add", "Add reason" }
            }
        }
    };
    let for_reason = cell.clone();
    rsx! {
        div { class: "ab-hour",
            span {
                class: "ab-hour__icon",
                style: "color:{tone.var()};background:var(--c-{tone.class()}-tint)",
                "aria-hidden": "true",
                Icon { name: status_icon(&cell), size: 18 }
            }
            if let Some(h) = on_reason {
                button {
                    class: "ab-hour__text ui-press",
                    onclick: move |_| h.call((date, for_reason.clone())),
                    {text}
                }
            } else {
                div { class: "ab-hour__text", {text} }
            }
            if let Some(h) = on_od {
                Chip {
                    label: if od { "OD" } else { "Mark OD" },
                    icon: od.then_some(IconName::Check),
                    selected: od,
                    tone: Tone::Success,
                    onclick: move |_| h.call((date, cell.clone())),
                }
            }
        }
    }
}

const CSS: &str = "\
.ab-sum{display:flex;padding:var(--space-md) 0;border-radius:var(--radius-md);background:var(--c-surface-alt)}\
.ab-sum__item{flex:1 1 0;min-width:0;padding:0 var(--space-xs);display:flex;flex-direction:column;align-items:center;text-align:center}\
.ab-sum__item+.ab-sum__item{border-left:1px solid var(--c-border)}\
.ab-sum__num{font-size:var(--fs-title);font-weight:700;line-height:1.2}\
.ab-sum__what{font-size:var(--fs-sm);color:var(--c-text-secondary)}\
.ab-day{display:flex;flex-direction:column;gap:var(--space-sm)}\
.ab-day__date{margin:0;font-size:var(--fs-row);font-weight:700}\
.ab-hours{padding:0 var(--space-md);border-radius:var(--radius-md);background:var(--c-surface-alt)}\
.ab-hour{display:flex;flex-wrap:wrap;align-items:center;gap:var(--space-xs) var(--space-md);padding:var(--space-md) 0}\
.ab-hour+.ab-hour{border-top:1px solid var(--c-border)}\
.ab-hour__icon{flex:none;width:36px;height:36px;border-radius:50%;display:flex;align-items:center;justify-content:center}\
.ab-hour__text{flex:1 1 6em;min-width:0;min-height:44px;padding:0;display:flex;flex-direction:column;justify-content:center;gap:2px;border:0;background:none;color:var(--c-text);font:inherit;text-align:start}\
button.ab-hour__text{cursor:pointer}\
.ab-hour__top{display:flex;flex-wrap:wrap;align-items:baseline;gap:0 var(--space-sm)}\
.ab-hour__name{font-size:var(--fs-row);font-weight:600}\
.ab-hour__time,.ab-hour__sub{font-size:var(--fs-sm);color:var(--c-text-secondary);overflow-wrap:anywhere}\
.ab-hour__add{font-weight:700;color:var(--c-emphasis)}";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::attendance::model::PlannedSlot;
    use crate::features::timetable::model::PeriodNo;

    fn cell(effective: HourStatus, kind: HourOverride, time: Option<&str>) -> HourCell {
        HourCell {
            portal_od: false,
            period: PeriodNo(3),
            raw: effective,
            effective,
            override_kind: kind,
            course_code: Some("CSE101".into()),
            course_name: None,
            time_label: time.map(str::to_string),
            planned: PlannedSlot::Unknown,
        }
    }

    #[test]
    fn totals_name_one_and_many_and_hide_no_duty() {
        assert_eq!(
            totals(3, 1, 1),
            [(3, "hours missed"), (1, "day"), (1, "on duty")]
        );
        assert_eq!(totals(1, 2, 0), [(1, "hour missed"), (2, "days")]);
    }

    #[test]
    fn status_words_for_each_kind() {
        let absent = cell(HourStatus::Absent, HourOverride::None, None);
        let manual = cell(HourStatus::Absent, HourOverride::ManualAbsent, None);
        let od = cell(HourStatus::Present, HourOverride::Od, None);
        assert_eq!(absence_status(&absent), ("Absent", Tone::Danger));
        assert_eq!(absence_status(&manual), ("Not posted yet", Tone::Warning));
        assert_eq!(absence_status(&od), ("On duty", Tone::Success));
    }

    #[test]
    fn hour_line_with_and_without_time() {
        let with = cell(
            HourStatus::Absent,
            HourOverride::None,
            Some("10:00 – 10:50"),
        );
        assert_eq!(hour_line(&with), "Hour 3 · 10:00 – 10:50");
        let without = cell(HourStatus::Absent, HourOverride::None, None);
        assert_eq!(hour_line(&without), "Hour 3");
    }
}
