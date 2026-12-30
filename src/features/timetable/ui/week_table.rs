//! The whole week in one table, a row per day: what each weekday runs, whatever
//! the academic calendar says about this week (holidays, exams, before the
//! semester). Classes carry short names; tapping one spells it out below.

use dioxus::prelude::*;

use super::day_note::weekday_name;
use crate::features::timetable::logic::{format_hm, normalize_text, weekday_short};
use crate::features::timetable::model::{ClassInfo, PeriodSlot, ResolvedSlot, SlotKind, Weekday};
use crate::ui::theme::Space;
use crate::ui::{Sheet, Stack, Text, TextVariant};

/// One day's slots under its weekday, as `resolve_day` gives them.
pub type DaySlots = (Weekday, Vec<ResolvedSlot>);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Cell {
    /// `course`: index into `Grid::courses`. `span`: hours in a row of the
    /// same class (labs).
    Class {
        course: usize,
        room: Option<String>,
        span: usize,
    },
    Lunch,
    Free,
}

/// A course of the week and everything the card under the table says about it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct WeekCourse {
    /// The portal's full code.
    code: String,
    /// In the table: "OS", "OS Lab", or the code when two would look alike.
    label: String,
    name: String,
    rooms: Vec<String>,
    /// "Mon 8:45", "Tue 11:00 to 1:00".
    times: Vec<String>,
    hours: usize,
}

/// The table: a row per day, its cells in hour order. A cell with `span` > 1
/// covers that many of `periods`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Grid {
    periods: Vec<PeriodSlot>,
    rows: Vec<(Weekday, Vec<Cell>)>,
    /// In week order.
    courses: Vec<WeekCourse>,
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

/// "Operating Systems" → "OS", "Networks Laboratory" → "Net Lab", "Physics" →
/// "Phys", "Engineering Mathematics III" → "EM III". `None` without a letter.
fn short_name(name: &str) -> Option<String> {
    const SKIP: [&str; 9] = ["a", "an", "and", "for", "in", "of", "the", "to", "with"];
    const NUMERALS: [&str; 7] = ["I", "II", "III", "IV", "V", "VI", "VII"];
    let mut words: Vec<&str> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !SKIP.contains(&w.to_lowercase().as_str()))
        .collect();
    let before = words.len();
    words.retain(|w| !["lab", "laboratory"].contains(&w.to_lowercase().as_str()));
    let lab = words.len() < before;
    let part = words
        .pop_if(|w| NUMERALS.contains(w) || w.chars().all(|c| c.is_ascii_digit()))
        .map(str::to_owned);
    let mut short: String = match words[..] {
        [] => return None,
        [only] => {
            // "Lab" needs room beside it.
            let more = if lab { 2 } else { 3 };
            let mut letters = only.chars();
            letters
                .next()
                .into_iter()
                .flat_map(char::to_uppercase)
                .chain(letters.take(more).flat_map(char::to_lowercase))
                .collect()
        }
        _ => words
            .iter()
            .take(3)
            .filter_map(|w| w.chars().next())
            .flat_map(char::to_uppercase)
            .collect(),
    };
    for extra in part.into_iter().chain(lab.then(|| "Lab".to_owned())) {
        short.push(' ');
        short.push_str(&extra);
    }
    Some(short)
}

