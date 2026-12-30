//! The whole week in one table: what each weekday runs, whatever the academic
//! calendar says about this week (holidays, exams, before the semester).

use dioxus::prelude::*;

use crate::features::timetable::logic::{format_hm, normalize_text, weekday_short};
use crate::features::timetable::model::{PeriodSlot, ResolvedSlot, SlotKind, Weekday};
use crate::ui::theme::Space;
use crate::ui::{Sheet, Stack, Text, TextVariant};

/// One day's slots under its weekday, as `resolve_day` gives them.
pub type DaySlots = (Weekday, Vec<ResolvedSlot>);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Cell {
    /// `span`: hours in a row of the same class (labs).
    Class {
        code: String,
        room: Option<String>,
        is_lab: bool,
        span: usize,
    },
    Lunch,
    Free,
    /// Under a class that spans from the row above.
    Covered,
}

/// The table: `rows[r][d]` is hour `periods[r]` on `days[d]`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Grid {
    days: Vec<Weekday>,
    periods: Vec<PeriodSlot>,
    rows: Vec<Vec<Cell>>,
    /// Course code as shown in the table → its name, in week order.
    courses: Vec<(String, String)>,
}

/// "CSE301R01" → "CSE301": the revision says nothing at a glance.
fn short_code(code: &str) -> String {
    let code = normalize_text(code).to_uppercase();
    match code.rsplit_once('R') {
        Some((base, rev))
            if (1..=2).contains(&rev.len())
                && rev.bytes().all(|b| b.is_ascii_digit())
                && base.ends_with(|c: char| c.is_ascii_digit()) =>
        {
            base.to_owned()
        }
        _ => code,
    }
}

/// Lays the week out; `None` without a single class. Monday to Friday always
/// show, Saturday only with classes.
fn grid(week: &[DaySlots]) -> Option<Grid> {
    let has_class =
        |slots: &[ResolvedSlot]| slots.iter().any(|s| matches!(s.kind, SlotKind::Class(_)));
    if !week.iter().any(|(_, slots)| has_class(slots)) {
        return None;
    }
    let days: Vec<&DaySlots> = week
        .iter()
        .filter(|(day, slots)| *day != Weekday::Sat || has_class(slots))
        .collect();
    let mut periods: Vec<PeriodSlot> = days
        .iter()
        .flat_map(|(_, slots)| slots.iter().map(|s| s.period))
        .collect();
    periods.sort_by_key(|p| p.no.0);
    periods.dedup_by_key(|p| p.no.0);

    // Two courses that shorten to the same code keep their full ones.
    let mut full: Vec<(String, String, String)> = Vec::new();
    for slot in days.iter().flat_map(|(_, slots)| slots) {
        if let SlotKind::Class(c) = &slot.kind {
            if !full.iter().any(|(code, ..)| *code == c.course.code) {
                let short = short_code(&c.course.code);
                full.push((c.course.code.clone(), short, c.course.name.clone()));
            }
        }
    }
    let shown = |code: &str| -> String {
        let short = short_code(code);
        if full.iter().filter(|(_, s, _)| *s == short).count() > 1 {
            code.to_owned()
        } else {
            short
        }
    };

    let mut rows = vec![vec![Cell::Free; days.len()]; periods.len()];
    for (d, (_, slots)) in days.iter().enumerate() {
        let mut start: Option<usize> = None;
        for (r, period) in periods.iter().enumerate() {
            let slot = slots.iter().find(|s| s.period.no == period.no);
            let next = match slot.map(|s| &s.kind) {
                Some(SlotKind::Class(c)) => Cell::Class {
                    code: shown(&c.course.code),
                    room: c.room.clone().filter(|r| !r.trim().is_empty()),
                    is_lab: c.is_lab,
                    span: 1,
                },
                Some(SlotKind::Lunch) => Cell::Lunch,
                Some(SlotKind::Free) | None => Cell::Free,
            };
            // The same class in the same room right after itself is one block.
            if let (
                Some(above),
                Cell::Class {
                    code: next_code,
                    room: next_room,
                    ..
                },
            ) = (start, &next)
            {
                if let Cell::Class {
                    code, room, span, ..
                } = &mut rows[above][d]
                {
                    if code == next_code && room == next_room {
                        *span += 1;
                        rows[r][d] = Cell::Covered;
                        continue;
                    }
                }
            }
            start = matches!(next, Cell::Class { .. }).then_some(r);
            rows[r][d] = next;
        }
    }
    Some(Grid {
        days: days.iter().map(|(day, _)| *day).collect(),
        periods,
        rows,
        courses: full
            .iter()
            .map(|(code, _, name)| (shown(code), name.clone()))
            .collect(),
    })
}

