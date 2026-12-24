//! Auth UI: one file per component.

mod account_switcher;
mod credentials_dialog;
pub(crate) mod onboarding;
mod redirect;
mod screen;
mod startup_error;
pub(crate) mod sync_status;

pub use account_switcher::{
    account_subtitle, ordered_accounts, start_add_account, switch_account, AccountSheet,
    ProfileButton,
};
pub use credentials_dialog::CredentialsDialog;
pub use onboarding::{mark_step_done, Onboarding};
pub use redirect::RedirectTo;
pub use screen::Login;
pub use startup_error::StartupError;
pub use sync_status::SyncStatus;
