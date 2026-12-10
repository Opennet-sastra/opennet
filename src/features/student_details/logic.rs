//! Pure rules for the details form: no I/O, no signals.

use sastrakit::{NaiveDate, Residence};

use super::model::{DetailsInput, Gender, StudentDetails};

/// Youngest and oldest plausible student ages, in years.
const MIN_AGE: i32 = 14;
const MAX_AGE: i32 = 80;

/// Parses the `<input type="date">` value (`YYYY-MM-DD`) and checks it is a
/// plausible birthday relative to `today`.
pub fn parse_dob(text: &str, today: NaiveDate) -> Result<NaiveDate, &'static str> {
    let date = NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d")
        .map_err(|_| "Enter your date of birth.")?;
    let age = years_between(date, today);
    if date > today || age < MIN_AGE {
        return Err("That date of birth looks too recent.");
    }
    if age > MAX_AGE {
        return Err("That date of birth looks too old.");
    }
    Ok(date)
}

/// Whole years from `from` to `to`; -1 when `from` is in the future.
fn years_between(from: NaiveDate, to: NaiveDate) -> i32 {
    to.years_since(from)
        .map_or(-1, |y| i32::try_from(y).unwrap_or(i32::MAX))
}

/// Validates the form. The DOB is required unless one is already saved, in
/// which case an empty field means "keep it".
pub fn validate(
    residence: Option<Residence>,
    gender: Option<Gender>,
    dob_text: &str,
    dob_saved: bool,
    today: NaiveDate,
) -> Result<DetailsInput, FormErrors> {
    let mut errors = FormErrors::default();
    if residence.is_none() {
        errors.residence = Some("Choose one.");
    }
    if gender.is_none() {
        errors.gender = Some("Choose one.");
    }
    let dob = if dob_text.trim().is_empty() && dob_saved {
        None
    } else {
        match parse_dob(dob_text, today) {
            Ok(d) => Some(d),
            Err(e) => {
                errors.dob = Some(e);
                None
            }
        }
    };
    match (residence, gender) {
        (Some(residence), Some(gender)) if errors.dob.is_none() => Ok(DetailsInput {
            residence,
            gender,
            dob,
        }),
        _ => Err(errors),
    }
}

/// Per-field messages shown under each input.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormErrors {
    pub residence: Option<&'static str>,
    pub gender: Option<&'static str>,
    pub dob: Option<&'static str>,
}

/// The prompt opens after sign-in and stays until the details are complete:
/// roll-call reminders, the mess and the parent-portal backup depend on
/// them. `None` = details not loaded yet.
pub fn should_prompt(logged_in: bool, details: Option<&StudentDetails>) -> bool {
    logged_in && details.is_some_and(|d| !d.is_complete())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    const TODAY: (i32, u32, u32) = (2026, 12, 3);

    fn today() -> NaiveDate {
        day(TODAY.0, TODAY.1, TODAY.2)
    }

    #[test]
    fn dob_parsing() {
        assert_eq!(parse_dob("2005-08-15", today()), Ok(day(2005, 8, 15)));
        assert_eq!(parse_dob(" 2005-08-15 ", today()), Ok(day(2005, 8, 15)));
        assert!(parse_dob("", today()).is_err());
        assert!(parse_dob("15-08-2005", today()).is_err());
        assert!(parse_dob("2027-01-01", today()).is_err());
        assert!(parse_dob("2020-01-01", today()).is_err());
        assert!(parse_dob("1900-01-01", today()).is_err());
        // Exactly 14 today is accepted; one day short is not.
        assert!(parse_dob("2012-12-03", today()).is_ok());
        assert!(parse_dob("2012-12-04", today()).is_err());
    }

    #[test]
    fn validate_requires_everything_on_first_save() {
        let err = validate(None, None, "", false, today()).unwrap_err();
        assert!(err.residence.is_some() && err.gender.is_some() && err.dob.is_some());

        let ok = validate(
            Some(Residence::Hosteler),
            Some(Gender::Female),
            "2005-08-15",
            false,
            today(),
        )
        .unwrap();
        assert_eq!(ok.dob, Some(day(2005, 8, 15)));
    }

    #[test]
    fn empty_dob_keeps_saved_one() {
        let ok = validate(
            Some(Residence::DayScholar),
            Some(Gender::Male),
            "",
            true,
            today(),
        )
        .unwrap();
        assert_eq!(ok.dob, None);
        // A bad new value is still rejected.
        let err = validate(
            Some(Residence::DayScholar),
            Some(Gender::Male),
            "2030-01-01",
            true,
            today(),
        )
        .unwrap_err();
        assert!(err.dob.is_some());
    }

    #[test]
    fn prompt_rules() {
        let fresh = StudentDetails::default();
        assert!(should_prompt(true, Some(&fresh)));
        assert!(!should_prompt(false, Some(&fresh)));
        assert!(!should_prompt(true, None));
        let skipped = StudentDetails {
            prompted: true,
            ..fresh.clone()
        };
        // Skipping (older versions) no longer silences it.
        assert!(should_prompt(true, Some(&skipped)));
        let done = StudentDetails {
            residence: Some(Residence::Hosteler),
            gender: Some(Gender::Male),
            dob_saved: true,
            prompted: false,
        };
        assert!(!should_prompt(true, Some(&done)));
    }

    #[test]
    fn keys_round_trip_and_summary() {
        for g in Gender::ALL {
            assert_eq!(Gender::from_key(g.key()), Some(g));
        }
        assert_eq!(StudentDetails::default().summary(), "Not set");
        let d = StudentDetails {
            residence: Some(Residence::Hosteler),
            gender: Some(Gender::Female),
            dob_saved: true,
            prompted: true,
        };
        assert_eq!(d.summary(), "Hosteller · Female · DOB saved");
    }
}
