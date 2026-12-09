//! Location simulator, so the map can be tested away from campus.
//!
//! Pure and UI-free: teleport targets, built-in walking routes and a seeded GPS
//! noise model. The map screen only drives a timer and forwards the fixes.

use std::f64::consts::TAU;

use super::tracker::Fix;
use super::zones::{Match, Zone, ZoneIndex};

/// Typical walking speed.
pub const WALK_SPEED_MPS: f64 = 1.4;
/// One simulated fix per tick of this many (wall-clock) seconds.
pub const TICK_S: f64 = 1.0;
/// Replay speed-ups offered in the UI.
pub const SPEEDS: [u32; 3] = [1, 5, 20];
/// Accuracy reported for a teleport or a tap/long-press placement.
pub const PRECISE_ACCURACY_M: f64 = 5.0;

const EARTH_RADIUS_M: f64 = 6_371_008.8;
const M_PER_DEG_LAT: f64 = 111_320.0;

/// Noise model: per-axis jitter (std dev), accuracy range, and the occasional bad fix.
const JITTER_SIGMA_M: f64 = 2.5;
const ACCURACY_RANGE_M: (f64, f64) = (5.0, 20.0);
const BAD_FIX_CHANCE: f64 = 0.05;
const BAD_FIX_ACCURACY_M: f64 = 60.0;
const BAD_FIX_OFFSET_M: f64 = 45.0;

/// A point on a route, as `(lat, lon)` taken from `campus.geojson`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Waypoint {
    pub lat: f64,
    pub lon: f64,
    /// Seconds to stand still here before walking on.
    pub pause_s: f64,
}

const fn wp(lat: f64, lon: f64) -> Waypoint {
    Waypoint {
        lat,
        lon,
        pause_s: 0.0,
    }
}

const fn stop(lat: f64, lon: f64, pause_s: f64) -> Waypoint {
    Waypoint { lat, lon, pause_s }
}

/// A built-in walk across campus.
#[derive(Debug)]
pub struct Route {
    pub name: &'static str,
    /// Zone names a walker should be confirmed in, in this order (others may
    /// appear in between). Checked by the tests against the real tracker.
    // Read only by the route tests, which need the real map.
    #[cfg_attr(not(all(test, real_map)), allow(dead_code))]
    pub expected: &'static [&'static str],
    pub waypoints: &'static [Waypoint],
}

