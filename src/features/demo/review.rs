//! The login for Google's app reviewers: a username and password that open
//! the demo from the portal sign-in form. Play Console asks for one, and a
//! real student login can't be shared.
//!
//! Only in Google Play builds, set by `play.yml` from the repository's
//! `REVIEW_USER` variable and `REVIEW_PASSWORD` secret. It reaches nothing but the
//! demo's made-up data, which "Try the demo" opens without a password.

const USER: Option<&str> = option_env!("OPENNET_REVIEW_USER");
const PASSWORD: Option<&str> = option_env!("OPENNET_REVIEW_PASSWORD");

/// The login this build was made with, if any.
fn configured() -> Option<(&'static str, &'static str)> {
    if !crate::core::channel::PLAY {
        return None;
    }
    let set = |v: Option<&'static str>| v.map(str::trim).filter(|v| !v.is_empty());
    set(USER).zip(set(PASSWORD))
}

/// This build has a reviewer login, so the register number field must accept
/// letters.
pub fn has_login() -> bool {
    configured().is_some()
}

/// Whether these are the reviewer's details.
pub fn is_login(user: &str, password: &str) -> bool {
    configured().is_some_and(|login| matches(login, user, password))
}

/// Phones capitalise the first letter and add spaces: neither matters.
fn matches((want_user, want_password): (&str, &str), user: &str, password: &str) -> bool {
    user.trim().eq_ignore_ascii_case(want_user) && password.trim() == want_password
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_right_login_matches() {
        let login = ("reviewer", "12345");
        assert!(matches(login, "reviewer", "12345"));
        assert!(matches(login, " Reviewer ", "12345 "));
        assert!(!matches(login, "reviewer", "1234"));
        assert!(!matches(login, "128156078", "12345"));
        assert!(!matches(login, "", ""));
    }

    #[test]
    fn other_builds_have_no_reviewer_login() {
        assert!(!has_login());
        assert!(!is_login("", ""));
    }
}
