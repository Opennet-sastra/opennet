//! Pure table helpers (unit-testable, no Dioxus).

use std::cmp::Ordering;

use super::model::{Cell, ColWidth, Column, SortDir, SortState};
use super::rows::{RowGroup, RowTone, TableRow};

/// Indices (into the full column list) of columns shown in this mode: drops
/// `hide_when_compact` columns when `compact`. Used for both header and the
/// built-in `cells` lookup.
pub fn visible_indices(columns: &[Column], compact: bool) -> Vec<usize> {
    columns
        .iter()
        .enumerate()
        .filter(|(_, c)| !(compact && c.hide_when_compact))
        .map(|(i, _)| i)
        .collect()
}

/// CSS `grid-template-columns` for the given visible columns
/// (`Auto` → `auto`, `Px(n)` → `npx`, `Flex{min}` → `minmax(minpx, 1fr)`).
pub fn grid_template(columns: &[&Column]) -> String {
    columns
        .iter()
        .map(|c| match c.width {
            ColWidth::Auto => "auto".to_string(),
            ColWidth::Px(n) => format!("{n}px"),
            ColWidth::Flex { min } => format!("minmax({min}px, 1fr)"),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// True when the measured `width_px` is below `breakpoint_px`.
pub fn is_compact(width_px: f64, breakpoint_px: u16) -> bool {
    width_px < f64::from(breakpoint_px)
}

/// Wraps plain `rows` as a single headerless group so the body renders one
/// code path (`groups` empty + `rows` given).
pub fn as_single_group(rows: &[TableRow]) -> Vec<RowGroup> {
    vec![RowGroup {
        key: String::new(),
        label: String::new(),
        caption: None,
        tone: RowTone::Normal,
        rows: rows.to_vec(),
    }]
}

/// Sort key text for a built-in cell (Stacked → primary, Badge → label).
pub fn cell_sort_key(cell: &Cell) -> &str {
    match cell {
        Cell::Text(t) => t,
        Cell::Stacked { primary, .. } => primary,
        Cell::Badge { label, .. } => label,
        Cell::Toned { text, .. } => text,
        Cell::Empty => "",
    }
}

/// Natural ordering: digit runs compare by numeric value, the rest
/// case-insensitively ("9" < "10").
fn natural_cmp(a: &str, b: &str) -> Ordering {
    let mut ai = a.chars().peekable();
    let mut bi = b.chars().peekable();
    loop {
        match (ai.peek().copied(), bi.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let mut na = String::new();
                while let Some(c) = ai.next_if(char::is_ascii_digit) {
                    na.push(c);
                }
                let mut nb = String::new();
                while let Some(c) = bi.next_if(char::is_ascii_digit) {
                    nb.push(c);
                }
                let (ta, tb) = (na.trim_start_matches('0'), nb.trim_start_matches('0'));
                let ord = ta.len().cmp(&tb.len()).then_with(|| ta.cmp(tb));
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (Some(x), Some(y)) => {
                ai.next();
                bi.next();
                let ord = x.to_lowercase().cmp(y.to_lowercase());
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

/// Optional helper for callers whose rows use built-in cells: stable,
/// numeric-aware ("9" < "10"). Callers with domain keys (dates) sort their own
/// data; the table renders rows in the order given.
pub fn sort_rows(columns: &[Column], rows: &[TableRow], sort: Option<SortState>) -> Vec<TableRow> {
    let mut out = rows.to_vec();
    let Some(sort) = sort else {
        return out;
    };
    let Some(idx) = columns.iter().position(|c| c.key == sort.column) else {
        return out;
    };
    let key = |r: &TableRow| r.cells.get(idx).map_or("", cell_sort_key).to_string();
    out.sort_by(|a, b| {
        let ord = natural_cmp(&key(a), &key(b));
        match sort.dir {
            SortDir::Asc => ord,
            SortDir::Desc => ord.reverse(),
        }
    });
    out
}

/// Suggested next state for a header tap: none → Asc → Desc → none.
pub fn next_sort(current: Option<SortState>, column: &'static str) -> Option<SortState> {
    match current {
        Some(s) if s.column == column => match s.dir {
            SortDir::Asc => Some(SortState {
                column,
                dir: SortDir::Desc,
            }),
            SortDir::Desc => None,
        },
        _ => Some(SortState {
            column,
            dir: SortDir::Asc,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::patterns::data_table::model::ColAlign;

    fn col(key: &'static str, width: ColWidth, hide: bool) -> Column {
        Column {
            key,
            title: key.to_string(),
            align: ColAlign::Start,
            width,
            sortable: true,
            hide_when_compact: hide,
        }
    }

    fn row(key: &str, text: &str) -> TableRow {
        TableRow {
            key: key.to_string(),
            cells: vec![Cell::Text(text.to_string())],
            tone: RowTone::Normal,
        }
    }

    fn keys(rows: &[TableRow]) -> Vec<&str> {
        rows.iter().map(|r| r.key.as_str()).collect()
    }

    #[test]
    fn visible_indices_drop_hidden_when_compact() {
        let cols = [
            col("a", ColWidth::Auto, false),
            col("b", ColWidth::Auto, true),
            col("c", ColWidth::Auto, false),
        ];
        assert_eq!(visible_indices(&cols, false), vec![0, 1, 2]);
        assert_eq!(visible_indices(&cols, true), vec![0, 2]);
    }

    #[test]
    fn template_maps_widths() {
        let a = col("a", ColWidth::Auto, false);
        let b = col("b", ColWidth::Px(64), false);
        let c = col("c", ColWidth::Flex { min: 120 }, false);
        assert_eq!(grid_template(&[&a, &b, &c]), "auto 64px minmax(120px, 1fr)");
        assert_eq!(grid_template(&[]), "");
    }

    #[test]
    fn compact_below_breakpoint_only() {
        assert!(is_compact(479.9, 480));
        assert!(!is_compact(480.0, 480));
    }

    #[test]
    fn single_group_is_headerless() {
        let g = as_single_group(&[row("1", "x"), row("2", "y")]);
        assert_eq!(g.len(), 1);
        assert!(g[0].label.is_empty());
        assert_eq!(g[0].rows.len(), 2);
    }

    #[test]
    fn cell_keys() {
        assert_eq!(cell_sort_key(&Cell::Empty), "");
        assert_eq!(
            cell_sort_key(&Cell::Stacked {
                primary: "P".into(),
                secondary: "S".into()
            }),
            "P"
        );
        assert_eq!(
            cell_sort_key(&Cell::Badge {
                label: "L".into(),
                tone: crate::ui::theme::Tone::Info
            }),
            "L"
        );
    }

    #[test]
    fn sort_is_numeric_aware_and_stable() {
        let cols = [col("n", ColWidth::Auto, false)];
        let rows = [row("a", "10"), row("b", "9"), row("c", "9"), row("d", "2")];
        let asc = sort_rows(
            &cols,
            &rows,
            Some(SortState {
                column: "n",
                dir: SortDir::Asc,
            }),
        );
        assert_eq!(keys(&asc), vec!["d", "b", "c", "a"]);
        let desc = sort_rows(
            &cols,
            &rows,
            Some(SortState {
                column: "n",
                dir: SortDir::Desc,
            }),
        );
        assert_eq!(keys(&desc), vec!["a", "b", "c", "d"]);
    }

    #[test]
    fn sort_without_state_or_column_keeps_order() {
        let cols = [col("n", ColWidth::Auto, false)];
        let rows = [row("a", "b"), row("b", "a")];
        assert_eq!(keys(&sort_rows(&cols, &rows, None)), vec!["a", "b"]);
        let unknown = Some(SortState {
            column: "zzz",
            dir: SortDir::Asc,
        });
        assert_eq!(keys(&sort_rows(&cols, &rows, unknown)), vec!["a", "b"]);
    }

    #[test]
    fn sort_text_case_insensitive() {
        let cols = [col("n", ColWidth::Auto, false)];
        let rows = [row("a", "beta"), row("b", "Alpha")];
        let asc = sort_rows(
            &cols,
            &rows,
            Some(SortState {
                column: "n",
                dir: SortDir::Asc,
            }),
        );
        assert_eq!(keys(&asc), vec!["b", "a"]);
    }

    #[test]
    fn next_sort_cycles() {
        let s1 = next_sort(None, "n");
        assert_eq!(s1.map(|s| s.dir), Some(SortDir::Asc));
        let s2 = next_sort(s1, "n");
        assert_eq!(s2.map(|s| s.dir), Some(SortDir::Desc));
        assert_eq!(next_sort(s2, "n"), None);
        let other = next_sort(s2, "m");
        assert_eq!(other.map(|s| (s.column, s.dir)), Some(("m", SortDir::Asc)));
    }
}
