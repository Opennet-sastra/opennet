//! Which mess the student eats at.

use crate::features::mess::model::{MessId, MessInfo, MessPrefs};

/// Bundled directory used until the server list is cached: Boys and Girls
/// mess with the portal keywords from the doc ("Mess directory").
pub fn default_directory() -> Vec<MessInfo> {
    todo!()
}

/// Map portal strings (`HostelDetails::mess_name`, `hostel_name`) to a mess.
/// Case-insensitive keyword match, mess name first, then hostel name.
/// `None` when both are empty or nothing matches: never guess a default.
pub fn resolve_mess(mess_name: &str, hostel_name: &str, directory: &[MessInfo]) -> Option<MessId> {
    todo!()
}

/// Effective mess: `prefs.mess_override`, else the portal mapping, else
/// `None` (day scholar or unknown hostel -> card asks the user to choose).
pub fn chosen_mess(
    prefs: &MessPrefs,
    portal_hostel: Option<(&str, &str)>,
    directory: &[MessInfo],
) -> Option<MessId> {
    todo!()
}
