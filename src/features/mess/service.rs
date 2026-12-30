//! IO for the mess menu: Supabase reads, the on-disk cache and prefs.
//! No date or meal logic here. Reuses the academic calendar's compiled-in
//! Supabase config (same project, anon key, RLS select-only).
//!
//! Cache: `mess/directory.json`, `mess/<mess_id>.json`
//! (`{ fetched_at, revision, bundle }`), `mess/prefs.json`. Atomic writes.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::{Datelike, Timelike};
use serde::{Deserialize, Serialize};

use crate::core::reach::Reach;
use crate::core::supabase::http;
use crate::features::academic_calendar::service::supabase::SupabaseConfig;
use crate::features::mess::logic::default_directory;
use crate::features::mess::model::{
    ClockTime, DayMenu, Diet, Gender, LocalDate, Meal, MealKind, MealTimings, MealWindow, MenuItem,
    MessId, MessInfo, MessMenu, MessPrefs, RemoteAnchors, UserPin, WeekAnchor, WeekParity, Weekday,
};
use crate::features::timetable::logic::weekday_of;

/// Errors surfaced to the mess state. Cached data always stays visible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MessError {
    Offline,
    /// Non-2xx from PostgREST (status, short body).
    Http(u16, String),
    /// Payload failed validation; the cache is left untouched.
    Parse(String),
    NotConfigured,
    Storage(String),
}

/// Facade the state layer talks to. Cheap to clone.
#[derive(Clone)]
pub struct MessService {
    config: SupabaseConfig,
}

impl MessService {
    /// Builds the service from the compiled-in Supabase config.
    pub fn new() -> Result<Self, MessError> {
        SupabaseConfig::from_build_env()
            .map(|config| Self { config })
            .ok_or(MessError::NotConfigured)
    }

    /// Cached snapshot for `mess` (sync; first paint, works offline).
    pub fn cached(&self, mess: &MessId) -> Option<MessMenu> {
        let text = std::fs::read_to_string(cache_dir()?.join(file_for(mess))).ok()?;
        parse_bundle(&text).ok().filter(|m| m.mess == *mess)
    }

    /// Cached mess list, else `logic::default_directory()`.
    pub fn cached_directory(&self) -> Vec<MessInfo> {
        cache_dir()
            .and_then(|d| std::fs::read_to_string(d.join("directory.json")).ok())
            .and_then(|t| serde_json::from_str::<Vec<DirectoryDto>>(&t).ok())
            .map(|rows| {
                rows.into_iter()
                    .map(DirectoryDto::into_info)
                    .collect::<Vec<_>>()
            })
            .filter(|list| !list.is_empty())
            .unwrap_or_else(default_directory)
    }

    /// `GET /rest/v1/messes?select=id,name,mess_keywords,hostel_keywords&active=is.true`.
    pub async fn fetch_directory(&self) -> Result<Vec<MessInfo>, MessError> {
        if crate::core::demo::active() {
            return Ok(self.cached_directory());
        }
        let response = self
            .get("messes")
            .query(&[
                ("select", "id,name,mess_keywords,hostel_keywords"),
                ("active", "is.true"),
                ("order", "sort_order"),
            ])
            .reach()
            .await
            .map_err(|_| MessError::Offline)?;
        let text = body(response).await?;
        let rows: Vec<DirectoryDto> =
            serde_json::from_str(&text).map_err(|e| MessError::Parse(e.to_string()))?;
        if let Some(dir) = cache_dir() {
            write_atomic(&dir, &dir.join("directory.json"), text.as_bytes())?;
        }
        Ok(rows.into_iter().map(DirectoryDto::into_info).collect())
    }

