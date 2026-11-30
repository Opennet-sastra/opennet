//! Calendar tracks: one published calendar shared by a group of programmes
//! on one campus (e.g. "B.Tech / M.Tech / MBA / MCA", "B.Tech I Year").

/// Campus a calendar belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Campus {
    Thanjavur,
    Kumbakonam,
}

/// Stable Supabase key of a calendar track (`calendars.id`), e.g. "tnj-ug".
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TrackId(pub String);

/// One selectable calendar ("Programme" in the UI).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarTrack {
    pub id: TrackId,
    pub campus: Campus,
    /// Programmes covered, shown in the picker ("B.Tech / M.Tech / MBA / MCA").
    pub label: String,
    /// Picker group heading ("Engineering & Technology").
    pub audience: String,
    /// True for first-year-only tracks (freshers start later).
    pub first_year: bool,
    pub sort_order: i16,
}
