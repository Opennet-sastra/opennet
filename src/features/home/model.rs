//! Plain data types the home widgets render. Built by `service`, never fetched by widgets.

/// Calendar date for "today", supplied by the caller so the service stays pure/testable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Today {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub weekday: Weekday,
}

/// Day of week; also used as the timetable day-order key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

/// What kind of day today is (drives the Today tile and hides the class list).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DayStatus {
    ClassDay,
    Saturday,
    Sunday,
    Holiday,
    Exam,
    /// Short calendar event label.
    Event(String),
}

/// Single source of truth for "today": status plus the effective day order (Saturday swaps).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TodayInfo {
    pub status: DayStatus,
    /// Weekday whose timetable applies today; `None` when there are no classes.
    pub day_order: Option<Weekday>,
}

/// Per-hour attendance mark for one timetable slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HourMark {
    Present,
    Absent,
    OnDuty,
    NotEntered,
}

/// One subject period in today's class list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassSlot {
    pub period: u8,
    pub time_label: String,
    pub course_code: String,
    pub course_name: String,
    pub mark: HourMark,
}

/// Overall attendance totals across all courses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttendanceSummary {
    pub percentage: f32,
    pub present: u32,
    pub absent: u32,
    pub total: u32,
}

/// Values behind the three stat tiles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatTiles {
    pub cgpa: Option<String>,
    /// User preference: mask the CGPA value.
    pub cgpa_hidden: bool,
    pub today: DayStatus,
    /// Outstanding fee in whole rupees; `None` until the fees feature provides it.
    pub fee_due_inr: Option<u64>,
}

/// Greeting header data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Greeting {
    pub name: String,
    pub student_id: String,
}

/// Where a home widget or quick link navigates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HomeTarget {
    Timetable,
    Attendance,
    Cgpa,
    AcademicCalendar,
    Fee,
    InternalMarks,
    ExamSchedule,
    Syllabus,
    HostelAttendance,
    Notifications,
    LostAndFound,
    Cafe,
}

/// One tile in the quick-link grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuickLink {
    pub title: &'static str,
    pub target: HomeTarget,
}

/// One ticker announcement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TickerItem {
    pub text: String,
    pub url: Option<String>,
}

/// User preferences that affect the home screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HomePrefs {
    pub show_gpa: bool,
}

/// Everything the home screen renders, derived in one pass.
#[derive(Clone, Debug, PartialEq)]
pub struct HomeSummary {
    pub greeting: Option<Greeting>,
    pub today: TodayInfo,
    pub classes: Vec<ClassSlot>,
    pub attendance: Option<AttendanceSummary>,
    pub stats: StatTiles,
    pub quick_links: Vec<QuickLink>,
    pub ticker: Vec<TickerItem>,
    pub is_hosteller: bool,
}