/// Every course of the week, with labels no two share.
fn courses(days: &[&DaySlots]) -> Vec<WeekCourse> {
    let mut found: Vec<WeekCourse> = Vec::new();
    for slot in days.iter().flat_map(|(_, slots)| slots) {
        if let SlotKind::Class(ClassInfo { course, .. }) = &slot.kind {
            if !found.iter().any(|c| c.code == course.code) {
                found.push(WeekCourse {
                    code: course.code.clone(),
                    label: String::new(),
                    name: course.name.clone(),
                    rooms: Vec::new(),
                    times: Vec::new(),
                    hours: 0,
                });
            }
        }
    }
    let names: Vec<Option<String>> = found
        .iter()
        .map(|c| (c.name != c.code).then(|| short_name(&c.name)).flatten())
        .collect();
    let codes: Vec<String> = found.iter().map(|c| short_code(&c.code)).collect();
    let alone = |all: usize| all == 1;
    for (i, course) in found.iter_mut().enumerate() {
        course.label = match &names[i] {
            Some(n) if alone(names.iter().flatten().filter(|o| *o == n).count()) => n.clone(),
            // Two courses that shorten to the same code keep their full ones.
            _ if alone(codes.iter().filter(|o| **o == codes[i]).count()) => codes[i].clone(),
            _ => course.code.clone(),
        };
    }
    found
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

    let mut courses = courses(&days);
    let mut rows = Vec::with_capacity(days.len());
    for (day, slots) in &days {
        let mut cells: Vec<Cell> = Vec::with_capacity(periods.len());
        for period in &periods {
            let slot = slots.iter().find(|s| s.period.no == period.no);
            let next = match slot.map(|s| &s.kind) {
                Some(SlotKind::Class(c)) => courses
                    .iter()
                    .position(|w| w.code == c.course.code)
                    .map_or(Cell::Free, |course| Cell::Class {
                        course,
                        room: c.room.clone().filter(|r| !r.trim().is_empty()),
                        span: 1,
                    }),
                Some(SlotKind::Lunch) => Cell::Lunch,
                Some(SlotKind::Free) | None => Cell::Free,
            };
            // The same class in the same room right after itself is one block.
            if let (
                Some(Cell::Class { course, room, span }),
                Cell::Class {
                    course: next_course,
                    room: next_room,
                    ..
                },
            ) = (cells.last_mut(), &next)
            {
                if *course == *next_course && room == next_room {
                    *span += 1;
                    continue;
                }
            }
            cells.push(next);
        }
        let mut at = 0;
        for cell in &cells {
            let Cell::Class { course, room, span } = cell else {
                at += 1;
                continue;
            };
            let course = &mut courses[*course];
            let start = format_hm(periods[at].start);
            course.times.push(if *span > 1 {
                let end = format_hm(periods[at + span - 1].end);
                format!("{} {start} to {end}", weekday_short(*day))
            } else {
                format!("{} {start}", weekday_short(*day))
            });
            course.hours += span;
            if let Some(room) = room {
                if !course.rooms.contains(room) {
                    course.rooms.push(room.clone());
                }
            }
            at += span;
        }
        rows.push((*day, cells));
    }
    Some(Grid {
        periods,
        rows,
        courses,
    })
}

/// True when the week has a class to show.
pub fn has_week(week: &[DaySlots]) -> bool {
    grid(week).is_some()
}

/// The course spelled out before anything is tapped: today's first, else the
/// week's first.
fn first_course(grid: &Grid, today: Option<Weekday>) -> usize {
    grid.rows
        .iter()
        .filter(|(day, _)| today == Some(*day))
        .flat_map(|(_, cells)| cells)
        .find_map(|cell| match cell {
            Cell::Class { course, .. } => Some(*course),
            _ => None,
        })
        .unwrap_or(0)
}

