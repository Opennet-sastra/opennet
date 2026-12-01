//! In-app PDF viewer: bundled pdf.js rendering the stored file, served to
//! the WebView by a local asset handler (no network, works offline).

use dioxus::prelude::*;

/// Pushed screen. Resolves `SyllabusState::open(file_key)`, registers the
/// handler serving `syllabus-pdf/<file_key>` from the stored blob, and mounts
/// the pdf.js page. TopBar actions: "Keep offline" toggle and "Open with…"
/// (system viewer via the platform service). Shows an "Older copy" Banner
/// when `OpenTarget.outdated`.
#[component]
pub fn SyllabusViewerScreen(file_key: String) -> Element {
    todo!()
}
