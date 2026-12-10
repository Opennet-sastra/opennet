//! The campus geofence and background zone lookup.
//!
//! One circle around every mapped place (college, hostels, grounds), computed
//! from the bundled zone data, so it follows the map without hard-coded
//! coordinates. Android watches it; inside it, location updates are turned
//! into a zone id the same way the map screen does.

use serde::Serialize;

use crate::features::campus_map::zones::{Match, ZoneIndex};

const CAMPUS_GEOJSON: &str = include_str!(concat!(env!("OUT_DIR"), "/campus.geojson"));
/// Metres per degree of latitude (close enough at campus scale).
const M_PER_DEG_LAT: f64 = 111_320.0;
/// Slack around the outermost mapped point, for GPS error at the edge.
const MARGIN_M: f64 = 150.0;
/// Fixes less accurate than this are ignored (same as the map's tracker).
pub const MAX_ACCURACY_M: f64 = 50.0;
/// How far outside an outline a fix still snaps to it.
const SNAP_M: f64 = 15.0;

/// A circle on the ground.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Circle {
    pub lat: f64,
    pub lon: f64,
    pub radius_m: f64,
}

fn index() -> ZoneIndex {
    ZoneIndex::from_geojson(CAMPUS_GEOJSON).unwrap_or_default()
}

/// The smallest-ish circle (bounding-box centre) holding every mapped point,
/// plus [`MARGIN_M`].
pub fn geofence() -> Circle {
    bounding_circle(
        index()
            .zones()
            .iter()
            .flat_map(|z| z.rings().iter().flatten().copied()),
    )
}

/// Circle around `(lon, lat)` points; a 1 km circle at (0, 0) for none.
pub fn bounding_circle(points: impl Iterator<Item = (f64, f64)> + Clone) -> Circle {
    let (mut min_lat, mut max_lat, mut min_lon, mut max_lon) =
        (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for (lon, lat) in points.clone() {
        min_lat = min_lat.min(lat);
        max_lat = max_lat.max(lat);
        min_lon = min_lon.min(lon);
        max_lon = max_lon.max(lon);
    }
    if min_lat > max_lat {
        return Circle {
            lat: 0.0,
            lon: 0.0,
            radius_m: 1000.0,
        };
    }
    let (lat, lon) = (
        f64::midpoint(min_lat, max_lat),
        f64::midpoint(min_lon, max_lon),
    );
    let m_per_deg_lon = M_PER_DEG_LAT * lat.to_radians().cos();
    let radius = points
        .map(|(plon, plat)| ((plat - lat) * M_PER_DEG_LAT).hypot((plon - lon) * m_per_deg_lon))
        .fold(0.0, f64::max);
    Circle {
        lat,
        lon,
        radius_m: (radius + MARGIN_M).ceil(),
    }
}

/// What one background fix says about where the student is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Whereabouts {
    /// Too inaccurate to say anything; keep the last zone.
    Unknown,
    /// Outside the campus circle (a late update after leaving): clear the zone.
    OffCampus,
    /// On campus, in this zone (`None`: on campus but in no named place).
    Zone(Option<String>),
}

impl Whereabouts {
    /// What to share: `None` = leave the shared zone as it is,
    /// `Some(None)` = clear it, `Some(Some(id))` = this zone.
    #[allow(clippy::option_option)] // exactly those three cases
    pub fn to_share(&self) -> Option<Option<&str>> {
        match self {
            Self::Unknown => None,
            Self::OffCampus => Some(None),
            Self::Zone(zone) => Some(zone.as_deref()),
        }
    }
}

fn distance_m(a: &Circle, lat: f64, lon: f64) -> f64 {
    let m_per_deg_lon = M_PER_DEG_LAT * a.lat.to_radians().cos();
    ((lat - a.lat) * M_PER_DEG_LAT).hypot((lon - a.lon) * m_per_deg_lon)
}

/// Zone for one fix: smallest outline containing it, else the nearest within
/// [`SNAP_M`]; the campus outline itself counts as "no named place".
pub fn whereabouts(lat: f64, lon: f64, accuracy_m: f64) -> Whereabouts {
    if !(accuracy_m.is_finite() && accuracy_m <= MAX_ACCURACY_M) {
        return Whereabouts::Unknown;
    }
    if distance_m(&geofence(), lat, lon) > geofence().radius_m {
        return Whereabouts::OffCampus;
    }
    let index = index();
    let zone = index.locate(lat, lon, SNAP_M).and_then(|m| {
        let z = match m {
            Match::Inside(z) | Match::Near(z, _) => z,
        };
        (z.kind != "campus").then(|| z.id.clone())
    });
    Whereabouts::Zone(zone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circle_covers_every_point_with_margin() {
        let pts = [(79.0, 10.0), (79.01, 10.0), (79.0, 10.01)];
        let c = bounding_circle(pts.iter().copied());
        assert!((c.lat - 10.005).abs() < 1e-9 && (c.lon - 79.005).abs() < 1e-9);
        // Half-diagonal of a ~1.1 km square is ~780 m, plus the margin.
        assert!(c.radius_m > 900.0 && c.radius_m < 960.0, "{}", c.radius_m);
    }

    #[test]
    fn bundled_map_gives_a_real_circle() {
        let c = geofence();
        assert!(c.radius_m > MARGIN_M && c.radius_m < 5_000.0, "{c:?}");
    }

    #[test]
    fn inaccurate_fix_is_unknown() {
        assert_eq!(whereabouts(10.0, 79.0, 200.0), Whereabouts::Unknown);
        assert_eq!(whereabouts(10.0, 79.0, f64::NAN), Whereabouts::Unknown);
    }

    #[test]
    fn far_away_is_off_campus_and_centre_is_on() {
        assert_eq!(whereabouts(0.0, 0.0, 10.0), Whereabouts::OffCampus);
        assert_eq!(Whereabouts::OffCampus.to_share(), Some(None));
        let c = geofence();
        assert!(matches!(
            whereabouts(c.lat, c.lon, 10.0),
            Whereabouts::Zone(_)
        ));
        assert_eq!(Whereabouts::Unknown.to_share(), None);
    }
}
