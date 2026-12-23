//! Finding a place on the map by name (pure: no UI).
//!
//! Every named building, area and pin in the map data is searchable, by its
//! name or by one of its `aliases` ("mess", "atm").

use serde::Deserialize;

/// How many matches the search box lists.
pub const MAX_HITS: usize = 6;

/// A place that can be searched for.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub id: String,
    pub name: String,
    /// `building`, `area` or `poi`.
    pub kind: String,
    pub class: Option<String>,
    aliases: Vec<String>,
    /// `(lat, lon)` for a pin; buildings and areas are found by their zone.
    pub at: Option<(f64, f64)>,
}

/// A search match.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub place: Place,
    /// The alias that matched, when the name alone does not explain the match.
    pub alias: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct PlaceIndex {
    places: Vec<Place>,
}

#[derive(Deserialize)]
struct Collection {
    features: Vec<Feature>,
}

#[derive(Deserialize)]
struct Feature {
    properties: Props,
    geometry: Geometry,
}

#[derive(Deserialize)]
struct Props {
    id: String,
    #[serde(default)]
    name: String,
    kind: String,
    class: Option<String>,
    #[serde(default)]
    zone: bool,
    #[serde(default)]
    aliases: Vec<String>,
}

#[derive(Deserialize)]
struct Geometry {
    #[serde(rename = "type")]
    kind: String,
    coordinates: serde_json::Value,
}

/// How well a query matches; lower is better.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    Name,
    Alias,
    NameStart,
    NameWord,
    AliasStart,
    AllWords,
    Inside,
}