    /// Re-downloads `mess` only when `GET /rest/v1/mess_revisions?mess_id=eq.<id>`
    /// differs from `known` (or `force`). Then `POST /rest/v1/rpc/mess_bundle`
    /// returns both weeks + timings + anchors in one consistent snapshot.
    /// `Ok(None)` = unchanged. Validated, then cached, then returned.
    pub async fn refresh(
        &self,
        mess: &MessId,
        known: Option<&str>,
        force: bool,
    ) -> Result<Option<MessMenu>, MessError> {
        if crate::core::demo::active() {
            return Ok(self.cached(mess));
        }
        if !force {
            if let Some(known) = known {
                let response = self
                    .get("mess_revisions")
                    .query(&[
                        ("select", "revision".to_string()),
                        ("mess_id", format!("eq.{}", mess.0)),
                    ])
                    .reach()
                    .await
                    .map_err(|_| MessError::Offline)?;
                let rows: Vec<RevisionDto> = serde_json::from_str(&body(response).await?)
                    .map_err(|e| MessError::Parse(e.to_string()))?;
                if rows.first().is_some_and(|r| r.revision == known) {
                    return Ok(None);
                }
            }
        }
        let response = http()
            .post(format!("{}/rest/v1/rpc/mess_bundle", self.config.url))
            .header("apikey", &self.config.anon_key)
            .bearer_auth(&self.config.anon_key)
            .json(&serde_json::json!({ "p_mess_id": mess.0 }))
            .reach()
            .await
            .map_err(|_| MessError::Offline)?;
        let text = body(response).await?;
        // Validate before touching the cache: a bad payload keeps the old one.
        let menu = parse_bundle(&text)?;
        let dir = cache_dir().ok_or_else(|| MessError::Storage("no app data folder".into()))?;
        write_atomic(&dir, &dir.join(file_for(mess)), text.as_bytes())?;
        Ok(Some(menu))
    }

    fn get(&self, table: &str) -> reqwest::RequestBuilder {
        http()
            .get(format!("{}/rest/v1/{table}", self.config.url))
            .header("apikey", &self.config.anon_key)
            .bearer_auth(&self.config.anon_key)
    }
}

async fn body(response: reqwest::Response) -> Result<String, MessError> {
    let status = response.status();
    let text = response.text().await.map_err(|_| MessError::Offline)?;
    if status.is_success() {
        Ok(text)
    } else {
        Err(MessError::Http(
            status.as_u16(),
            text.chars().take(200).collect(),
        ))
    }
}

fn cache_dir() -> Option<PathBuf> {
    crate::ui::theme::prefs::data_dir().map(|d| d.join("mess"))
}

/// File name for a mess id (ids are server data: keep only safe characters).
fn file_for(mess: &MessId) -> String {
    let safe: String = mess
        .0
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    format!("{safe}.json")
}

/// Temp file + rename, so a crash never leaves half a file.
fn write_atomic(dir: &Path, path: &Path, bytes: &[u8]) -> Result<(), MessError> {
    let storage = |e: std::io::Error| MessError::Storage(e.to_string());
    std::fs::create_dir_all(dir).map_err(storage)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, bytes).map_err(storage)?;
    std::fs::rename(&tmp, path).map_err(storage)
}

#[derive(Deserialize)]
struct RevisionDto {
    revision: String,
}

#[derive(Deserialize)]
struct DirectoryDto {
    id: String,
    name: String,
    #[serde(default)]
    mess_keywords: Vec<String>,
    #[serde(default)]
    hostel_keywords: Vec<String>,
}

impl DirectoryDto {
    fn into_info(self) -> MessInfo {
        let mut match_keywords: Vec<String> = self
            .mess_keywords
            .into_iter()
            .chain(self.hostel_keywords)
            .collect();
        for k in &mut match_keywords {
            *k = k.to_lowercase();
        }
        MessInfo {
            id: MessId(self.id),
            name: self.name,
            match_keywords,
        }
    }
}

#[derive(Deserialize)]
struct BundleDto {
    revision: String,
    mess: BundleMessDto,
    timings: TimingsDto,
    #[serde(default)]
    anchors: Vec<AnchorDto>,
    #[serde(default)]
    menu: Vec<MenuRowDto>,
}

#[derive(Deserialize)]
struct BundleMessDto {
    id: String,
}

#[derive(Deserialize)]
struct TimingsDto {
    regular: HashMap<String, [String; 2]>,
    holiday: HashMap<String, [String; 2]>,
}

#[derive(Deserialize)]
struct AnchorDto {
    monday: String,
    parity: String,
}

#[derive(Deserialize)]
struct MenuRowDto {
    parity: String,
    weekday: u8,
    meal: String,
    #[serde(default)]
    items: Vec<ItemDto>,
}

#[derive(Deserialize)]
struct ItemDto {
    name: String,
    #[serde(default)]
    diet: Option<String>,
}

fn bad(msg: impl Into<String>) -> MessError {
    MessError::Parse(msg.into())
}

