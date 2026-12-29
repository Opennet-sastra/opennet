//! Account UI: one file per component.

mod google_section;
mod welcome;

pub use google_section::{DeleteAccountRow, GoogleAccountRow, GoogleSignOutRow};
pub use welcome::Welcome;