/// Built-in routes. Waypoints follow the roads in `campus.geojson`; stops are
/// zone centroids.
pub const ROUTES: &[Route] = &[
    Route {
        name: "Vinaya Hostel → SOC → KC → SAC",
        expected: &[
            "Vinaya Hostel Block 2",
            "SOC",
            "New Krishna Canteen (KC)",
            "SAC (Student Activity Centre)",
        ],
        waypoints: &[
            stop(10.733_032, 79.015_152, 10.0),
            wp(10.733_130, 79.016_460),
            wp(10.731_904, 79.016_477),
            wp(10.730_866, 79.016_196),
            wp(10.730_023, 79.016_517),
            wp(10.729_861, 79.016_857),
            wp(10.729_708, 79.017_518),
            wp(10.729_507, 79.018_723),
            wp(10.729_493, 79.019_493),
            wp(10.728_989, 79.019_957),
            stop(10.728_797, 79.020_261, 30.0),
            wp(10.728_889, 79.019_863),
            wp(10.728_760, 79.019_866),
            wp(10.727_447, 79.019_889),
            stop(10.727_225, 79.019_964, 30.0),
            wp(10.727_447, 79.019_889),
            wp(10.727_432, 79.019_637),
            wp(10.727_387, 79.018_874),
            wp(10.727_376, 79.018_698),
            wp(10.727_794, 79.018_531),
            stop(10.728_285, 79.018_104, 20.0),
        ],
    },
    Route {
        name: "Ahalya → SAC → New Canopy",
        expected: &["Ahalya", "SAC (Student Activity Centre)", "New Canopy"],
        waypoints: &[
            stop(10.729_467, 79.014_907, 10.0),
            wp(10.729_187, 79.015_421),
            wp(10.729_074, 79.016_372),
            wp(10.728_901, 79.017_423),
            wp(10.728_857, 79.017_674),
            wp(10.728_805, 79.017_972),
            stop(10.728_285, 79.018_104, 30.0),
            wp(10.728_621, 79.018_560),
            wp(10.728_689, 79.018_562),
            wp(10.728_719, 79.019_093),
            wp(10.728_746, 79.019_627),
            stop(10.729_067, 79.019_581, 20.0),
        ],
    },
    Route {
        name: "KC → ASK 1 → Sandipani Sadan → Tennis Ground",
        expected: &[
            "New Krishna Canteen (KC)",
            "ASK 1",
            "Sandipani Sadan",
            "Tennis Ground",
        ],
        waypoints: &[
            stop(10.727_225, 79.019_964, 10.0),
            wp(10.727_447, 79.019_889),
            wp(10.727_452, 79.020_261),
            wp(10.727_526, 79.021_489),
            stop(10.727_002, 79.021_796, 20.0),
            wp(10.727_561, 79.022_245),
            wp(10.727_603, 79.022_411),
            stop(10.727_556, 79.022_972, 20.0),
            wp(10.727_969, 79.023_124),
            stop(10.728_322, 79.023_025, 20.0),
        ],
    },
    Route {
        name: "Nattani Road (off campus) → Mega → TDC → SOC",
        expected: &["Mega", "TDC", "SOC"],
        waypoints: &[
            stop(10.722_693, 79.023_798, 5.0),
            wp(10.725_678, 79.024_042),
            wp(10.727_029, 79.024_233),
            wp(10.728_028, 79.024_363),
            wp(10.728_020, 79.022_647),
            wp(10.728_119, 79.022_448),
            wp(10.728_880, 79.022_048),
            wp(10.728_770, 79.021_462),
            wp(10.728_306, 79.021_088),
            stop(10.728_797, 79.020_261, 20.0),
        ],
    },
];

// ---------------------------------------------------------------- geometry --

