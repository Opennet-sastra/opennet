//! What the student tells us about themselves after signing in. The portal
//! deliberately does not parse DOB or gender (see sastrakit's profile module),
//! so these come from the student and can be changed in Settings.

use sastrakit::{NaiveDate, Residence};

/// Gender, used to pick the right mess and similar defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gender {
    Male,
    Female,
    PreferNotToSay,
}

impl Gender {
    pub const ALL: [Self; 3] = [Self::Male, Self::Female, Self::PreferNotToSay];

    /// Stable storage value; never rename once shipped.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Male => "male",
            Self::Female => "female",
            Self::PreferNotToSay => "unspecified",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|g| g.key() == key)
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Male => "Male",
            Self::Female => "Female",
            Self::PreferNotToSay => "Prefer not to say",
        }
    }
}

/// Residence choices, in display order (sastrakit's own type).
pub const RESIDENCES: [Residence; 2] = [Residence::Hosteler, Residence::DayScholar];

pub fn residence_from_key(key: &str) -> Option<Residence> {
    RESIDENCES.into_iter().find(|r| r.as_str() == key)
}

pub const fn residence_label(residence: Residence) -> &'static str {
    match residence {
        Residence::Hosteler => "Hosteller",
        Residence::DayScholar => "Day scholar",
    }
}

/// The stored answers. The DOB itself is never read back: it is the parent
/// portal's password, so sastrakit keeps it encrypted in the vault and we
/// only remember *that* it was saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StudentDetails {
    pub residence: Option<Residence>,
    pub gender: Option<Gender>,
    pub dob_saved: bool,
    /// The post-sign-in prompt was answered or skipped; don't show it again.
    pub prompted: bool,
}

impl StudentDetails {
    pub fn is_complete(&self) -> bool {
        self.residence.is_some() && self.gender.is_some() && self.dob_saved
    }

    /// One-line summary for the Settings row.
    pub fn summary(&self) -> String {
        if self.residence.is_none() && self.gender.is_none() && !self.dob_saved {
            return "Not set".into();
        }
        let mut parts = Vec::new();
        if let Some(r) = self.residence {
            parts.push(residence_label(r));
        }
        if let Some(g) = self.gender {
            parts.push(g.label());
        }
        parts.push(if self.dob_saved {
            "DOB saved"
        } else {
            "DOB not set"
        });
        parts.join(" · ")
    }
}

/// What the form submits. `dob: None` keeps the stored DOB unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetailsInput {
    pub residence: Residence,
    pub gender: Gender,
    pub dob: Option<NaiveDate>,
}
