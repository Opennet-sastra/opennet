//! Student portal views (after login): profile, attendance, marks, grades, ...

use dioxus::prelude::*;

use crate::components::InfoRow;

#[component]
pub fn ProfileView(profile: Option<sastrakit::StudentProfile>) -> Element {
    if let Some(p) = profile {
        rsx! {
            div {
                h2 { style: "font-size: 1.1rem; margin-top: 0;", "Student Profile" }
                InfoRow { label: "Student ID", value: p.student_id }
                InfoRow { label: "Name", value: p.name }
                InfoRow { label: "Program", value: p.program }
                InfoRow { label: "Institution", value: p.institution }
                InfoRow { label: "Semester", value: p.semester }
            }
        }
    } else {
        rsx! { p { "No profile information available." } }
    }
}

#[component]
pub fn AttendanceView(list: Vec<sastrakit::AttendanceRecord>) -> Element {
    rsx! {
        div {
            h2 { style: "font-size: 1.1rem; margin-top: 0;", "Attendance (Course-wise)" }
            if list.is_empty() {
                p { "No attendance records found." }
            } else {
                div {
                    style: "overflow-x: auto;",
                    table {
                        style: "width: 100%; border-collapse: collapse; font-size: 0.85rem;",
                        thead {
                            tr {
                                style: "background: #f8fafc; text-align: left;",
                                th { style: "padding: 8px; border-bottom: 2px solid #e2e8f0;", "Course" }
                                th { style: "padding: 8px; border-bottom: 2px solid #e2e8f0; text-align: center;", "Attended" }
                                th { style: "padding: 8px; border-bottom: 2px solid #e2e8f0; text-align: center;", "%" }
                            }
                        }
                        tbody {
                            for item in list {
                                tr {
                                    style: "border-bottom: 1px solid #f1f5f9;",
                                    td { style: "padding: 8px;",
                                        div { style: "font-weight: 600;", "{item.code}" }
                                        div { style: "color: #64748b; font-size: 0.75rem;", "{item.description}" }
                                    }
                                    td { style: "padding: 8px; text-align: center;", "{item.present} / {item.total}" }
                                    td {
                                        style: "padding: 8px; text-align: center; font-weight: bold; \
                                                color: if item.percentage < 75 { \"#dc2626\" } else { \"#16a34a\" };",
                                        "{item.percentage}%"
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

#[component]
pub fn MarksView(list: Vec<sastrakit::InternalMark>) -> Element {
    rsx! {
        div {
            h2 { style: "font-size: 1.1rem; margin-top: 0;", "Internal Marks" }
            if list.is_empty() {
                p { "No marks recorded." }
            } else {
                div {
                    style: "overflow-x: auto;",
                    table {
                        style: "width: 100%; border-collapse: collapse; font-size: 0.85rem;",
                        thead {
                            tr {
                                style: "background: #f8fafc; text-align: left;",
                                th { style: "padding: 8px;", "Course" }
                                th { style: "padding: 8px;", "Component" }
                                th { style: "padding: 8px; text-align: right;", "Marks" }
                            }
                        }
                        tbody {
                            for item in list {
                                tr {
                                    style: "border-bottom: 1px solid #f1f5f9;",
                                    td { style: "padding: 8px;",
                                        div { style: "font-weight: 600;", "{item.code}" }
                                        div { style: "color: #64748b; font-size: 0.75rem;", "{item.description}" }
                                    }
                                    td { style: "padding: 8px;", "{item.component}" }
                                    td { style: "padding: 8px; text-align: right; font-weight: 600;", "{item.marks} / {item.max_marks}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn GradesView(
    gpa: Option<sastrakit::GpaSummary>,
    list: Vec<sastrakit::GradeRecord>,
) -> Element {
    rsx! {
        div {
            h2 { style: "font-size: 1.1rem; margin-top: 0;", "Grades & GPA" }
            if let Some(summary) = gpa {
                div {
                    style: "background: #eff6ff; padding: 12px; border-radius: 6px; margin-bottom: 16px;",
                    if let Some(cgpa) = summary.cgpa {
                        div { style: "font-size: 1.1rem; font-weight: bold; color: #1e40af;", "CGPA: {cgpa}" }
                    }
                    if !summary.sgpa_list.is_empty() {
                        div {
                            style: "display: flex; gap: 12px; margin-top: 8px; flex-wrap: wrap;",
                            for (sem, sgpa) in summary.sgpa_list {
                                span { style: "font-size: 0.85rem; color: #1e3a8a;", "Sem {sem}: {sgpa}" }
                            }
                        }
                    }
                }
            }
            if list.is_empty() {
                p { "No grades recorded." }
            } else {
                div {
                    style: "overflow-x: auto;",
                    table {
                        style: "width: 100%; border-collapse: collapse; font-size: 0.85rem;",
                        thead {
                            tr {
                                style: "background: #f8fafc; text-align: left;",
                                th { style: "padding: 8px;", "Sem" }
                                th { style: "padding: 8px;", "Course" }
                                th { style: "padding: 8px; text-align: center;", "Grade" }
                            }
                        }
                        tbody {
                            for item in list {
                                tr {
                                    style: "border-bottom: 1px solid #f1f5f9;",
                                    td { style: "padding: 8px;", "{item.semester}" }
                                    td { style: "padding: 8px;",
                                        div { style: "font-weight: 600;", "{item.code}" }
                                        div { style: "color: #64748b; font-size: 0.75rem;", "{item.description}" }
                                    }
                                    td { style: "padding: 8px; text-align: center; font-weight: bold;", "{item.grade}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ExamsView(list: Vec<sastrakit::ExamScheduleItem>) -> Element {
    rsx! {
        div {
            h2 { style: "font-size: 1.1rem; margin-top: 0;", "Exam Schedule" }
            if list.is_empty() {
                p { "No upcoming exams scheduled." }
            } else {
                div {
                    style: "overflow-x: auto;",
                    table {
                        style: "width: 100%; border-collapse: collapse; font-size: 0.85rem;",
                        thead {
                            tr {
                                style: "background: #f8fafc; text-align: left;",
                                th { style: "padding: 8px;", "Date / Time" }
                                th { style: "padding: 8px;", "Course" }
                                th { style: "padding: 8px;", "Status" }
                            }
                        }
                        tbody {
                            for item in list {
                                tr {
                                    style: "border-bottom: 1px solid #f1f5f9;",
                                    td { style: "padding: 8px;", "{item.date} {item.time}" }
                                    td { style: "padding: 8px;",
                                        div { style: "font-weight: 600;", "{item.code}" }
                                        div { style: "color: #64748b; font-size: 0.75rem;", "{item.description}" }
                                    }
                                    td { style: "padding: 8px;", "{item.status}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn HostelView(hostel: Option<sastrakit::HostelDetails>) -> Element {
    if let Some(h) = hostel {
        rsx! {
            div {
                h2 { style: "font-size: 1.1rem; margin-top: 0;", "Hostel Details" }
                InfoRow { label: "Hostel Name", value: h.hostel_name }
                InfoRow { label: "Room No", value: h.room_no }
                InfoRow { label: "Allocation Date", value: h.allocation_date }
                InfoRow { label: "Mess Name", value: h.mess_name }
            }
        }
    } else {
        rsx! { p { "No hostel allocation found." } }
    }
}

#[component]
pub fn AbsentHoursView(list: Vec<sastrakit::AbsentHourRecord>) -> Element {
    rsx! {
        div {
            h2 { style: "font-size: 1.1rem; margin-top: 0;", "Absent Hours" }
            if list.is_empty() {
                p { "No absent hours recorded." }
            } else {
                div {
                    style: "overflow-x: auto;",
                    table {
                        style: "width: 100%; border-collapse: collapse; font-size: 0.85rem;",
                        thead {
                            tr {
                                style: "background: #f8fafc; text-align: left;",
                                th { style: "padding: 8px;", "Date" }
                                th { style: "padding: 8px;", "Course" }
                                th { style: "padding: 8px; text-align: center;", "Hour" }
                            }
                        }
                        tbody {
                            for item in list {
                                tr {
                                    style: "border-bottom: 1px solid #f1f5f9;",
                                    td { style: "padding: 8px;", "{item.date}" }
                                    td { style: "padding: 8px;",
                                        div { style: "font-weight: 600;", "{item.code}" }
                                        div { style: "color: #64748b; font-size: 0.75rem;", "{item.description}" }
                                    }
                                    td { style: "padding: 8px; text-align: center;", "{item.hour}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn CoursesView(list: Vec<sastrakit::CourseHistoryItem>) -> Element {
    rsx! {
        div {
            h2 { style: "font-size: 1.1rem; margin-top: 0;", "Course History" }
            if list.is_empty() {
                p { "No course history found." }
            } else {
                div {
                    style: "overflow-x: auto;",
                    table {
                        style: "width: 100%; border-collapse: collapse; font-size: 0.85rem;",
                        thead {
                            tr {
                                style: "background: #f8fafc; text-align: left;",
                                th { style: "padding: 8px;", "Course" }
                                th { style: "padding: 8px; text-align: center;", "Sem" }
                                th { style: "padding: 8px; text-align: center;", "Credits" }
                            }
                        }
                        tbody {
                            for item in list {
                                tr {
                                    style: "border-bottom: 1px solid #f1f5f9;",
                                    td { style: "padding: 8px;",
                                        div { style: "font-weight: 600;", "{item.code}" }
                                        div { style: "color: #64748b; font-size: 0.75rem;", "{item.description}" }
                                    }
                                    td { style: "padding: 8px; text-align: center;", "{item.semester}" }
                                    td { style: "padding: 8px; text-align: center;", "{item.credits}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