/// Great-circle distance in metres between two `(lat, lon)` points.
pub fn haversine_m(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (la1, la2) = (a.0.to_radians(), b.0.to_radians());
    let dlat = la2 - la1;
    let dlon = (b.1 - a.1).to_radians();
    let h = (dlat / 2.0).sin().powi(2) + la1.cos() * la2.cos() * (dlon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().asin()
}

/// Move a `(lat, lon)` point by metres north/east (equirectangular).
fn offset((lat, lon): (f64, f64), north_m: f64, east_m: f64) -> (f64, f64) {
    (
        lat + north_m / M_PER_DEG_LAT,
        lon + east_m / (M_PER_DEG_LAT * lat.to_radians().cos()),
    )
}

/// Average of a `(lon, lat)` ring's vertices (closing vertex excluded), as `(lat, lon)`.
#[allow(clippy::cast_precision_loss)] // vertex counts are tiny
fn vertex_centroid(ring: &[(f64, f64)]) -> (f64, f64) {
    let pts = match ring {
        [first, .., last] if first == last => &ring[..ring.len() - 1],
        _ => ring,
    };
    let n = pts.len().max(1) as f64;
    let (sx, sy) = pts.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
    (sy / n, sx / n)
}

/// Distance in metres from `(lat, lon)` to the nearest edge of a `(lon, lat)` ring.
fn edge_distance_m(ring: &[(f64, f64)], (lat, lon): (f64, f64)) -> f64 {
    let k = M_PER_DEG_LAT * lat.to_radians().cos();
    let to_m = |(x, y): (f64, f64)| ((x - lon) * k, (y - lat) * M_PER_DEG_LAT);
    ring.windows(2)
        .map(|w| {
            let (a, b) = (to_m(w[0]), to_m(w[1]));
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len2 = dx * dx + dy * dy;
            let t = if len2 == 0.0 {
                0.0
            } else {
                (-(a.0 * dx + a.1 * dy) / len2).clamp(0.0, 1.0)
            };
            (a.0 + t * dx).hypot(a.1 + t * dy)
        })
        .fold(f64::INFINITY, f64::min)
}

/// Centre of the campus outline as `(lat, lon)`.
pub fn campus_centre(index: &ZoneIndex) -> Option<(f64, f64)> {
    let campus = index.zones().iter().find(|z| z.kind == "campus")?;
    campus.rings().first().map(|r| vertex_centroid(r))
}

/// Straight-line distance from a position to the campus centre.
pub fn distance_from_campus_m(index: &ZoneIndex, lat: f64, lon: f64) -> Option<f64> {
    campus_centre(index).map(|c| haversine_m((lat, lon), c))
}

/// Zones you can teleport to: everything but the campus outline, sorted by name.
pub fn teleport_zones(index: &ZoneIndex) -> Vec<&Zone> {
    let mut zones: Vec<&Zone> = index
        .zones()
        .iter()
        .filter(|z| z.kind != "campus" && !z.name.is_empty())
        .collect();
    zones.sort_by_cached_key(|z| (z.name.to_lowercase(), z.id.clone()));
    // OSM has a few duplicates (e.g. "Vb1" way + "vb1" relation); list each place once.
    zones.dedup_by(|a, b| a.name.eq_ignore_ascii_case(&b.name));
    zones
}

/// A `(lat, lon)` point that `ZoneIndex::locate` resolves to `Inside(zone)`.
///
/// The vertex centroid when that works; otherwise (L-shaped buildings, or a
/// smaller zone sitting on the centroid) the grid point deepest inside the zone.
pub fn representative_point(index: &ZoneIndex, zone: &Zone) -> (f64, f64) {
    const GRID: u32 = 24;
    let is_here = |p: (f64, f64)| matches!(index.locate(p.0, p.1, 0.0), Some(Match::Inside(z)) if z.id == zone.id);
    let centre = zone
        .rings()
        .first()
        .map_or((0.0, 0.0), |r| vertex_centroid(r));
    if is_here(centre) {
        return centre;
    }
    let pts = zone.rings().iter().flatten();
    let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for &(lon, lat) in pts {
        lo = (lo.0.min(lat), lo.1.min(lon));
        hi = (hi.0.max(lat), hi.1.max(lon));
    }
    let mut best: Option<((f64, f64), f64)> = None;
    for i in 1..GRID {
        for j in 1..GRID {
            let p = (
                lo.0 + (hi.0 - lo.0) * f64::from(i) / f64::from(GRID),
                lo.1 + (hi.1 - lo.1) * f64::from(j) / f64::from(GRID),
            );
            if !is_here(p) {
                continue;
            }
            let depth = zone
                .rings()
                .iter()
                .map(|r| edge_distance_m(r, p))
                .fold(f64::INFINITY, f64::min);
            if best.is_none_or(|(_, d)| depth > d) {
                best = Some((p, depth));
            }
        }
    }
    best.map_or(centre, |(p, _)| p)
}

/// A precise fix at a zone's representative point.
pub fn teleport_fix(index: &ZoneIndex, zone: &Zone) -> Fix {
    let (lat, lon) = representative_point(index, zone);
    Fix {
        lat,
        lon,
        accuracy_m: PRECISE_ACCURACY_M,
    }
}

// ------------------------------------------------------------------- noise --

/// `SplitMix64`: tiny, seedable and identical on every platform.
#[derive(Debug, Clone)]
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `[0, 1)`.
    #[allow(clippy::cast_precision_loss)] // 53-bit mantissa is exact
    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Standard normal (Box–Muller).
    fn gauss(&mut self) -> f64 {
        let u1 = self.unit().max(f64::MIN_POSITIVE);
        let u2 = self.unit();
        (-2.0 * u1.ln()).sqrt() * (TAU * u2).cos()
    }
}

/// Turns a true position into a plausible phone GPS fix, deterministically per seed.
#[derive(Debug, Clone)]
pub struct Noise {
    rng: Rng,
}

impl Noise {
    pub fn new(seed: u64) -> Self {
        Self { rng: Rng(seed) }
    }

