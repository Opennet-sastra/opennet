//! Measures the table container's own width (not the window), so a table in
//! a narrow card or split view goes compact correctly.

use dioxus::prelude::*;

/// Default compact breakpoint for the table's own width.
pub const COMPACT_BELOW_PX: u16 = 480;

/// Width tracker for the table root. Returns the latest width (`None` until
/// the first measurement — the table renders non-compact meanwhile) and the
/// handler to attach as the root's `onresize`.
pub fn use_table_width() -> (ReadSignal<Option<f64>>, EventHandler<Event<ResizeData>>) {
    todo!()
}
