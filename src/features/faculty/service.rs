//! Faculty directory: one scrape of the public site per session, filtered
//! in memory.

use std::sync::{Arc, Mutex};

/// One directory entry with the full public profile (the school page's
/// profile modal): `https://www.sastra.edu/academics/faculty.html` lists the
/// schools, and each `…/staffprofiles/schools/<school>.php` page holds every
/// member of that school.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Faculty {
    /// Stable staff code from the site.
    pub id: String,
    pub name: String,
    pub designation: String,
    pub department: String,
    pub school: String,
    pub email: Option<String>,
    pub photo_url: Option<String>,
    pub qualifications: Vec<String>,
    pub areas_of_interest: Vec<String>,
    pub orcid_url: Option<String>,
    /// The school page the profile was read from.
    pub source_url: String,
}

/// Directory kept for the rest of the session once fetched.
static SESSION: Mutex<Option<Arc<Vec<Faculty>>>> = Mutex::new(None);

/// The directory fetched earlier this session, if any.
pub fn cached() -> Option<Arc<Vec<Faculty>>> {
    SESSION.lock().ok().and_then(|g| g.clone())
}

/// Returns the session copy, or scrapes the public faculty pages (several
/// requests, one per school) and keeps the result. `force` re-fetches.
pub async fn load(force: bool) -> Result<Arc<Vec<Faculty>>, String> {
    if !force {
        if let Some(c) = cached() {
            return Ok(c);
        }
    }
    let client = sastrakit_scraper::public::public_client();
    let members = sastrakit_scraper::public::faculty::fetch_all_faculty(&client)
        .await
        .map_err(|e| e.to_string())?;
    let mut list: Vec<Faculty> = members
        .into_iter()
        .map(|m| Faculty {
            id: m.id,
            name: m.name,
            designation: m.designation,
            department: m.department,
            school: m.school,
            email: m.email,
            photo_url: m.photo_url,
            qualifications: m.qualifications,
            areas_of_interest: m.areas_of_interest,
            orcid_url: m.orcid_url,
            source_url: m.source_url,
        })
        .collect();
    sort_by_position(&mut list);
    let list = Arc::new(list);
    if let Ok(mut g) = SESSION.lock() {
        *g = Some(list.clone());
    }
    Ok(list)
}

/// Seniority of a designation, lower = more senior: leadership (Vice
/// Chancellor, Dean, Director, Head) first, then Professor, Associate,
/// Senior Assistant, Assistant, then everyone else (teaching assistants,
/// research staff, unknown).
pub fn position_rank(designation: &str) -> u8 {
    let d = designation.to_lowercase();
    let has = |w: &str| d.contains(w);
    if has("chancellor") || has("dean") || has("director") || has("registrar") {
        0
    } else if has("head") || d.starts_with("hod") {
        1
    } else if has("assistant") && has("senior") {
        4
    } else if has("assistant") && has("professor") {
        5
    } else if has("associate") && has("professor") {
        3
    } else if has("professor") {
        2
    } else {
        6
    }
}

/// Most senior first; same rank by name.
pub fn sort_by_position(list: &mut [Faculty]) {
    list.sort_by(|a, b| {
        position_rank(&a.designation)
            .cmp(&position_rank(&b.designation))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}

/// Every school with its member count, alphabetical.
pub fn schools(all: &[Faculty]) -> Vec<(String, u32)> {
    let mut counts: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
    for f in all {
        if !f.school.is_empty() {
            *counts.entry(f.school.clone()).or_default() += 1;
        }
    }
    counts.into_iter().collect()
}

/// Shorter chip label: "School of Computing" -> "Computing".
pub fn school_short(school: &str) -> &str {
    school
        .strip_prefix("School of ")
        .or_else(|| school.strip_prefix("school of "))
        .unwrap_or(school)
}

/// Entries in `school` (all schools when `None`) whose name, school,
/// department, designation or areas of interest contain every word of
/// `query` (case-insensitive). Keeps the input order.
pub fn search(all: &[Faculty], query: &str, school: Option<&str>) -> Vec<Faculty> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    all.iter()
        .filter(|f| school.is_none_or(|s| f.school == s))
        .filter(|f| {
            let hay = format!(
                "{} {} {} {} {}",
                f.name,
                f.school,
                f.department,
                f.designation,
                f.areas_of_interest.join(" ")
            )
            .to_lowercase();
            words.iter().all(|w| hay.contains(w))
        })
        .cloned()
        .collect()
}

/// List subtitle: "Professor · Computer Science" (falls back to the school).
pub fn role_line(f: &Faculty) -> String {
    let place = if f.department.is_empty() {
        &f.school
    } else {
        &f.department
    };
    match (f.designation.is_empty(), place.is_empty()) {
        (false, false) => format!("{} · {place}", f.designation),
        (false, true) => f.designation.clone(),
        (true, _) => place.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(name: &str, school: &str, email: Option<&str>) -> Faculty {
        Faculty {
            id: name.into(),
            name: name.into(),
            designation: "Professor".into(),
            department: "CSE".into(),
            school: school.into(),
            email: email.map(Into::into),
            photo_url: None,
            qualifications: Vec::new(),
            areas_of_interest: vec!["Machine Learning".into()],
            orcid_url: None,
            source_url: String::new(),
        }
    }

    fn with_role(name: &str, role: &str) -> Faculty {
        Faculty {
            designation: role.into(),
            ..f(name, "School of Computing", None)
        }
    }

    #[test]
    fn sorted_by_position_then_name() {
        let mut list = vec![
            with_role("Zed", "Assistant Professor"),
            with_role("Amy", "Assistant Professor - III"),
            with_role("Bob", "Senior Assistant Professor"),
            with_role("Cat", "Associate Professor"),
            with_role("Dan", "Professor"),
            with_role("Eve", "Dean"),
            with_role("Fay", "Teaching Assistant"),
        ];
        sort_by_position(&mut list);
        let names: Vec<&str> = list.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["Eve", "Dan", "Cat", "Bob", "Amy", "Zed", "Fay"]);
    }

    #[test]
    fn school_filter_and_counts() {
        let all = vec![
            f("Asha", "School of Computing", None),
            f("Ravi", "School of Mechanical Engineering", None),
            f("Uma", "School of Computing", None),
        ];
        assert_eq!(search(&all, "", Some("School of Computing")).len(), 2);
        assert_eq!(search(&all, "ravi", Some("School of Computing")).len(), 0);
        assert_eq!(
            schools(&all),
            [
                ("School of Computing".to_string(), 2),
                ("School of Mechanical Engineering".to_string(), 1)
            ]
        );
        assert_eq!(school_short("School of Computing"), "Computing");
    }

    #[test]
    fn search_matches_all_words_any_field() {
        let all = vec![
            f("Asha Rao", "School of Computing", None),
            f("Ravi Kumar", "School of Mechanical Engineering", None),
        ];
        assert_eq!(search(&all, "", None).len(), 2);
        assert_eq!(search(&all, "asha comp", None).len(), 1);
        assert_eq!(search(&all, "SCHOOL", None).len(), 2);
        assert_eq!(search(&all, "machine", None).len(), 2);
        assert_eq!(search(&all, "zzz", None).len(), 0);
    }

    #[test]
    fn role_line_prefers_department() {
        assert_eq!(
            role_line(&f("A", "School of Computing", None)),
            "Professor · CSE"
        );
    }
}
