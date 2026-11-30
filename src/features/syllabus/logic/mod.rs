//! Pure syllabus logic. Everything takes its inputs (manifest, index, now,
//! network) as arguments so it is unit-testable and can move into sastrakit
//! unchanged together with `storage`.

pub mod integrity; // PDF sniffing, hex names, orphan detection
pub mod matching;  // index rows <-> my courses
pub mod policy;    // what to auto-download, what to evict, retention changes
pub mod status;    // OfflineStatus + usage for the UI