    /// A noisy fix around `(lat, lon)`: a few metres of jitter and 5–20 m
    /// accuracy, with an occasional 60 m fix far off (which the tracker drops).
    pub fn apply(&mut self, lat: f64, lon: f64) -> Fix {
        if self.rng.unit() < BAD_FIX_CHANCE {
            let angle = TAU * self.rng.unit();
            let (lat, lon) = offset(
                (lat, lon),
                BAD_FIX_OFFSET_M * angle.sin(),
                BAD_FIX_OFFSET_M * angle.cos(),
            );
            return Fix {
                lat,
                lon,
                accuracy_m: BAD_FIX_ACCURACY_M,
            };
        }
        let (n, e) = (
            JITTER_SIGMA_M * self.rng.gauss(),
            JITTER_SIGMA_M * self.rng.gauss(),
        );
        let (lat, lon) = offset((lat, lon), n, e);
        let (lo, hi) = ACCURACY_RANGE_M;
        Fix {
            lat,
            lon,
            accuracy_m: lo + (hi - lo) * self.rng.unit(),
        }
    }
}

// ------------------------------------------------------------------ replay --

/// One stretch of a route: walking between two points, or pausing (`from == to`).
#[derive(Debug, Clone, Copy)]
struct Leg {
    from: (f64, f64),
    to: (f64, f64),
    start_s: f64,
    dur_s: f64,
}

/// Plays a route back at walking speed, emitting noisy fixes.
#[derive(Debug, Clone)]
pub struct Replay {
    legs: Vec<Leg>,
    total_s: f64,
    length_m: f64,
    t: f64,
    finished: bool,
    noise: Noise,
}

impl Replay {
    pub fn new(route: &Route, seed: u64) -> Self {
        let mut legs = Vec::new();
        let (mut t, mut length_m) = (0.0, 0.0);
        let pts = route.waypoints;
        for (i, w) in pts.iter().enumerate() {
            let here = (w.lat, w.lon);
            if w.pause_s > 0.0 {
                legs.push(Leg {
                    from: here,
                    to: here,
                    start_s: t,
                    dur_s: w.pause_s,
                });
                t += w.pause_s;
            }
            if let Some(next) = pts.get(i + 1) {
                let to = (next.lat, next.lon);
                let d = haversine_m(here, to);
                let dur_s = d / WALK_SPEED_MPS;
                legs.push(Leg {
                    from: here,
                    to,
                    start_s: t,
                    dur_s,
                });
                t += dur_s;
                length_m += d;
            }
        }
        Self {
            legs,
            total_s: t,
            length_m,
            t: 0.0,
            finished: pts.is_empty(),
            noise: Noise::new(seed),
        }
    }

    /// Route duration at 1× speed, pauses included.
    pub fn total_s(&self) -> f64 {
        self.total_s
    }

    /// Simulated time played so far.
    pub fn elapsed_s(&self) -> f64 {
        self.t
    }

    /// Walking distance of the route.
    pub fn length_m(&self) -> f64 {
        self.length_m
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// True (noise-free) position at simulated time `t_s`, clamped to the route.
    pub fn position_at(&self, t_s: f64) -> (f64, f64) {
        let Some(last) = self.legs.last() else {
            return (0.0, 0.0);
        };
        let leg = self
            .legs
            .iter()
            .find(|l| t_s < l.start_s + l.dur_s)
            .unwrap_or(last);
        let f = if leg.dur_s > 0.0 {
            ((t_s - leg.start_s) / leg.dur_s).clamp(0.0, 1.0)
        } else {
            1.0
        };
        (
            leg.from.0 + (leg.to.0 - leg.from.0) * f,
            leg.from.1 + (leg.to.1 - leg.from.1) * f,
        )
    }

    /// The fix for the current time, then advance by `dt_s` of simulated time.
    /// The first call reports the start; `None` once the end has been reported.
    pub fn next_fix(&mut self, dt_s: f64) -> Option<Fix> {
        if self.finished {
            return None;
        }
        let (lat, lon) = self.position_at(self.t);
        let fix = self.noise.apply(lat, lon);
        if self.t >= self.total_s {
            self.finished = true;
        } else {
            self.t = (self.t + dt_s).min(self.total_s);
        }
        Some(fix)
    }
}

// Needs the real campus map (see build.rs); skipped with the sample.
#[cfg(all(test, real_map))]
mod tests {
    use super::super::tracker::{TrackerConfig, Update, ZoneTracker};
    use super::*;

