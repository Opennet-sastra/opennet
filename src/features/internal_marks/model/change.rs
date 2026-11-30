//! A change in marks reported by sastrakit after a background sync.

/// What happened to a component.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarksChangeKind {
    Added,   // a component got a mark for the first time
    Updated, // an existing mark changed (re-evaluation)
}

/// One changed component (already mapped from sastrakit's change report).
#[derive(Clone, Debug, PartialEq)]
pub struct MarksChange {
    pub component_id: String, // `Component::id`
    pub course_code: String,
    pub course_name: String,
    pub label: String,        // normalised component label
    pub kind: MarksChangeKind,
}