/// Lower case, with everything but letters and digits as single spaces.
/// Apostrophes vanish, so "deans" finds "Dean's Office".
fn normalize(text: &str) -> String {
    let spaced: String = text
        .chars()
        .filter(|c| !matches!(c, '\'' | '’'))
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    spaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl PlaceIndex {
    /// Parse the campus `GeoJSON`: named zones (but not the campus itself) and
    /// named pins. A pin that repeats a zone's name is left out.
    pub fn from_geojson(text: &str) -> Result<Self, serde_json::Error> {
        let fc: Collection = serde_json::from_str(text)?;
        let (mut places, mut pins) = (Vec::new(), Vec::new());
        for Feature {
            properties: p,
            geometry,
        } in fc.features
        {
            let pin = p.kind == "poi" && geometry.kind == "Point";
            if p.name.trim().is_empty() || p.kind == "campus" || !(p.zone || pin) {
                continue;
            }
            let at = if pin {
                match serde_json::from_value::<[f64; 2]>(geometry.coordinates) {
                    Ok([lon, lat]) => Some((lat, lon)),
                    Err(_) => continue,
                }
            } else {
                None
            };
            let place = Place {
                id: p.id,
                name: p.name,
                kind: p.kind,
                class: p.class,
                aliases: p.aliases,
                at,
            };
            if pin {
                pins.push(place);
            } else {
                places.push(place);
            }
        }
        pins.retain(|pin| {
            let name = normalize(&pin.name);
            !places.iter().any(|z| normalize(&z.name) == name)
        });
        places.append(&mut pins);
        Ok(Self { places })
    }

    pub fn get(&self, id: &str) -> Option<&Place> {
        self.places.iter().find(|p| p.id == id)
    }

    /// True when the map data has nothing to search (the public sample map).
    pub fn is_empty(&self) -> bool {
        self.places.is_empty()
    }

    /// The best matches for `query`, best first, at most `MAX_HITS`.
    pub fn search(&self, query: &str) -> Vec<Hit> {
        let query = normalize(query);
        if query.is_empty() {
            return Vec::new();
        }
        let mut hits: Vec<(Rank, Hit)> = self
            .places
            .iter()
            .filter_map(|p| {
                let (rank, alias) = rank(p, &query)?;
                Some((
                    rank,
                    Hit {
                        place: p.clone(),
                        alias,
                    },
                ))
            })
            .collect();
        hits.sort_by(|(ra, a), (rb, b)| {
            let (a, b) = (&a.place.name, &b.place.name);
            ra.cmp(rb)
                .then(a.chars().count().cmp(&b.chars().count()))
                .then_with(|| a.cmp(b))
        });
        hits.truncate(MAX_HITS);
        hits.into_iter().map(|(_, h)| h).collect()
    }
}

/// How `query` (normalized) matches a place, with the alias that did it.
fn rank(place: &Place, query: &str) -> Option<(Rank, Option<String>)> {
    let name = normalize(&place.name);
    let starts_word = |text: &str, q: &str| {
        text.starts_with(q) || text.match_indices(q).any(|(i, _)| text[..i].ends_with(' '))
    };
    if name == query {
        return Some((Rank::Name, None));
    }
    let alias = |test: &dyn Fn(&str) -> bool| {
        place
            .aliases
            .iter()
            .find(|a| test(&normalize(a)))
            .map(|a| a.trim().to_owned())
    };
    if let Some(a) = alias(&|a| a == query) {
        return Some((Rank::Alias, Some(a)));
    }
    if name.starts_with(query) {
        return Some((Rank::NameStart, None));
    }
    if starts_word(&name, query) {
        return Some((Rank::NameWord, None));
    }
    if let Some(a) = alias(&|a| starts_word(a, query)) {
        return Some((Rank::AliasStart, Some(a)));
    }
    let all = place
        .aliases
        .iter()
        .fold(name.clone(), |text, a| text + " " + &normalize(a));
    if query.split(' ').all(|word| starts_word(&all, word)) {
        return Some((Rank::AllWords, None));
    }
    name.contains(query).then_some((Rank::Inside, None))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAP: &str = r#"{"features":[
      {"properties":{"id":"c","name":"Test University","kind":"campus","zone":true},"geometry":{"type":"Polygon","coordinates":[]}},
      {"properties":{"id":"r","name":"Main Road","kind":"road","class":"major"},"geometry":{"type":"LineString","coordinates":[]}},
      {"properties":{"id":"blank","name":"","kind":"building","zone":true},"geometry":{"type":"Polygon","coordinates":[]}},
      {"properties":{"id":"lib","name":"Central Library","kind":"building","zone":true,"class":"academic","aliases":["KRC","reading hall"]},"geometry":{"type":"Polygon","coordinates":[]}},
      {"properties":{"id":"civil","name":"North Block","kind":"building","zone":true,"aliases":["School of Civil Engineering"]},"geometry":{"type":"Polygon","coordinates":[]}},
      {"properties":{"id":"cafe","name":"Library Cafe","kind":"building","zone":true,"class":"food"},"geometry":{"type":"Polygon","coordinates":[]}},
      {"properties":{"id":"dean","name":"Dean's Office","kind":"building","zone":true},"geometry":{"type":"Polygon","coordinates":[]}},
      {"properties":{"id":"dup","name":"north block","kind":"poi","class":"stay"},"geometry":{"type":"Point","coordinates":[79.02,10.72]}},
      {"properties":{"id":"atm","name":"Bank ATM","kind":"poi","class":"money","aliases":["cash"]},"geometry":{"type":"Point","coordinates":[79.01,10.73]}}
    ]}"#;

    fn ids(query: &str) -> Vec<String> {
        let index = PlaceIndex::from_geojson(MAP).unwrap();
        index
            .search(query)
            .into_iter()
            .map(|h| h.place.id)
            .collect()
    }

    #[test]
    fn only_named_places_are_searchable_and_pins_do_not_repeat_zones() {
        let index = PlaceIndex::from_geojson(MAP).unwrap();
        assert_eq!(index.places.len(), 5);
        assert!(index.get("c").is_none() && index.get("r").is_none());
        assert!(index.get("dup").is_none());
        assert_eq!(index.get("atm").unwrap().at, Some((10.73, 79.01)));
        assert_eq!(index.get("lib").unwrap().at, None);
    }

    #[test]
    fn better_matches_come_first() {
        // Starts with the word, then has it later in the name.
        assert_eq!(ids("library"), ["cafe", "lib"]);
        assert_eq!(ids("  CENTRAL   library "), ["lib"]);
        // Words in any order.
        assert_eq!(ids("library central"), ["lib"]);
        // Part of a word still finds something.
        assert_eq!(ids("brary"), ["cafe", "lib"]);
    }

    #[test]
    fn aliases_match_and_say_so() {
        let index = PlaceIndex::from_geojson(MAP).unwrap();
        let hits = index.search("krc");
        assert_eq!(hits[0].place.id, "lib");
        assert_eq!(hits[0].alias.as_deref(), Some("KRC"));
        assert_eq!(ids("civil"), ["civil"]);
        assert_eq!(ids("cash"), ["atm"]);
        assert_eq!(index.search("central")[0].alias, None);
    }

    #[test]
    fn punctuation_and_empty_queries() {
        assert_eq!(ids("deans"), ["dean"]);
        assert_eq!(ids("dean's off"), ["dean"]);
        assert_eq!(ids(""), [""; 0]);
        assert_eq!(ids(" . "), [""; 0]);
        assert_eq!(ids("zzz"), [""; 0]);
    }

    #[test]
    fn the_list_is_short() {
        let features: Vec<_> = (0..20)
            .map(|i| {
                serde_json::json!({"properties":{"id":format!("h{i}"),"name":format!("Hostel {i}"),
                "kind":"building","zone":true},"geometry":{"type":"Polygon","coordinates":[]}})
            })
            .collect();
        let map = serde_json::json!({ "features": features }).to_string();
        let index = PlaceIndex::from_geojson(&map).unwrap();
        assert_eq!(index.search("hostel").len(), MAX_HITS);
        assert!(!index.is_empty() && PlaceIndex::default().is_empty());
    }
}