fn parse_date(text: &str) -> Option<LocalDate> {
    let d = chrono::NaiveDate::parse_from_str(text.get(..10)?, "%Y-%m-%d").ok()?;
    Some(LocalDate {
        year: d.year(),
        month: u8::try_from(d.month()).ok()?,
        day: u8::try_from(d.day()).ok()?,
    })
}

fn parse_parity(text: &str) -> Result<WeekParity, MessError> {
    match text {
        "odd" => Ok(WeekParity::Odd),
        "even" => Ok(WeekParity::Even),
        other => Err(bad(format!("unknown parity {other:?}"))),
    }
}

const MEAL_KINDS: [(MealKind, &str); 4] = [
    (MealKind::Breakfast, "breakfast"),
    (MealKind::Lunch, "lunch"),
    (MealKind::Snacks, "snacks"),
    (MealKind::Dinner, "dinner"),
];

fn parse_clock(text: &str) -> Option<ClockTime> {
    let (h, m) = text.split_once(':')?;
    let (h, m): (u16, u16) = (h.trim().parse().ok()?, m.trim().parse().ok()?);
    (h < 24 && m < 60).then_some(ClockTime(h * 60 + m))
}

fn parse_windows(map: &HashMap<String, [String; 2]>) -> Result<Vec<MealWindow>, MessError> {
    let mut out = Vec::new();
    for (kind, key) in MEAL_KINDS {
        let [s, e] = map
            .get(key)
            .ok_or_else(|| bad(format!("no {key} timing")))?;
        let (start, end) = parse_clock(s)
            .zip(parse_clock(e))
            .ok_or_else(|| bad(format!("bad {key} timing")))?;
        if start >= end {
            return Err(bad(format!("{key} ends before it starts")));
        }
        out.push(MealWindow { kind, start, end });
    }
    if out.windows(2).any(|w| w[0].end > w[1].start) {
        return Err(bad("meal windows overlap"));
    }
    Ok(out)
}

const WEEKDAYS: [Weekday; 7] = [
    Weekday::Mon,
    Weekday::Tue,
    Weekday::Wed,
    Weekday::Thu,
    Weekday::Fri,
    Weekday::Sat,
    Weekday::Sun,
];

/// Parse + validate a bundle: 7 days per week, every meal kind present
/// (empty items allowed), windows ordered and non-overlapping, anchors on
/// Mondays. Unknown diet strings -> `Diet::Unknown`, never an error.
pub fn parse_bundle(json: &str) -> Result<MessMenu, MessError> {
    let dto: BundleDto = serde_json::from_str(json).map_err(|e| bad(e.to_string()))?;
    let timings = MealTimings {
        regular: parse_windows(&dto.timings.regular)?,
        holiday: parse_windows(&dto.timings.holiday)?,
    };
    let mut anchors = Vec::new();
    for a in &dto.anchors {
        let monday = parse_date(&a.monday).ok_or_else(|| bad("bad anchor date"))?;
        if weekday_of(monday) != Weekday::Mon {
            return Err(bad(format!("anchor {} is not a Monday", a.monday)));
        }
        anchors.push(WeekAnchor {
            monday,
            parity: parse_parity(&a.parity)?,
        });
    }
    anchors.sort_by_key(|a| a.monday);
    let mut odd = Vec::new();
    let mut even = Vec::new();
    for parity in [WeekParity::Odd, WeekParity::Even] {
        let rows: Vec<&MenuRowDto> = dto
            .menu
            .iter()
            .filter(|r| parse_parity(&r.parity).ok() == Some(parity))
            .collect();
        for (i, weekday) in WEEKDAYS.iter().enumerate() {
            let iso = u8::try_from(i + 1).unwrap_or(0);
            let meals: Vec<Meal> = MEAL_KINDS
                .iter()
                .filter_map(|(kind, key)| {
                    let row = rows.iter().find(|r| r.weekday == iso && r.meal == *key)?;
                    Some(Meal {
                        kind: *kind,
                        items: row
                            .items
                            .iter()
                            .map(|it| MenuItem {
                                name: it.name.trim().to_string(),
                                diet: match it.diet.as_deref() {
                                    Some("veg") => Diet::Veg,
                                    Some("egg") => Diet::Egg,
                                    Some("non_veg") => Diet::NonVeg,
                                    _ => Diet::Unknown,
                                },
                            })
                            .filter(|it| !it.name.is_empty())
                            .collect(),
                    })
                })
                .collect();
            if meals.len() != MEAL_KINDS.len() {
                return Err(bad(format!(
                    "{parity:?} week is missing meals on day {iso}"
                )));
            }
            let day = DayMenu {
                weekday: *weekday,
                meals,
                special: None,
            };
            match parity {
                WeekParity::Odd => odd.push(day),
                WeekParity::Even => even.push(day),
            }
        }
    }
    let published_on = parse_date(&dto.revision);
    Ok(MessMenu {
        mess: MessId(dto.mess.id),
        odd,
        even,
        timings,
        anchors: published_on
            .filter(|_| !anchors.is_empty())
            .map(|published_on| RemoteAnchors {
                anchors,
                published_on,
            }),
        revision: dto.revision,
    })
}

