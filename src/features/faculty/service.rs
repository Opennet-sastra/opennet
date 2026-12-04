//! Faculty directory: one scrape of the public site per session, filtered
//! in memory.

use std::sync::{Arc, Mutex};

/// One directory entry, trimmed to what the list shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Faculty {
    /// Stable staff code from the site.
    pub id: String,
    pub name: String,
    pub designation: String,
    pub department: String,
    pub school: String,
    pub email: Option<String>,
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
        })
        .collect();
    list.sort_by_key(|f| f.name.to_lowercase());
    let list = Arc::new(list);
    if let Ok(mut g) = SESSION.lock() {
        *g = Some(list.clone());
    }
    Ok(list)
}

/// Entries whose name, school, department or designation contain every
/// word of `query` (case-insensitive). An empty query returns everything.
pub fn search(all: &[Faculty], query: &str) -> Vec<Faculty> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    all.iter()
        .filter(|f| {
            let hay = format!("{} {} {} {}", f.name, f.school, f.department, f.designation)
                .to_lowercase();
            words.iter().all(|w| hay.contains(w))
        })
        .cloned()
        .collect()
}

/// "School of Computing · name@sastra.edu" (email omitted when unknown).
pub fn subtitle(f: &Faculty) -> String {
    let place = if f.school.is_empty() {
        &f.department
    } else {
        &f.school
    };
    match (&f.email, place.is_empty()) {
        (Some(e), false) => format!("{place} · {e}"),
        (Some(e), true) => e.clone(),
        (None, _) => place.clone(),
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
        }
    }

    #[test]
    fn search_matches_all_words_any_field() {
        let all = vec![
            f("Asha Rao", "School of Computing", None),
            f("Ravi Kumar", "School of Mechanical Engineering", None),
        ];
        assert_eq!(search(&all, "").len(), 2);
        assert_eq!(search(&all, "asha comp").len(), 1);
        assert_eq!(search(&all, "SCHOOL").len(), 2);
        assert_eq!(search(&all, "zzz").len(), 0);
    }

    #[test]
    fn subtitle_joins_school_and_email() {
        assert_eq!(
            subtitle(&f("A", "School of Computing", Some("a@x.edu"))),
            "School of Computing · a@x.edu"
        );
        assert_eq!(
            subtitle(&f("A", "School of Computing", None)),
            "School of Computing"
        );
    }
}