/// The table and, under it, the tapped course in full. `today` marks a row.
#[component]
pub fn WeekTable(week: Vec<DaySlots>, today: Option<Weekday>) -> Element {
    let mut picked = use_signal(|| None::<String>);
    let Some(grid) = grid(&week) else {
        return rsx! {};
    };
    let shown = picked
        .read()
        .as_ref()
        .and_then(|code| grid.courses.iter().position(|c| c.code == *code))
        .unwrap_or_else(|| first_course(&grid, today));
    rsx! {
        Stack { gap: Space::Lg,
            table { class: "ui-week",
                thead {
                    tr {
                        th { class: "ui-week__day", aria_label: "Day" }
                        for period in &grid.periods {
                            th { key: "{period.no.0}", scope: "col",
                                span { class: "ui-week__line ui-fit", "{format_hm(period.start)}" }
                            }
                        }
                    }
                }
                tbody {
                    for (day, cells) in &grid.rows {
                        tr {
                            key: "{weekday_short(*day)}",
                            class: if today == Some(*day) { "ui-week__today" },
                            th { scope: "row", class: "ui-week__day",
                                span { class: "ui-week__line ui-fit", "{weekday_short(*day)}" }
                            }
                            for (i, cell) in cells.iter().enumerate() {
                                match cell {
                                    Cell::Lunch => rsx! {
                                        td { key: "{i}", class: "ui-week__quiet",
                                            span { class: "ui-week__line ui-fit", "Lunch" }
                                        }
                                    },
                                    Cell::Free => rsx! {
                                        td { key: "{i}", aria_label: "Free" }
                                    },
                                    Cell::Class { course, room, span } => {
                                        let c = &grid.courses[*course];
                                        let code = c.code.clone();
                                        let place = room.as_ref().map(|r| format!(", {r}")).unwrap_or_default();
                                        let on = *course == shown;
                                        rsx! {
                                            td { key: "{i}", colspan: "{span}",
                                                button {
                                                    r#type: "button",
                                                    class: if on { "ui-week__class ui-week__class--on ui-press" } else { "ui-week__class ui-press" },
                                                    aria_pressed: if on { "true" } else { "false" },
                                                    aria_label: "{c.name}, {weekday_name(*day)}{place}",
                                                    onclick: move |_| picked.set(Some(code.clone())),
                                                    span { class: "ui-week__line ui-fit", "{c.label}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            CourseCard { course: grid.courses[shown].clone() }
        }
    }
}

/// The picked course: name, room, code, hours a week and when they are.
#[component]
fn CourseCard(course: WeekCourse) -> Element {
    let code = short_code(&course.code);
    let hours = match course.hours {
        1 => "1 hour a week".to_owned(),
        n => format!("{n} hours a week"),
    };
    let about = if course.name == course.code {
        hours
    } else {
        format!("{code} · {hours}")
    };
    let rooms = course.rooms.join(", ");
    let times = course.times.join(", ");
    rsx! {
        div { class: "ui-week__card", aria_live: "polite",
            div { class: "ui-week__head",
                span { class: "ui-week__name", "{course.name}" }
                if !rooms.is_empty() {
                    span { class: "ui-week__room", "{rooms}" }
                }
            }
            Text { variant: TextVariant::Caption, "{about}" }
            Text { variant: TextVariant::Caption, "{times}" }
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

/// Fixed columns: the table never gets wider than the screen, and a label wider
/// than its cell shrinks (`.ui-fit`).
pub(crate) const CSS: &str = ".ui-week{width:100%;table-layout:fixed;border-collapse:separate;border-spacing:3px;text-align:center;font-variant-numeric:tabular-nums}\
.ui-week th{padding:0;font:var(--type-micro);color:var(--c-text-secondary);vertical-align:middle}\
.ui-week .ui-week__day{width:12%;text-align:left;font:var(--type-label)}\
.ui-week__today .ui-week__day,.ui-week .ui-week__today .ui-week__class{color:var(--c-emphasis)}\
.ui-week td{padding:0;vertical-align:middle}\
.ui-week__quiet{font:var(--type-micro);font-weight:400;color:var(--c-text-muted)}\
.ui-week__class{display:flex;align-items:center;justify-content:center;width:100%;height:60px;border-radius:var(--radius-inner);background:var(--c-surface-alt);color:var(--c-text);font:var(--type-row)}\
.ui-week__class--on{background:var(--c-primary-tint)}\
.ui-week__line{display:block;width:100%;white-space:nowrap;overflow:hidden}\
.ui-week__line.ui-fit{font-size:calc(1em*var(--fit,1))}\
.ui-week__card{display:flex;flex-direction:column;gap:var(--space-xs);padding:var(--space-lg);border-radius:var(--radius-md);background:var(--c-surface-alt)}\
.ui-week__head{display:flex;flex-wrap:wrap;align-items:baseline;justify-content:space-between;gap:var(--space-xxs) var(--space-md)}\
.ui-week__name{flex:1 1 8em;min-width:0;font:var(--type-row);color:var(--c-text)}\
.ui-week__room{font:var(--type-label);color:var(--c-text)}";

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
    fn names_shorten_to_initials() {
        let short = |name| short_name(name).unwrap_or_default();
        assert_eq!(short("Operating Systems"), "OS");
        assert_eq!(short("Probability and Statistics"), "PS");
        assert_eq!(short("Operating Systems Laboratory"), "OS Lab");
        assert_eq!(short("ENGINEERING PHYSICS LAB"), "EP Lab");
        assert_eq!(short("Networks Laboratory"), "Net Lab");
        assert_eq!(short("Engineering Mathematics III"), "EM III");
        assert_eq!(short("Microprocessors"), "Micr");
        assert_eq!(
            short("Design and Analysis of Algorithms with Advanced Data Structures"),
            "DAA"
        );
        assert_eq!(short_name("Laboratory"), None);
        assert_eq!(short_name(""), None);
    }

    #[test]
    fn courses_with_the_same_initials_show_their_codes() {
        let named = |code: &str, name: &str| {
            let SlotKind::Class(mut c) = class(code, "A") else {
                unreachable!()
            };
            c.course.name = name.into();
            SlotKind::Class(c)
        };
        let week = vec![(
            Weekday::Mon,
            vec![
                slot(1, named("SYN301R01", "Computer Networks")),
                slot(2, named("SYN302R01", "Cognitive Neuroscience")),
                slot(3, named("SYN303R01", "Machine Learning")),
            ],
        )];
        let g = grid(&week).unwrap();
        let labels: Vec<&str> = g.courses.iter().map(|c| c.label.as_str()).collect();
        assert_eq!(labels, ["SYN301", "SYN302", "ML"]);
    }

    #[test]
    fn the_card_opens_on_todays_first_class() {
        let week = vec![
            (Weekday::Mon, vec![slot(1, class("SYN1", "A"))]),
            (
                Weekday::Tue,
                vec![slot(1, SlotKind::Free), slot(2, class("SYN2", "A"))],
            ),
        ];
        let g = grid(&week).unwrap();
        assert_eq!(first_course(&g, Some(Weekday::Tue)), 1);
        assert_eq!(first_course(&g, Some(Weekday::Sun)), 0);
        assert_eq!(first_course(&g, None), 0);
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
        let days: Vec<Weekday> = g.rows.iter().map(|(day, _)| *day).collect();
        assert_eq!(days, [Weekday::Mon, Weekday::Tue]);
        assert_eq!(g.periods.len(), 5);
        let monday = &g.rows[0].1;
        assert_eq!(monday.len(), 4);
        assert!(matches!(&monday[1], Cell::Class { span: 2, .. }));
        assert_eq!(monday[2], Cell::Lunch);
        assert!(matches!(&monday[3], Cell::Class { span: 1, .. }));
        assert_eq!(g.rows[1].1, vec![Cell::Free; 5]);
        assert_eq!(g.courses.len(), 2);
        let lab = &g.courses[1];
        assert_eq!(lab.hours, 3);
        assert_eq!(lab.rooms, ["B"]);
        assert_eq!(lab.times, ["Mon 10:00 to 11:50", "Mon 1:00"]);

        let sat = vec![(Weekday::Sat, vec![slot(1, class("SYN1", "A"))])];
        assert_eq!(grid(&sat).unwrap().rows[0].0, Weekday::Sat);
    }

    #[test]
    fn same_course_in_another_room_stays_apart() {
        let week = vec![(
            Weekday::Mon,
            vec![slot(1, class("SYN1", "A")), slot(2, class("SYN1", "B"))],
        )];
        let g = grid(&week).unwrap();
        assert!(matches!(&g.rows[0].1[1], Cell::Class { span: 1, .. }));
        assert_eq!(g.courses[0].rooms, ["A", "B"]);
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
        // Their names shorten alike too ("SYN301R01 name", "SYN301R02 name").
        assert_eq!(g.courses[0].label, "SYN301R01");
        assert_eq!(g.courses[1].label, "SYN301R02");
    }

    #[test]
    fn nothing_without_classes() {
        assert!(!has_week(&[]));
        assert!(!has_week(&[(Weekday::Mon, vec![slot(1, SlotKind::Free)])]));
    }
}