#[derive(Serialize, Deserialize, Default)]
struct PrefsDto {
    mess_override: Option<String>,
    pin: Option<PinDto>,
}

#[derive(Serialize, Deserialize)]
struct PinDto {
    monday: String,
    parity: String,
    set_on: String,
}

fn date_text(d: LocalDate) -> String {
    format!("{:04}-{:02}-{:02}", d.year, d.month, d.day)
}

/// Per-account setting holding the hand-picked mess: `"<mess id>|<gender key>"`.
const KEY_OVERRIDE: &str = "mess.override";

/// `"girls_mess|female"` -> (mess, gender it was picked under). Empty = none.
fn parse_override(raw: &str) -> (Option<MessId>, Option<Gender>) {
    let (id, gender) = raw.split_once('|').unwrap_or((raw, ""));
    let id = id.trim();
    if id.is_empty() {
        return (None, None);
    }
    (
        Some(MessId(id.to_string())),
        Gender::from_key(gender.trim()),
    )
}

fn override_text(mess: Option<&MessId>, gender: Option<Gender>) -> String {
    mess.map(|m| format!("{}|{}", m.0, gender.map_or("", Gender::key)))
        .unwrap_or_default()
}

/// The signed-in student's hand-picked mess and the gender it was picked
/// under (`(None, None)` when there is none or no one is signed in).
pub fn load_override(kit: &sastrakit::Sastrakit) -> (Option<MessId>, Option<Gender>) {
    let Some(student) = kit.student_id() else {
        return (None, None);
    };
    match kit.store().setting(student, KEY_OVERRIDE) {
        Ok(Some(raw)) => parse_override(&raw),
        Ok(None) => (None, None),
        Err(e) => {
            log::warn!("mess: cannot read the chosen mess: {e}");
            (None, None)
        }
    }
}

/// Saves (or with `mess: None`, clears) the signed-in student's hand-picked mess.
pub fn save_override(
    kit: &sastrakit::Sastrakit,
    mess: Option<&MessId>,
    gender: Option<Gender>,
) -> Result<(), MessError> {
    let student = kit
        .student_id()
        .ok_or_else(|| MessError::Storage("not signed in".into()))?;
    kit.store()
        .set_setting(student, KEY_OVERRIDE, &override_text(mess, gender))
        .map_err(|e| MessError::Storage(e.to_string()))
}

/// Load persisted device prefs (the week pin; default when missing or
/// unreadable). The hand-picked mess is per account: see `load_override`.
pub fn load_prefs() -> MessPrefs {
    let Some(dto) = cache_dir()
        .and_then(|d| std::fs::read_to_string(d.join("prefs.json")).ok())
        .and_then(|t| serde_json::from_str::<PrefsDto>(&t).ok())
    else {
        return MessPrefs::default();
    };
    let pin = dto.pin.and_then(|p| {
        Some(UserPin {
            anchor: WeekAnchor {
                monday: parse_date(&p.monday)?,
                parity: parse_parity(&p.parity).ok()?,
            },
            set_on: parse_date(&p.set_on)?,
        })
    });
    // `dto.mess_override` is the old device-wide choice; it is ignored so one
    // account's pick never leaks into another (gender now picks the default).
    MessPrefs {
        mess_override: None,
        override_gender: None,
        pin,
    }
}

/// Persist prefs atomically.
pub fn save_prefs(prefs: &MessPrefs) -> Result<(), MessError> {
    let dto = PrefsDto {
        mess_override: None,
        pin: prefs.pin.map(|p| PinDto {
            monday: date_text(p.anchor.monday),
            parity: match p.anchor.parity {
                WeekParity::Odd => "odd".into(),
                WeekParity::Even => "even".into(),
            },
            set_on: date_text(p.set_on),
        }),
    };
    let dir = cache_dir().ok_or_else(|| MessError::Storage("no app data folder".into()))?;
    let bytes = serde_json::to_vec(&dto).map_err(|e| MessError::Storage(e.to_string()))?;
    write_atomic(&dir, &dir.join("prefs.json"), &bytes)
}

