//! Which mess the student eats at.

use crate::features::mess::model::{MessId, MessInfo, MessPrefs};

/// Bundled directory used until the server list is cached: Boys and Girls
/// mess with the portal keywords from the doc ("Mess directory").
pub fn default_directory() -> Vec<MessInfo> {
    let info = |id: &str, name: &str, words: &[&str]| MessInfo {
        id: MessId(id.into()),
        name: name.into(),
        match_keywords: words.iter().map(|w| (*w).to_string()).collect(),
    };
    vec![
        info(
            "boys_mess",
            "Boys Mess",
            &[
                "vinaya",
                "boys",
                "anasuya",
                "sadananda",
                "ahalya",
                "arundhathi",
            ],
        ),
        info(
            "girls_mess",
            "Girls Mess",
            &[
                "mh",
                "girls",
                "ladies",
                "paramanand",
                "rajalakshmi",
                "sandipani",
                "kamadhenu",
                "vashista",
            ],
        ),
    ]
}

/// Map portal strings (`HostelDetails::mess_name`, `hostel_name`) to a mess.
/// Case-insensitive keyword match, mess name first, then hostel name.
/// `None` when both are empty or nothing matches: never guess a default.
pub fn resolve_mess(mess_name: &str, hostel_name: &str, directory: &[MessInfo]) -> Option<MessId> {
    let find = |text: &str| {
        let lower = text.to_lowercase();
        let words: Vec<&str> = lower
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        directory
            .iter()
            .find(|m| {
                m.match_keywords
                    .iter()
                    .any(|k| words.iter().any(|w| w.starts_with(k.as_str())))
            })
            .map(|m| m.id.clone())
    };
    find(mess_name).or_else(|| find(hostel_name))
}

/// Effective mess: `prefs.mess_override`, else the portal mapping, else
/// `None` (day scholar or unknown hostel -> card asks the user to choose).
pub fn chosen_mess(
    prefs: &MessPrefs,
    portal_hostel: Option<(&str, &str)>,
    directory: &[MessInfo],
) -> Option<MessId> {
    if let Some(id) = &prefs.mess_override {
        return Some(id.clone());
    }
    let (mess, hostel) = portal_hostel?;
    resolve_mess(mess, hostel, directory)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(s: &str) -> Option<MessId> {
        Some(MessId(s.into()))
    }

    #[test]
    fn portal_names_map_to_messes_without_guessing() {
        let dir = default_directory();
        assert_eq!(resolve_mess("VINAYA MESS", "", &dir), id("boys_mess"));
        assert_eq!(resolve_mess("MH MESS", "", &dir), id("girls_mess"));
        assert_eq!(
            resolve_mess("", "Rajalakshmi Vihar", &dir),
            id("girls_mess")
        );
        assert_eq!(resolve_mess("", "Anasuya", &dir), id("boys_mess"));
        assert_eq!(resolve_mess("", "", &dir), None);
        assert_eq!(resolve_mess("", "Some New Block", &dir), None);
        // "mh" only as a word prefix, never inside a word.
        assert_eq!(resolve_mess("", "Ohm hall", &dir), None);

        let over = MessPrefs {
            mess_override: id("girls_mess"),
            pin: None,
        };
        assert_eq!(
            chosen_mess(&over, Some(("VINAYA", "")), &dir),
            id("girls_mess")
        );
        assert_eq!(chosen_mess(&MessPrefs::default(), None, &dir), None);
    }
}
