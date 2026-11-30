//! Top-level component launched from `main`: provider stack + router.

use dioxus::prelude::*;

/// Root of the app. Provider order (outer → inner), each provided once:
/// 1. `GlobalStyles` (single stylesheet) and `ThemeProvider` (data-theme root).
/// 2. `ErrorBoundary` rendering `CrashScreen` on a render error.
/// 3. Shell contexts: session/sastrakit client, `RefreshRegistry`,
///    toast queue, connectivity signal.
/// 4. `Router::<Route>`.
/// Feature state is NOT provided here; features create their own contexts
/// lazily inside their screens.
#[component]
pub fn AppRoot() -> Element {
    todo!()
}
