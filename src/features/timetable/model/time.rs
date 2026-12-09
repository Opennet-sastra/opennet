//! Time primitives and the bell schedule (periods are 1-based).

/// Day of the week. Only `Mon..=Sat` are teaching days; `Sun` exists so
/// "today" can always be represented.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

/// The six teaching days in display order.
pub const TEACHING_DAYS: [Weekday; 6] = [
    Weekday::Mon,
    Weekday::Tue,
    Weekday::Wed,
    Weekday::Thu,
    Weekday::Fri,
    Weekday::Sat,
];

/// Wall-clock time as minutes since local midnight (0..1440).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClockTime(pub u16);

/// Local calendar date (no timezone; built at the edge from the device clock).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

/// Local date + time; the single "now" value passed into all logic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalDateTime {
    pub date: LocalDate,
    pub time: ClockTime,
}

/// 1-based period number within a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PeriodNo(pub u8);
/// One teaching hour with its real start/end times.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeriodSlot {
    pub no: PeriodNo,
    pub start: ClockTime,
    pub end: ClockTime,
}

/// The day's bell schedule. Gaps between consecutive periods are breaks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BellSchedule {
    /// Periods in chronological order, non-overlapping.
    pub periods: Vec<PeriodSlot>,
    /// Periods that can become lunch, in preference order (first free one wins).
    pub lunch_candidates: Vec<PeriodNo>,
    /// Periods that start a two-hour lab block (lab pairs are `(n, n+1)`).
    pub lab_block_starts: Vec<PeriodNo>,
}
