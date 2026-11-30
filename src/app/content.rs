//! The current screen: maps `Tab` to a feature's view.

use dioxus::prelude::*;

use super::{AppState, Tab};
use crate::features::{
    academic_calendar::ui::CalendarView,
    attendance::{
        hostel::ui::HostelView,
        ui::{AbsentHoursView, AttendanceView},
    },
    campus_map::CampusMap,
    cgpa::ui::{CoursesView, GradesView},
    curriculum::ui::{CurriculumView, ProgramDetailView},
    exam_schedule::ui::ExamsView,
    faculty::ui::{FacultyDetailView, FacultyView},
    internal_marks::ui::MarksView,
    news::ui::UpdatesView,
    profile::ui::ProfileView,
};

/// White card holding the current screen.
#[component]
pub fn Content() -> Element {
    rsx! {
        div {
            style: "min-width: 0; background: white; padding: 16px; border-radius: 9px; \
                    border: 1px solid #e2e8f0; box-shadow: 0 1px 3px rgba(0,0,0,0.04);",
            CurrentScreen {}
        }
    }
}

#[component]
fn CurrentScreen() -> Element {
    let app = use_context::<AppState>();
    let AppState {
        mut tab,
        mut selected_program,
        mut selected_faculty,
        ..
    } = app;
    let current = tab();
    if current.needs_login() && !(app.logged_in)() {
        return rsx! { p { "Please sign in to access this section." } };
    }
    let portal = app.portal.read();
    let public = app.public.read();
    let loading = (app.public_loading)();

    match current {
        Tab::Profile => rsx! { ProfileView { profile: portal.profile.clone() } },
        Tab::Attendance => rsx! { AttendanceView { list: portal.attendance.clone() } },
        Tab::Marks => rsx! { MarksView { list: portal.marks.clone() } },
        Tab::Grades => rsx! { GradesView { gpa: portal.gpa.clone(), list: portal.grades.clone() } },
        Tab::Exams => rsx! { ExamsView { list: portal.exams.clone() } },
        Tab::Hostel => rsx! { HostelView { hostel: portal.hostel.clone() } },
        Tab::Absent => rsx! { AbsentHoursView { list: portal.absent_hours.clone() } },
        Tab::Courses => rsx! { CoursesView { list: portal.course_history.clone() } },
        Tab::Updates => rsx! {
            UpdatesView {
                academic_updates: public.academic_updates.clone(),
                news_events: public.news_events.clone(),
                loading,
            }
        },
        Tab::Curriculum => match selected_program() {
            Some(program) => {
                rsx! { ProgramDetailView { program, on_back: move |_| selected_program.set(None) } }
            }
            None => rsx! {
                CurriculumView {
                    list: public.curriculum.clone(),
                    loading,
                    on_select: move |p| selected_program.set(Some(p)),
                }
            },
        },
        Tab::Faculty => match selected_faculty() {
            Some(member) => {
                rsx! { FacultyDetailView { member, on_back: move |_| selected_faculty.set(None) } }
            }
            None => rsx! {
                FacultyView {
                    list: public.faculty.clone(),
                    loading,
                    on_select: move |f| selected_faculty.set(Some(f)),
                }
            },
        },
        Tab::Calendar => rsx! { CalendarView { list: public.calendar.clone(), loading } },
        Tab::Map => rsx! { CampusMap { on_close: move |()| tab.set(Tab::Updates) } },
    }
}
