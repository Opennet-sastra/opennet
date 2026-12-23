//! The standalone screens the old Settings list was split into. Each is a
//! `Screen` with a Back `TopBar` around the sections it owns.

use dioxus::prelude::*;

use super::super::model::{section, SectionId};
use super::super::state::use_settings_state;
use super::account::{GoogleSection, PortalAccountsSection, ProfileSection};
use super::confirm::ConfirmHost;
use super::dev_tools::DevToolsSection;
use super::notifications::NotificationsSection;
use super::sign_out::SignOutSection;
use super::themes_screen::ThemeGallery;
use crate::ui::layout::{Route, Screen, TopBar};
use crate::ui::primitives::{EmptyState, IconName};

/// Account: the profile, portal accounts (switch / add), the Google account,
/// then sign out (which asks for confirmation).
#[component]
pub fn AccountScreen() -> Element {
    let state = use_settings_state();
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Account", back: true } },
            ProfileSection {}
            PortalAccountsSection {}
            GoogleSection {}
            SignOutSection { spec: section(SectionId::SignOut), state }
        }
        ConfirmHost { state }
    }
}

/// Themes: live preview, theme rail, mode and typeface, then Apply.
#[component]
pub fn ThemesScreen() -> Element {
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Themes", back: true } },
            ThemeGallery {}
        }
    }
}

/// Notifications that arrive while the app is closed.
#[component]
pub fn NotificationsScreen() -> Element {
    let state = use_settings_state();
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Notifications", back: true } },
            NotificationsSection { spec: section(SectionId::Notifications), state }
        }
    }
}

/// Developer tools, shown directly. Builds without them get an empty state.
#[component]
pub fn DevToolsScreen() -> Element {
    let state = use_settings_state();
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Developer tools", back: true } },
            if crate::core::channel::DEVELOPER_TOOLS {
                DevToolsSection { spec: section(SectionId::DevTools), state }
            } else {
                EmptyState {
                    icon: IconName::Settings,
                    title: "Not available",
                    message: "Developer tools are only in development builds.",
                    action_label: "Back to More",
                    on_action: move |()| { navigator().replace(Route::More {}); },
                }
            }
        }
        ConfirmHost { state }
    }
}