    fn index() -> ZoneIndex {
        ZoneIndex::from_geojson(include_str!(concat!(env!("OUT_DIR"), "/campus.geojson"))).unwrap()
    }

    /// 140 m due north, with a 10 s pause at the start.
    const STRAIGHT: Route = Route {
        name: "test",
        expected: &[],
        waypoints: &[
            stop(10.728, 79.02, 10.0),
            wp(10.728 + 140.0 / M_PER_DEG_LAT, 79.02),
        ],
    };

    #[test]
    fn haversine_matches_known_distances() {
        // One degree of latitude is ~111.2 km on the mean sphere.
        let d = haversine_m((10.0, 79.0), (11.0, 79.0));
        assert!((d - 111_195.0).abs() < 50.0, "{d}");
        assert!(haversine_m((10.7, 79.0), (10.7, 79.0)) < 1e-9);
    }

    #[test]
    fn replay_walks_at_walking_speed() {
        let r = Replay::new(&STRAIGHT, 1);
        assert!((r.length_m() - 140.0).abs() < 0.5, "{}", r.length_m());
        assert!(
            (r.total_s() - (10.0 + 100.0)).abs() < 0.5,
            "{}",
            r.total_s()
        );
        let start = (10.728, 79.02);
        // Still standing during the pause.
        assert!(haversine_m(r.position_at(5.0), start) < 1e-6);
        // Half way through the walk: 70 m along.
        let mid = haversine_m(r.position_at(10.0 + 50.0), start);
        assert!((mid - 70.0).abs() < 0.5, "{mid}");
        // Clamped at the end.
        let end = haversine_m(r.position_at(1e6), start);
        assert!((end - 140.0).abs() < 0.5, "{end}");
    }

    #[test]
    fn replay_emits_one_fix_per_tick_until_the_end() {
        let mut r = Replay::new(&STRAIGHT, 1);
        let mut n = 0;
        while r.next_fix(TICK_S).is_some() {
            n += 1;
        }
        // One fix at t = 0, dt, 2·dt, … below the total, plus one at the end.
        let ticks = |total: f64, dt: f64| {
            (0..100_000u32)
                .take_while(|k| f64::from(*k) * dt < total)
                .count()
                + 1
        };
        assert_eq!(n, ticks(r.total_s(), TICK_S));
        assert!(n > 100);
        assert!(r.is_finished());

        let mut fast = Replay::new(&STRAIGHT, 1);
        let fast_n = std::iter::from_fn(|| fast.next_fix(20.0)).count();
        assert_eq!(fast_n, ticks(fast.total_s(), 20.0));
        assert_eq!(fast_n, 7);
    }

    #[test]
    fn noise_is_deterministic_per_seed() {
        let run = |seed| {
            let mut n = Noise::new(seed);
            (0..200).map(|_| n.apply(10.728, 79.02)).collect::<Vec<_>>()
        };
        assert_eq!(run(7), run(7));
        assert_ne!(run(7), run(8));

        let mut a = Replay::new(&ROUTES[0], 42);
        let mut b = Replay::new(&ROUTES[0], 42);
        for _ in 0..500 {
            assert_eq!(a.next_fix(1.0), b.next_fix(1.0));
        }
    }

    #[test]
    fn noise_stays_within_its_envelope() {
        let mut n = Noise::new(3);
        let fixes: Vec<_> = (0..2000).map(|_| n.apply(10.728, 79.02)).collect();
        let bad = fixes
            .iter()
            .filter(|f| (f.accuracy_m - BAD_FIX_ACCURACY_M).abs() < f64::EPSILON)
            .count();
        assert!((40..=160).contains(&bad), "bad fixes: {bad}");
        for f in &fixes {
            let d = haversine_m((f.lat, f.lon), (10.728, 79.02));
            if (f.accuracy_m - BAD_FIX_ACCURACY_M).abs() < f64::EPSILON {
                assert!((d - BAD_FIX_OFFSET_M).abs() < 1.0, "{d}");
            } else {
                assert!((5.0..=20.0).contains(&f.accuracy_m), "{f:?}");
                assert!(d < 6.0 * JITTER_SIGMA_M, "{d}");
            }
        }
    }

