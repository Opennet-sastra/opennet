//! Which mess the student eats at.

use crate::features::mess::model::{Gender, MessId, MessInfo, MessPrefs};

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

/// The mess for a stated gender: Boys Mess for male, Girls Mess for female,
/// `None` for "prefer not to say" or when the directory has no such mess.
pub fn gender_mess(gender: Option<Gender>, directory: &[MessInfo]) -> Option<MessId> {
    let want = match gender? {
        Gender::Male => "boys",
        Gender::Female => "girls",
        Gender::PreferNotToSay => return None,
    };
    directory
        .iter()
        .find(|m| {
            m.id.0.to_lowercase().contains(want)
                || m.name.to_lowercase().contains(want)
                || m.match_keywords.iter().any(|k| k == want)
        })
        .map(|m| m.id.clone())
}

/// Effective mess, in order:
/// 1. the hand-picked `prefs.mess_override`, while the gender is unchanged;
/// 2. the mess for the gender in the student's details;
/// 3. the portal hostel mapping;
/// 4. `None` (card asks the user to choose).
pub fn chosen_mess(
    prefs: &MessPrefs,
    gender: Option<Gender>,
    portal_hostel: Option<(&str, &str)>,
    directory: &[MessInfo],
) -> Option<MessId> {
    if let Some(id) = &prefs.mess_override {
        if prefs.override_gender == gender {
            return Some(id.clone());
        }
    }
    gender_mess(gender, directory).or_else(|| {
        let (mess, hostel) = portal_hostel?;
        resolve_mess(mess, hostel, directory)
    })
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
            override_gender: None,
            pin: None,
        };
        assert_eq!(
            chosen_mess(&over, None, Some(("VINAYA", "")), &dir),
            id("girls_mess")
        );
        assert_eq!(chosen_mess(&MessPrefs::default(), None, None, &dir), None);
    }

    #[test]
    fn gender_picks_the_mess() {
        let dir = default_directory();
        let none = MessPrefs::default();
        let male = Some(Gender::Male);
        let female = Some(Gender::Female);
        assert_eq!(chosen_mess(&none, male, None, &dir), id("boys_mess"));
        assert_eq!(chosen_mess(&none, female, None, &dir), id("girls_mess"));
        // Gender wins over a portal guess.
        assert_eq!(
            chosen_mess(&none, female, Some(("VINAYA", "")), &dir),
            id("girls_mess")
        );
        // "Prefer not to say" falls back to the portal, then to asking.
        let unsaid = Some(Gender::PreferNotToSay);
        assert_eq!(
            chosen_mess(&none, unsaid, Some(("VINAYA", "")), &dir),
            id("boys_mess")
        );
        assert_eq!(chosen_mess(&none, unsaid, None, &dir), None);
    }

    #[test]
    fn hand_pick_holds_until_gender_changes() {
        let dir = default_directory();
        let picked = MessPrefs {
            mess_override: id("boys_mess"),
            override_gender: Some(Gender::Female),
            pin: None,
        };
        assert_eq!(
            chosen_mess(&picked, Some(Gender::Female), None, &dir),
            id("boys_mess")
        );
        assert_eq!(
            chosen_mess(&picked, Some(Gender::Male), None, &dir),
            id("boys_mess")
        );
        let picked_as_male = MessPrefs {
            override_gender: Some(Gender::Male),
            ..picked
        };
        assert_eq!(
            chosen_mess(&picked_as_male, Some(Gender::Female), None, &dir),
            id("girls_mess")
        );
    }
}
