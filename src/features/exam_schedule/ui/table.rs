//! Wires memoised groups into `crate::ui::DataTable`: sticky group headers,
//! row tones (Past dimmed, Today/Next highlighted), header-tap sorting.

use dioxus::prelude::*;

use crate::features::exam_schedule::logic;
use crate::features::exam_schedule::model::{ExamGroup, ExamRow, ExamStatus, SortDir};
use crate::features::exam_schedule::state::{use_exam_schedule, LoadState};
use crate::ui::{
    CellCtx, DataTable, RowGroup, RowTone, SortState, Space, Stack, TableRow, Text, TextVariant,
};

use super::cells::{kind_tone, venue_text, ExamCell};
use super::columns::{column_of, sort_key, table_columns, ExamColumn};

/// Width below which the table switches to its compact layout.
const COMPACT_BELOW: f64 = 480.0;

/// Row key the table should scroll to (set by `NextExamCard`).
#[derive(Clone, Copy)]
pub struct ScrollTarget(pub Signal<Option<String>>);

fn row_tone(status: ExamStatus) -> RowTone {
    match status {
        ExamStatus::Past => RowTone::Dimmed,
        ExamStatus::Today => RowTone::Accent,
        ExamStatus::Next => RowTone::Highlight,
        ExamStatus::Upcoming | ExamStatus::Undated => RowTone::Normal,
    }
}

fn to_table_group(index: usize, group: &ExamGroup) -> RowGroup {
    // Date headers read "Mon, 08 Dec \u{b7} in 8 days"; kind headers keep the count on the right.
    let (label, caption) = match (&group.subtitle, group.rows.first()) {
        (Some(sub), Some(r)) if r.exam.date.is_some() || group.title == "TBA" => {
            (format!("{} \u{b7} {sub}", group.title), None)
        }
        (sub, _) => (group.title.clone(), sub.clone()),
    };
    RowGroup {
        key: format!("g{index}:{}", group.title),
        label,
        caption,
        tone: row_tone(group.status),
        rows: group
            .rows
            .iter()
            .map(|r| TableRow {
                key: logic::row_key(&r.exam),
                cells: Vec::new(),
                tone: row_tone(r.status),
            })
            .collect(),
    }
}

fn find_row(groups: &[ExamGroup], key: &str) -> Option<ExamRow> {
    groups
        .iter()
        .flat_map(|g| g.rows.iter())
        .find(|r| logic::row_key(&r.exam) == key)
        .cloned()
}

/// The schedule table. Measures width to pick compact layout (< 480 px).
#[component]
pub fn ExamTable() -> Element {
    let (state, derived) = use_exam_schedule();
    let scroll = try_use_context::<ScrollTarget>();
    // Phones first: assume compact until the table reports its width.
    let mut compact = use_signal(|| true);
    let mut open = use_signal(|| None::<String>);
    let mut sort = state.sort;

    let loading = matches!((state.load)(), LoadState::Loading);
    let group_by = (state.group_by)();
    let is_compact = compact();
    let has_venue = state
        .exams
        .read()
        .iter()
        .any(|e| e.venue.is_some() || e.seat.is_some());
    let columns = table_columns(group_by, is_compact, has_venue);

    if loading {
        return rsx! {
            DataTable {
                columns,
                loading_rows: 5,
                compact: is_compact,
                on_width: move |w: f64| compact.set(w < COMPACT_BELOW),
                caption: "Exam schedule",
            }
        };
    }

    let groups = derived.groups.read().clone();
    let table_groups: Vec<RowGroup> = groups
        .iter()
        .enumerate()
        .map(|(i, g)| to_table_group(i, g))
        .collect();
    let (key, dir) = (state.sort)();
    let sort_state = SortState {
        column: column_of(key).key(),
        dir: match dir {
            SortDir::Asc => crate::ui::SortDir::Asc,
            SortDir::Desc => crate::ui::SortDir::Desc,
        },
    };

    let render_cell = use_callback(move |ctx: CellCtx| -> Element {
        let rows = derived.groups.read();
        match (
            find_row(&rows, &ctx.row_key),
            ExamColumn::from_key(ctx.column),
        ) {
            (Some(row), Some(col)) => rsx! { ExamCell { row, col, compact: ctx.compact } },
            _ => rsx! {},
        }
    });

    let render_expanded = use_callback(move |row_key: String| -> Element {
        let Some(row) = find_row(&derived.groups.read(), &row_key) else {
            return rsx! {};
        };
        let time = logic::time_range_label(&row.exam.time);
        let venue = venue_text(&row);
        let note = row.exam.portal_status.clone();
        rsx! {
            Stack { gap: Space::Xs,
                Text { variant: TextVariant::Caption, tone: kind_tone(row.exam.key.kind),
                    "{logic::kind_label(row.exam.key.kind)} exam"
                }
                if !time.is_empty() {
                    Text { variant: TextVariant::Body, "Time: {time}" }
                }
                if let Some(v) = venue {
                    Text { variant: TextVariant::Body, "Venue: {v}" }
                }
                if !note.is_empty() {
                    Text { variant: TextVariant::Caption, muted: true, "{note}" }
                }
            }
        }
    });

    let expanded: Vec<String> = if is_compact {
        open().into_iter().collect()
    } else {
        Vec::new()
    };

    rsx! {
        DataTable {
            columns,
            groups: table_groups,
            compact: is_compact,
            on_width: move |w: f64| compact.set(w < COMPACT_BELOW),
            sort: sort_state,
            on_sort: move |column: &'static str| {
                let Some(next) = ExamColumn::from_key(column).and_then(sort_key) else {
                    return;
                };
                let (cur, dir) = *sort.peek();
                sort.set(if cur == next {
                    (cur, if dir == SortDir::Asc { SortDir::Desc } else { SortDir::Asc })
                } else {
                    (next, SortDir::Asc)
                });
            },
            render_cell,
            expanded,
            on_row_click: move |key: String| {
                if *compact.peek() {
                    let next = if open.peek().as_deref() == Some(key.as_str()) { None } else { Some(key) };
                    open.set(next);
                }
            },
            render_expanded,
            scroll_to: scroll.and_then(|s| (s.0)()),
            caption: "Exam schedule",
        }
    }
}
