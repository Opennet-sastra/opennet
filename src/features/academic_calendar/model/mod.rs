//! Plain data types for the academic calendar. No IO, no Dioxus, no clock.
//!
//! Dates reuse `timetable::model::LocalDate` / `Weekday`; per-date day order
//! is exported to consumers as `timetable::model::{CalendarDay, DayOrder}`.

mod day;
mod event;
mod semester;
mod snapshot;
mod track;
mod view;

pub use day::{DayEntry, DayKind};
pub use event::{CalendarEvent, EventCategory, EventId, ExamKind};
pub use semester::{Semester, SemesterBounds, Term};
pub use snapshot::{AcademicCalendar, DateNotes, Revision};
pub use track::{CalendarTrack, Campus, TrackId};
pub use view::{AgendaItem, CalendarFilter, DayCell, MonthCursor, MonthGrid, UpcomingSummary};

pub use crate::features::timetable::model::{
    CalendarDay, DayOrder, LocalDate, NoClassReason, Weekday,
};
