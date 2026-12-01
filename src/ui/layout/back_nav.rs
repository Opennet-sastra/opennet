//! Android hardware-back policy (pure decision function; the shell applies it).

use super::route::Route;

/// What the shell should do on a back press.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackAction {
    /// Close the topmost open Sheet.
    CloseOverlay,
    /// Pop the router history.
    Pop,
    /// Switch to the Home tab (from another tab root).
    GoHome,
    /// Show "Press back again to exit" toast and remember the press time.
    ArmExit,
    /// Second press within the window: let the OS close the app.
    Exit,
}

/// Window for the double-press-to-exit gesture.
pub const EXIT_WINDOW_MS: u64 = 2_000;

/// Decides the back action.
/// - `overlay_open`: any Sheet currently open.
/// - `route`: current route; `can_pop`: router history has an entry.
/// - `last_press_ms` / `now_ms`: for the exit window on the Home root.
pub fn resolve_back(
    overlay_open: bool,
    route: &Route,
    can_pop: bool,
    last_press_ms: Option<u64>,
    now_ms: u64,
) -> BackAction {
    if overlay_open {
        return BackAction::CloseOverlay;
    }
    if can_pop {
        return BackAction::Pop;
    }
    if !matches!(route, Route::Home {}) {
        return BackAction::GoHome;
    }
    match last_press_ms {
        Some(last) if now_ms.saturating_sub(last) <= EXIT_WINDOW_MS => BackAction::Exit,
        _ => BackAction::ArmExit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_policy_order() {
        let home = Route::Home {};
        let map = Route::CampusMap {};
        assert_eq!(
            resolve_back(true, &home, true, None, 0),
            BackAction::CloseOverlay
        );
        assert_eq!(
            resolve_back(false, &Route::Marks {}, true, None, 0),
            BackAction::Pop
        );
        assert_eq!(
            resolve_back(false, &map, false, None, 0),
            BackAction::GoHome
        );
        assert_eq!(
            resolve_back(false, &home, false, None, 5_000),
            BackAction::ArmExit
        );
        assert_eq!(
            resolve_back(false, &home, false, Some(4_000), 5_000),
            BackAction::Exit
        );
        assert_eq!(
            resolve_back(false, &home, false, Some(1_000), 5_000),
            BackAction::ArmExit
        );
    }
}
