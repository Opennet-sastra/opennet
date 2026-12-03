//! Quick-place chips above the map and the "where am I" wording (pure).

/// Chip label → words that pick the zone for it (first zone whose name has
/// any of them as a whole word, case-insensitive, wins). Order = chip order.
const QUICK_PLACES: &[(&str, &[&str])] = &[
    ("Library", &["library"]),
    ("Canteen", &["canteen"]),
    ("Mess", &["mess", "canopy"]),
    ("Hostel", &["hostel"]),
    ("Ground", &["ground", "stadium"]),
    ("Health", &["hospital", "health", "clinic"]),
    ("Bank", &["bank"]),
    ("Auditorium", &["auditorium", "hall"]),
];

/// `(zone id, chip label)` for each quick place that exists on this map.
/// `zones` are `(id, name)` pairs in map order.
pub fn quick_places(zones: &[(&str, &str)]) -> Vec<(String, &'static str)> {
    let mut picked: Vec<(String, &'static str)> = Vec::new();
    for (label, words) in QUICK_PLACES {
        let hit = zones.iter().find(|(id, name)| {
            let name = name.to_lowercase();
            let mut tokens = name.split(|c: char| !c.is_alphanumeric());
            tokens.any(|t| words.contains(&t)) && !picked.iter().any(|(p, _)| p == id)
        });
        if let Some((id, _)) = hit {
            picked.push(((*id).to_owned(), *label));
        }
    }
    picked
}

/// Where the user is, for the "You" row and the top-bar subtitle.
#[derive(Clone, Debug, PartialEq)]
pub enum Whereabouts {
    /// No fix yet.
    Locating,
    /// Inside a named zone.
    In(String),
    /// On campus grounds but not inside a zone.
    OnCampus,
    /// Off campus, with the distance when known (km).
    Away(Option<f64>),
}

impl Whereabouts {
    /// "You are in Library", "You're off campus · ~3.2 km away", …
    pub fn headline(&self) -> String {
        match self {
            Self::Locating => "Finding your location…".into(),
            Self::In(name) => format!("You are in {name}"),
            Self::OnCampus => "You're on campus".into(),
            Self::Away(Some(km)) => format!("You're off campus · {} away", fmt_km(*km)),
            Self::Away(None) => "You're off campus".into(),
        }
    }

    /// Short form for the top-bar subtitle.
    pub fn short(&self) -> String {
        match self {
            Self::Locating => "Locating…".into(),
            Self::In(name) => name.clone(),
            Self::OnCampus => "On campus".into(),
            Self::Away(_) => "Off campus".into(),
        }
    }
}

/// `~312 km` / `~1.4 km`.
pub fn fmt_km(km: f64) -> String {
    if km >= 10.0 {
        format!("~{km:.0} km")
    } else {
        format!("~{km:.1} km")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_first_matching_zone_per_chip_in_order() {
        let zones = [
            ("c", "New Krishna Canteen (KC)"),
            ("l", "Central Library"),
            ("c2", "Old Canteen"),
            ("m", "Old Canopy"),
            ("w", "Waste Water Treatment Plant"),
            ("u", "Underground Sump"),
            ("h", "Visweshwarya Hall"),
        ];
        let got = quick_places(&zones);
        assert_eq!(
            got,
            vec![
                ("l".to_string(), "Library"),
                ("c".to_string(), "Canteen"),
                ("m".to_string(), "Mess"),
                ("h".to_string(), "Auditorium"),
            ]
        );
    }

    #[test]
    fn wording() {
        assert_eq!(Whereabouts::In("SOC".into()).headline(), "You are in SOC");
        assert_eq!(
            Whereabouts::Away(Some(3.21)).headline(),
            "You're off campus · ~3.2 km away"
        );
        assert_eq!(Whereabouts::Away(Some(312.4)).short(), "Off campus");
        assert_eq!(fmt_km(312.4), "~312 km");
    }
}
