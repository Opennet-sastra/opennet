//! Auth UI: one file per component.

mod account_switcher;
mod credentials_dialog;
mod redirect;
mod screen;
mod sign_out;
mod startup_error;
mod sync_status;

pub use account_switcher::{AccountSheet, ProfileButton};
pub use credentials_dialog::CredentialsDialog;
pub use redirect::RedirectTo;
pub use screen::Login;
pub use sign_out::SignOutSection;
pub use startup_error::StartupError;
pub use sync_status::SyncStatus;
