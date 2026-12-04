//! Cache-first reads of the registered courses; the only network call is the
//! explicit refresh (Retry / pull-to-refresh).

use sastrakit::{CourseView, Freshness, Resource, Sastrakit, SyncOptions};

/// Registered courses of the latest stored semester (no network).
pub fn read(kit: &Sastrakit) -> Result<Vec<CourseView>, String> {
    kit.courses(None).map_err(|e| e.to_string())
}

/// Whether the latest courses sync attempt failed.
pub fn last_failed(kit: &Sastrakit) -> bool {
    kit.sync_status().ok().is_some_and(|rows| {
        rows.into_iter()
            .any(|s| s.resource == Resource::Courses && s.freshness == Freshness::Failed)
    })
}

/// Forces a refresh of the course registration.
pub async fn refresh(kit: &Sastrakit) -> Result<(), String> {
    let report = kit
        .sync(SyncOptions::only([Resource::Courses]))
        .await
        .map_err(|e| e.to_string())?;
    match report.failed.iter().find(|(r, _)| *r == Resource::Courses) {
        Some((_, kind)) => Err(format!("{kind:?}")),
        None => Ok(()),
    }
}

/// "CS301 · 4 credits" (credits omitted when unknown).
pub fn subtitle(course: &CourseView) -> String {
    match course.credits {
        Some(1) => format!("{} · 1 credit", course.course_code),
        Some(c) => format!("{} · {c} credits", course.course_code),
        None => course.course_code.clone(),
    }
}

/// First letter of the title (or code) for the row's circle.
pub fn initial(course: &CourseView) -> String {
    course
        .course_title
        .as_deref()
        .unwrap_or(&course.course_code)
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn course(code: &str, title: Option<&str>, credits: Option<u32>) -> CourseView {
        CourseView {
            course_code: code.into(),
            base_code: code.into(),
            course_title: title.map(Into::into),
            credits,
            category: None,
            section: None,
            faculty_name: None,
            semester_no: None,
            gcr_code: None,
        }
    }

    #[test]
    fn subtitle_pluralises() {
        assert_eq!(
            subtitle(&course("CS301", None, Some(4))),
            "CS301 · 4 credits"
        );
        assert_eq!(
            subtitle(&course("CS301", None, Some(1))),
            "CS301 · 1 credit"
        );
        assert_eq!(subtitle(&course("CS301", None, None)), "CS301");
    }

    #[test]
    fn initial_prefers_title() {
        assert_eq!(initial(&course("CS301", Some("dbms"), None)), "D");
        assert_eq!(initial(&course("CS301", None, None)), "C");
    }
}
