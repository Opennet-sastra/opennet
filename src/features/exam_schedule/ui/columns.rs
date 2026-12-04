//! Column specs for `crate::ui::DataTable`. See the table spec in the doc.

use crate::features::exam_schedule::model::{GroupBy, SortKey};
use crate::ui::{ColAlign, ColWidth, Column};

/// Column ids, in display order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExamColumn {
    Date,      // "08 Dec" (hidden when GroupBy::Date: the sticky header shows it)
    Day,       // "Mon"   (merged into Date below the compact breakpoint)
    Time,      // "10:00–13:00" + FN/AN; collapses to "FN"/"AN" when compact
    Course,    // code (mono, bold) over name (1 line, ellipsis)
    Kind,      // Badge; hidden when GroupBy::Kind
    Venue,     // hidden while no row has a venue/seat (sastrakit lacks it)
    Countdown, // right-aligned "in 3 d" / "Today"
}

impl ExamColumn {
    /// Every column in display order.
    pub const ALL: [ExamColumn; 7] = [
        Self::Date,
        Self::Day,
        Self::Time,
        Self::Course,
        Self::Kind,
        Self::Venue,
        Self::Countdown,
    ];

    /// Stable `Column::key` / `CellCtx::column` id.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Date => "date",
            Self::Day => "day",
            Self::Time => "time",
            Self::Course => "course",
            Self::Kind => "kind",
            Self::Venue => "venue",
            Self::Countdown => "countdown",
        }
    }

    /// Inverse of `key`.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.key() == key)
    }
}

/// Visible columns for a group mode, width class and data availability.
pub fn visible_columns(group_by: GroupBy, compact: bool, has_venue: bool) -> Vec<ExamColumn> {
    ExamColumn::ALL
        .into_iter()
        .filter(|col| match col {
            ExamColumn::Date => group_by != GroupBy::Date,
            // Merged into Date when compact.
            ExamColumn::Day => group_by != GroupBy::Date && !compact,
            ExamColumn::Time | ExamColumn::Course | ExamColumn::Countdown => true,
            // Compact shows the kind as a dot before the course code.
            ExamColumn::Kind => group_by != GroupBy::Kind && !compact,
            ExamColumn::Venue => has_venue && !compact,
        })
        .collect()
}

/// Sort key bound to a column header (None = not sortable).
pub fn sort_key(col: ExamColumn) -> Option<SortKey> {
    match col {
        ExamColumn::Date => Some(SortKey::Date),
        ExamColumn::Course => Some(SortKey::Course),
        ExamColumn::Kind => Some(SortKey::Kind),
        _ => None,
    }
}

/// Column bound to a sort key (header highlight).
pub fn column_of(key: SortKey) -> ExamColumn {
    match key {
        SortKey::Date => ExamColumn::Date,
        SortKey::Course => ExamColumn::Course,
        SortKey::Kind => ExamColumn::Kind,
    }
}

/// Header label (short form when compact: "Date", "Time", "Course", "Left").
pub fn header_label(col: ExamColumn, compact: bool) -> &'static str {
    match col {
        ExamColumn::Date => "Date",
        ExamColumn::Day => "Day",
        ExamColumn::Time => "Time",
        ExamColumn::Course => "Course",
        ExamColumn::Kind => "Type",
        ExamColumn::Venue => "Venue",
        ExamColumn::Countdown if compact => "Left",
        ExamColumn::Countdown => "Countdown",
    }
}

/// `DataTable` column definition.
pub fn table_column(col: ExamColumn, compact: bool) -> Column {
    let (align, width) = match col {
        ExamColumn::Date => (ColAlign::Start, ColWidth::Px(64)),
        ExamColumn::Day => (ColAlign::Start, ColWidth::Px(40)),
        ExamColumn::Time if compact => (ColAlign::Start, ColWidth::Px(40)),
        ExamColumn::Time => (ColAlign::Start, ColWidth::Px(104)),
        ExamColumn::Course => (ColAlign::Start, ColWidth::Flex { min: 140 }),
        ExamColumn::Kind => (ColAlign::Center, ColWidth::Px(72)),
        ExamColumn::Venue => (ColAlign::Start, ColWidth::Px(96)),
        ExamColumn::Countdown if compact => (ColAlign::End, ColWidth::Px(64)),
        ExamColumn::Countdown => (ColAlign::End, ColWidth::Px(96)),
    };
    Column {
        key: col.key(),
        title: header_label(col, compact).to_string(),
        align,
        width,
        sortable: sort_key(col).is_some(),
        hide_when_compact: false,
    }
}

/// Columns for the table given the current mode.
pub fn table_columns(group_by: GroupBy, compact: bool, has_venue: bool) -> Vec<Column> {
    visible_columns(group_by, compact, has_venue)
        .into_iter()
        .map(|c| table_column(c, compact))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ExamColumn::*;

    #[test]
    fn visibility_rules() {
        assert_eq!(
            visible_columns(GroupBy::Date, false, false),
            [Time, Course, Kind, Countdown]
        );
        assert_eq!(
            visible_columns(GroupBy::None, false, true),
            [Date, Day, Time, Course, Kind, Venue, Countdown]
        );
        assert_eq!(
            visible_columns(GroupBy::Kind, false, false),
            [Date, Day, Time, Course, Countdown]
        );
        assert_eq!(
            visible_columns(GroupBy::None, true, true),
            [Date, Time, Course, Countdown]
        );
        assert_eq!(
            visible_columns(GroupBy::Date, true, true),
            [Time, Course, Countdown]
        );
    }

    #[test]
    fn sorting_and_labels() {
        assert_eq!(sort_key(Date), Some(SortKey::Date));
        assert_eq!(sort_key(Time), None);
        assert_eq!(header_label(Countdown, true), "Left");
        assert_eq!(ExamColumn::from_key("course"), Some(Course));
        assert_eq!(ExamColumn::from_key("nope"), None);
        assert_eq!(column_of(SortKey::Kind), Kind);
    }
}
