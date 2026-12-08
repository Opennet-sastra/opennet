//! The "where am I" wording on the map screen (pure).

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
