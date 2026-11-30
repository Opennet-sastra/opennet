//! Column, built-in cell and sort types.

use crate::ui::theme::Tone;

/// Horizontal alignment of a column's header and cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColAlign {
    #[default]
    Start,
    Center,
    /// Use for numbers/countdowns (also enables tabular figures).
    End,
}

/// Column sizing (becomes one `grid-template-columns` track).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColWidth {
    /// Fit content (`auto`).
    #[default]
    Auto,
    /// Fixed px.
    Px(u16),
    /// Takes remaining space, never narrower than `min` px
    /// (`minmax(<min>px, 1fr)`); several Flex columns share equally.
    Flex { min: u16 },
}

/// Column definition.
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    /// Stable id: sort key, `render_cell` dispatch, aria ids.
    pub key: &'static str,
    /// Header text (callers pass the short form when compact).
    pub title: String,
    pub align: ColAlign,
    pub width: ColWidth,
    /// Header is tappable and emits `on_sort(key)`.
    pub sortable: bool,
    /// Dropped from header and rows while the table is compact.
    pub hide_when_compact: bool,
}

/// Built-in cell content. For richer cells pass `render_cell` to DataTable.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Text(String),
    /// Two lines: primary + muted secondary (e.g. course code over name).
    Stacked {
        primary: String,
        secondary: String,
    },
    /// Inline `Badge`.
    Badge {
        label: String,
        tone: Tone,
    },
    /// Toned text (e.g. low marks in Danger).
    Toned {
        text: String,
        tone: Tone,
    },
    Empty,
}

/// Sort direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDir {
    Asc,
    Desc,
}

/// Current sort. Always owned by the caller (controlled `sort` + `on_sort`);
/// the table only renders the indicator and never reorders rows itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SortState {
    pub column: &'static str,
    pub dir: SortDir,
}
