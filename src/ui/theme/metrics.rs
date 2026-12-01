//! Fixed layout dimensions (px). The numbers behind the "Layout spec" in
//! docs/features/app-shell.md; CSS gets them as `--m-*` variables.

/// Top bar content height (excl. top safe-area inset).
pub const TOP_BAR_H: u16 = 56;
/// Tab bar content height (excl. bottom safe-area inset).
pub const TAB_BAR_H: u16 = 60;
/// Max readable content width; wider screens centre the column.
pub const CONTENT_MAX_W: u16 = 640;
/// Minimum touch target edge (also min Button `Md` height).
pub const TOUCH_MIN: u16 = 44;
/// ListRow height: comfortable (with subtitle) / compact (single line).
pub const ROW_H: u16 = 56;
pub const ROW_H_COMPACT: u16 = 44;
/// DataTable row height: default / compact.
pub const TABLE_ROW_H: u16 = 44;
pub const TABLE_ROW_H_COMPACT: u16 = 36;
/// Bottom sheet: max height as % of viewport; grab handle size.
pub const SHEET_MAX_VH: u16 = 90;
pub const SHEET_HANDLE_W: u16 = 36;
/// Centre dialog width cap.
pub const DIALOG_MAX_W: u16 = 360;
/// Toast offset above the tab bar (or bottom inset on detail screens).
pub const TOAST_OFFSET: u16 = 12;
/// Floating action button diameter.
pub const FAB_SIZE: u16 = 56;

/// Emits `--m-top-bar-h`, `--m-tab-bar-h`, ... declarations.
pub fn metric_vars() -> String {
    [
        ("top-bar-h", TOP_BAR_H),
        ("tab-bar-h", TAB_BAR_H),
        ("content-max-w", CONTENT_MAX_W),
        ("touch-min", TOUCH_MIN),
        ("row-h", ROW_H),
        ("row-h-compact", ROW_H_COMPACT),
        ("table-row-h", TABLE_ROW_H),
        ("table-row-h-compact", TABLE_ROW_H_COMPACT),
        ("sheet-handle-w", SHEET_HANDLE_W),
        ("dialog-max-w", DIALOG_MAX_W),
        ("toast-offset", TOAST_OFFSET),
        ("fab-size", FAB_SIZE),
    ]
    .iter()
    .map(|(name, px)| format!("--m-{name}:{px}px;"))
    .chain(std::iter::once(format!(
        "--m-sheet-max-h:{SHEET_MAX_VH}vh;"
    )))
    .collect()
}
