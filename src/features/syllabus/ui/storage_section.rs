//! Settings → Data & storage → Syllabus section.

use dioxus::prelude::*;

/// `Section` of `ListRow`s: "Kept offline" (kept bytes), "Cache" (cached
/// bytes, chevron → `ConfirmDialog` "Clear cached syllabi"),
/// "Auto-download" (Off / Wi-Fi only / Any network picker in a `Sheet`),
/// "Cache limit" picker, and destructive "Remove all downloaded syllabi".
#[component]
pub fn SyllabusStorageSection() -> Element {
    todo!()
}
