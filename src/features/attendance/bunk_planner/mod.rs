//! Bunk planner: semester-wide bunk budget (overall and per course) from the
//! academic calendar's day orders, the timetable (incl. lab-day choices and
//! slot overrides owned by the timetable feature) and the user's working-day
//! corrections ("recalibrate").

pub mod logic; // working-day counts, semester hours, rotation groups, budgets
pub mod model; // plan inputs and results
pub mod service; // load/save daily hours and working-day corrections
