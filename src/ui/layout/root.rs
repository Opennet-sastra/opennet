//! Top-level component launched from `main`: provider stack + router.

use dioxus::prelude::*;

use super::crash_screen::CrashScreen;
use super::offline_banner::Connectivity;
use super::route::Route;
use super::toast_host::ToastHandle;
use crate::ui::stylesheet::GlobalStyles;
use crate::ui::theme::ThemeProvider;

/// Phone viewport: no pinch zoom, draw under the notch/gesture bar.
const VIEWPORT: &str =
    "width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover";

/// Root of the app. Provider order (outer → inner), each provided once:
/// 1. `GlobalStyles` (single stylesheet) and `ThemeProvider` (data-theme root).
/// 2. `ErrorBoundary` rendering `CrashScreen` on a render error.
/// 3. Shell contexts: toast queue, connectivity signal. (Session and
///    `RefreshRegistry` join when login and the first feature are wired.)
/// 4. `Router::<Route>`.
///
/// Feature state is NOT provided here; features create their own contexts
/// lazily inside their screens.
#[component]
pub fn AppRoot() -> Element {
    use_context_provider(ToastHandle::new);
    use_context_provider(|| Connectivity {
        online: Signal::new(true),
    });
    rsx! {
        document::Meta { name: "viewport", content: VIEWPORT }
        GlobalStyles {}
        ThemeProvider {
            ErrorBoundary {
                handle_error: |errors: ErrorContext| {
                    let error = errors.error().map(|e| e.to_string()).unwrap_or_default();
                    rsx! {
                        CrashScreen { error, on_retry: move |()| errors.clear_errors() }
                    }
                },
                Router::<Route> {}
            }
        }
    }
}