/// True when the week has a class to show.
pub fn has_week(week: &[DaySlots]) -> bool {
    grid(week).is_some()
}

/// The table and, under it, which course each code is. `today` marks a column.
#[component]
pub fn WeekTable(week: Vec<DaySlots>, today: Option<Weekday>) -> Element {
    let Some(grid) = grid(&week) else {
        return rsx! {};
    };
    let hours = grid.periods.iter().zip(&grid.rows);
    let day_class = |day: Weekday| {
        if today == Some(day) {
            "ui-week__today"
        } else {
            ""
        }
    };
    rsx! {
        Stack { gap: Space::Lg,
            table { class: "ui-week",
                thead {
                    tr {
                        th { class: "ui-week__time", aria_label: "Time" }
                        for day in grid.days.iter().copied() {
                            th { key: "{weekday_short(day)}", scope: "col", class: day_class(day),
                                span { class: "ui-week__line ui-fit", "{weekday_short(day)}" }
                            }
                        }
                    }
                }
                tbody {
                    for (period, cells) in hours {
                        tr { key: "{period.no.0}",
                            th { scope: "row", class: "ui-week__time",
                                span { class: "ui-week__line ui-fit", "{format_hm(period.start)}" }
                                span { class: "ui-week__line ui-week__room ui-fit", "{format_hm(period.end)}" }
                            }
                            for (i, cell) in cells.iter().enumerate() {
                                match cell {
                                    Cell::Covered => rsx! {},
                                    Cell::Lunch => rsx! {
                                        td { key: "{i}", class: "ui-week__quiet",
                                            span { class: "ui-week__line ui-fit", "Lunch" }
                                        }
                                    },
                                    Cell::Free => rsx! {
                                        td { key: "{i}", class: "ui-week__quiet", aria_label: "Free" }
                                    },
                                    Cell::Class { code, room, is_lab, span } => rsx! {
                                        td {
                                            key: "{i}",
                                            rowspan: "{span}",
                                            class: if *is_lab { "ui-week__class ui-week__class--lab" } else { "ui-week__class" },
                                            span { class: "ui-week__line ui-week__code ui-fit", "{code}" }
                                            if let Some(room) = room {
                                                // Wraps between words; a word wider than
                                                // the cell shrinks on its own.
                                                span { class: "ui-week__line ui-week__room",
                                                    for word in room.split_whitespace() {
                                                        span { class: "ui-week__word ui-fit", "{word}" }
                                                        " "
                                                    }
                                                }
                                            }
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
            }
            div { class: "ui-week__key",
                for (code, name) in grid.courses.iter().filter(|(code, name)| code != name) {
                    div { key: "{code}", class: "ui-week__course",
                        span { class: "ui-week__code", "{code}" }
                        span { "{name}" }
                    }
                }
            }
        }
    }
}

/// The week table in a sheet.
#[component]
pub fn WeekSheet(
    week: Vec<DaySlots>,
    today: Option<Weekday>,
    on_close: EventHandler<()>,
) -> Element {
    rsx! {
        Sheet {
            open: true,
            on_close,
            title: "Your week",
            Stack { gap: Space::Lg,
                WeekTable { week, today }
                Text { variant: TextVariant::Caption, muted: true,
                    "Your usual week, with your changes. Holidays and swapped day orders are in the day view."
                }
            }
        }
    }
}

/// Fixed columns: the table never gets wider than the screen. Nothing breaks
/// inside a word: rooms wrap between words, and a code or word wider than its
/// cell shrinks (`.ui-fit`).
pub(crate) const CSS: &str = ".ui-week{width:100%;table-layout:fixed;border-collapse:separate;border-spacing:3px;font:var(--type-caption);line-height:1.25;text-align:center;font-variant-numeric:tabular-nums}.ui-week th{padding:var(--space-xs) 0;font-weight:600;color:var(--c-text-secondary);vertical-align:middle}.ui-week .ui-week__time{width:14%;color:var(--c-text)}.ui-week .ui-week__today{color:var(--c-on-primary);background:var(--c-primary);border-radius:var(--radius-sm)}.ui-week td{height:44px;padding:var(--space-xs) 0;border-radius:var(--radius-sm);vertical-align:middle;overflow:hidden}.ui-week__quiet{color:var(--c-text-muted);font:var(--type-micro);font-weight:400;line-height:1.25}.ui-week__class{background:var(--c-surface-alt);color:var(--c-text)}.ui-week__class--lab{background:var(--c-primary-tint)}.ui-week__line{display:block}.ui-week__code{font-weight:700;overflow-wrap:normal}.ui-week .ui-week__code{font:var(--type-micro);font-weight:700;line-height:1.25}.ui-week__line.ui-fit{font-size:calc(1em*var(--fit,1))}.ui-week__room{font:var(--type-micro);font-weight:400;line-height:1.25;color:var(--c-text-secondary);overflow-wrap:normal}.ui-week__word{display:inline-block;vertical-align:top}.ui-week__room.ui-fit,.ui-week .ui-week__code.ui-fit,.ui-week__word.ui-fit{font-size:calc(var(--fs-xs)*var(--fit,1))}.ui-week__key{display:flex;flex-direction:column;gap:var(--space-xs);font:var(--type-caption)}.ui-week__course{display:flex;gap:var(--space-sm);align-items:baseline}.ui-week__course>.ui-week__code{flex:0 0 auto;min-width:5.5em}.ui-week__course>span:last-child{min-width:0;overflow-wrap:anywhere;color:var(--c-text-secondary)}";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::timetable::model::{ClassInfo, ClockTime, Course, PeriodNo, SlotSource};

    fn slot(no: u8, kind: SlotKind) -> ResolvedSlot {
        ResolvedSlot {
            period: PeriodSlot {
                no: PeriodNo(no),
                start: ClockTime(480 + u16::from(no) * 60),
                end: ClockTime(530 + u16::from(no) * 60),
            },
            kind,
        }
    }

    fn class(code: &str, room: &str) -> SlotKind {
        SlotKind::Class(ClassInfo {
            course: Course {
                code: code.into(),
                name: format!("{code} name"),
                ..Course::default()
            },
            room: Some(room.into()),
            faculty: None,
            is_lab: false,
            note: None,
            color_index: 0,
            source: SlotSource::Portal,
        })
    }

    #[test]
    fn codes_lose_only_their_revision() {
        assert_eq!(short_code("CSE301R01"), "CSE301");
        assert_eq!(short_code("cse301"), "CSE301");
        assert_eq!(short_code("NCR"), "NCR");
        assert_eq!(short_code("R01"), "R01");
    }

    #[test]
    fn a_lab_is_one_block_and_saturday_shows_only_with_classes() {
        let week = vec![
            (
                Weekday::Mon,
                vec![
                    slot(1, class("SYN1", "A")),
                    slot(2, class("SYN2", "B")),
                    slot(3, class("SYN2", "B")),
                    slot(4, SlotKind::Lunch),
                    slot(5, class("SYN2", "B")),
                ],
            ),
            (Weekday::Tue, Vec::new()),
            (Weekday::Sat, Vec::new()),
        ];
        let g = grid(&week).unwrap();
        assert_eq!(g.days, [Weekday::Mon, Weekday::Tue]);
        assert_eq!(g.periods.len(), 5);
        assert!(matches!(&g.rows[1][0], Cell::Class { span: 2, .. }));
        assert_eq!(g.rows[2][0], Cell::Covered);
        assert_eq!(g.rows[3][0], Cell::Lunch);
        assert!(matches!(&g.rows[4][0], Cell::Class { span: 1, .. }));
        assert!(g.rows.iter().all(|r| r[1] == Cell::Free));
        assert_eq!(g.courses.len(), 2);

        let sat = vec![(Weekday::Sat, vec![slot(1, class("SYN1", "A"))])];
        assert_eq!(grid(&sat).unwrap().days, [Weekday::Sat]);
    }

    #[test]
    fn same_course_in_another_room_stays_apart() {
        let week = vec![(
            Weekday::Mon,
            vec![slot(1, class("SYN1", "A")), slot(2, class("SYN1", "B"))],
        )];
        let g = grid(&week).unwrap();
        assert!(matches!(&g.rows[1][0], Cell::Class { span: 1, .. }));
    }

    #[test]
    fn codes_that_would_look_alike_stay_whole() {
        let week = vec![(
            Weekday::Mon,
            vec![
                slot(1, class("SYN301R01", "A")),
                slot(2, class("SYN301R02", "A")),
            ],
        )];
        let g = grid(&week).unwrap();
        assert_eq!(g.courses[0].0, "SYN301R01");
        assert_eq!(g.courses[1].0, "SYN301R02");
    }

    #[test]
    fn nothing_without_classes() {
        assert!(!has_week(&[]));
        assert!(!has_week(&[(Weekday::Mon, vec![slot(1, SlotKind::Free)])]));
    }
}