/// Current IST date-time (UTC + 5:30, independent of the device timezone).
/// The only clock read in the feature.
pub fn now_ist() -> crate::features::mess::model::LocalDateTime {
    let ist = chrono::Utc::now().naive_utc() + chrono::Duration::minutes(330);
    crate::features::mess::model::LocalDateTime {
        date: LocalDate {
            year: ist.year(),
            month: u8::try_from(ist.month()).unwrap_or(1),
            day: u8::try_from(ist.day()).unwrap_or(1),
        },
        time: ClockTime(u16::try_from(ist.hour() * 60 + ist.minute()).unwrap_or(0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn override_round_trips() {
        let id = MessId("girls_mess".into());
        let text = override_text(Some(&id), Some(Gender::Female));
        assert_eq!(text, "girls_mess|female");
        assert_eq!(
            parse_override(&text),
            (Some(id.clone()), Some(Gender::Female))
        );
        assert_eq!(parse_override("girls_mess|"), (Some(id), None));
        assert_eq!(parse_override(""), (None, None));
        assert_eq!(override_text(None, Some(Gender::Male)), "");
    }

    fn bundle(anchor_monday: &str, drop_day: Option<u8>) -> String {
        let timings = r#"{"regular":{"breakfast":["07:00","08:45"],"lunch":["11:45","14:00"],"snacks":["17:30","18:30"],"dinner":["19:15","20:45"]},"holiday":{"breakfast":["08:00","10:00"],"lunch":["11:45","14:00"],"snacks":["17:30","18:30"],"dinner":["19:15","20:45"]}}"#;
        let mut rows = Vec::new();
        for parity in ["odd", "even"] {
            for day in 1..=7u8 {
                if Some(day) == drop_day {
                    continue;
                }
                for meal in ["breakfast", "lunch", "snacks", "dinner"] {
                    let items = if meal == "snacks" {
                        "[]".to_string()
                    } else {
                        r#"[{"name":"Idly","diet":"veg"},{"name":"Omelette","diet":"eggy"}]"#
                            .to_string()
                    };
                    rows.push(format!(
                        r#"{{"parity":"{parity}","weekday":{day},"meal":"{meal}","items":{items}}}"#
                    ));
                }
            }
        }
        format!(
            r#"{{"revision":"2026-12-02 13:29:36+00","mess":{{"id":"boys_mess","name":"Boys Mess"}},"timings":{timings},"anchors":[{{"monday":"{anchor_monday}","parity":"even"}}],"menu":[{}]}}"#,
            rows.join(",")
        )
    }

    #[test]
    fn parses_a_full_bundle() {
        let m = parse_bundle(&bundle("2026-11-30", None)).expect("valid bundle");
        assert_eq!((m.odd.len(), m.even.len()), (7, 7));
        assert_eq!(m.timings.holiday[0].start, ClockTime(8 * 60));
        let lunch = &m.odd[0].meals[1];
        assert_eq!(lunch.items[0].diet, Diet::Veg);
        // Unknown diet strings never fail the bundle.
        assert_eq!(lunch.items[1].diet, Diet::Unknown);
        // A meal with no items is kept.
        assert!(m.odd[0].meals[2].items.is_empty());
        let anchors = m.anchors.expect("anchors");
        assert_eq!(anchors.published_on.day, 2);
    }

    #[test]
    fn rejects_bad_bundles() {
        assert!(
            parse_bundle(&bundle("2026-12-02", None)).is_err(),
            "Wednesday anchor"
        );
        assert!(
            parse_bundle(&bundle("2026-11-30", Some(3))).is_err(),
            "six days"
        );
        let overlap = bundle("2026-11-30", None).replace(
            r#""lunch":["11:45","14:00"]"#,
            r#""lunch":["08:00","14:00"]"#,
        );
        assert!(parse_bundle(&overlap).is_err(), "overlapping windows");
        assert!(parse_bundle("{}").is_err());
    }

    #[test]
    fn ist_is_derived_from_utc() {
        let now = now_ist();
        assert!(now.time.0 < 24 * 60);
    }
}