    #[test]
    fn teleport_targets_are_sorted_and_land_inside_their_zone() {
        let idx = index();
        let zones = teleport_zones(&idx);
        assert!(zones.len() > 50);
        assert!(zones.iter().all(|z| z.kind != "campus"));
        assert!(zones
            .windows(2)
            .all(|w| w[0].name.to_lowercase() <= w[1].name.to_lowercase()));
        for z in zones {
            let f = teleport_fix(&idx, z);
            let m = idx.locate(f.lat, f.lon, f.accuracy_m);
            assert!(
                // Duplicate outlines (same name) may resolve to their twin.
                matches!(m, Some(Match::Inside(found))
                    if found.id == z.id || found.name.eq_ignore_ascii_case(&z.name)),
                "teleport to {} landed in {:?}",
                z.name,
                m.map(|m| &m.zone().name)
            );
        }
    }

    #[test]
    fn distance_from_campus() {
        let idx = index();
        // Thanjavur town (old bus stand area), roughly 13 km away.
        let d = distance_from_campus_m(&idx, 10.783, 79.132).unwrap();
        assert!((10_000.0..30_000.0).contains(&d), "{d}");
        let here = distance_from_campus_m(&idx, 10.728_80, 79.020_25).unwrap();
        assert!(here < 500.0, "{here}");
    }

    #[test]
    fn route_waypoints_and_expected_zones_exist() {
        let idx = index();
        for r in ROUTES {
            assert!(r.waypoints.len() >= 2, "{}", r.name);
            for name in r.expected {
                assert!(
                    idx.zones().iter().any(|z| z.name == *name),
                    "{}: no zone {name}",
                    r.name
                );
            }
            for w in r.waypoints {
                // Inside the map's bounding box (campus ± a few hundred metres).
                assert!((10.72..10.74).contains(&w.lat) && (79.01..79.03).contains(&w.lon));
            }
        }
    }

    /// Replays a route through the real tracker; returns the confirmed zone
    /// names in order (`"-"` for off campus).
    fn confirmed_sequence(idx: &ZoneIndex, route: &Route, seed: u64, dt_s: f64) -> Vec<String> {
        let mut tracker = ZoneTracker::new(TrackerConfig::default());
        let mut replay = Replay::new(route, seed);
        let mut seq = Vec::new();
        while let Some(fix) = replay.next_fix(dt_s) {
            if let Update::Changed(id) = tracker.update(idx, fix) {
                seq.push(
                    id.and_then(|id| idx.get(&id))
                        .map_or_else(|| "-".to_string(), |z| z.name.clone()),
                );
            }
        }
        seq
    }

    fn is_subsequence(expected: &[&str], seen: &[String]) -> bool {
        let mut it = seen.iter();
        expected.iter().all(|e| it.any(|s| s == e))
    }

    #[test]
    fn every_route_visits_its_zones_in_order() {
        let idx = index();
        for route in ROUTES {
            for seed in 1..=20 {
                let seq = confirmed_sequence(&idx, route, seed, TICK_S);
                assert!(
                    is_subsequence(route.expected, &seq),
                    "{} (seed {seed}): expected {:?} in order, got {seq:?}",
                    route.name,
                    route.expected
                );
            }
        }
    }

    #[test]
    fn route_from_off_campus_starts_off_campus() {
        let idx = index();
        let route = ROUTES
            .iter()
            .find(|r| r.name.contains("off campus"))
            .unwrap();
        let seq = confirmed_sequence(&idx, route, 1, TICK_S);
        assert_eq!(seq.first().map(String::as_str), Some("-"), "{seq:?}");
    }

    #[test]
    fn routes_still_work_at_5x() {
        let idx = index();
        for route in ROUTES {
            let seq = confirmed_sequence(&idx, route, 1, 5.0 * TICK_S);
            assert!(
                is_subsequence(route.expected, &seq),
                "{} at 5x: {seq:?}",
                route.name
            );
        }
    }
}
