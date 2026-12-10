//! App shell: root provider stack, routing, bottom tab bar, top bar, screen
//! scaffold, and shell-wide services (refresh registry, toasts, connectivity,
//! Android back handling).
//!
//! Tree:
//! AppRoot → GlobalStyles + ThemeProvider + ErrorBoundary(CrashScreen)
//!         → context providers → Router<Route>
//!           → AppShell (layout) → OfflineBanner, Outlet<Route>, TabBar, ToastHost
//!             → <Feature>Screen → Screen { TopBar, sections… }

pub mod app_tab;
pub mod back_nav;
pub mod crash_screen;
pub mod offline_banner;
pub mod pull_refresh;
pub mod refresh;
pub mod refresh_feedback;
pub mod root;
pub mod route;
pub mod screen;
pub mod shell;
pub mod tab_bar;
pub mod toast_host;
pub mod top_bar;

pub use app_tab::{AppTab, TabVisibility};
pub use pull_refresh::PullRefresh;
pub use refresh::{use_refresh, RefreshRegistry};
pub use root::AppRoot;
pub use route::Route;
pub use screen::Screen;
pub use shell::AppShell;
pub use tab_bar::TabBar;
pub use toast_host::{use_toast, ToastHandle};
pub use top_bar::TopBar;
