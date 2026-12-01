//! The campus map screen: an offline `MapLibre` map inside the `WebView`, with the
//! zone you are in worked out on-device in Rust.

use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use base64::Engine as _;
use dioxus::prelude::*;
use serde::Deserialize;

use crate::features::campus_map::sim::{self, Replay, ROUTES, SPEEDS, TICK_S};
use crate::features::campus_map::tracker::{Fix, TrackerConfig, Update, ZoneTracker};
use crate::features::campus_map::zones::{Match, ZoneIndex};

const MAPLIBRE_JS: &str = include_str!("../../../../assets/map/vendor/maplibre-gl.js");
const MAPLIBRE_CSS: &str = include_str!("../../../../assets/map/vendor/maplibre-gl.css");
const MAP_JS: &str = include_str!("../../../../assets/map/map.js");
const CAMPUS_GEOJSON: &str = include_str!("../../../../assets/map/campus.geojson");
/// Latin glyphs for map labels (`MapLibre` needs SDF glyph PBFs; there is no font server offline).
const LABEL_GLYPHS: &[u8] =
    include_bytes!("../../../../assets/map/vendor/fonts/Noto-Sans-Medium-0-255.pbf");

/// In simulated mode a desktop click places you; on a phone a tap must pan the
/// map, so placing yourself is a long-press there instead.
const SIMULATE_TAPS: bool = !cfg!(any(target_os = "android", target_os = "ios"));
const PLACE_TIP: &str = if SIMULATE_TAPS {
    "Click the map to put yourself there."
} else {
    "Long-press the map to put yourself there."
};

const MAP_CSS: &str = "
.onm-screen { position: fixed; inset: 0; z-index: 1000; display: flex; flex-direction: column;
  background: #eef2e6; font-family: system-ui, sans-serif; }
.onm-bar { display: flex; align-items: center; gap: 8px; padding: 8px 10px;
  padding-top: calc(8px + env(safe-area-inset-top)); background: #1e3a8a; color: #fff; }
.onm-bar button { background: rgba(255,255,255,.15); color: #fff; border: none; border-radius: 6px;
  padding: 6px 10px; font-weight: 600; font-size: .85rem; }
.onm-where { flex: 1; min-width: 0; }
.onm-where b { display: block; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.onm-where small { display: block; opacity: .8; font-size: .7rem; white-space: nowrap;
  overflow: hidden; text-overflow: ellipsis; }
#campus-map { flex: 1; min-height: 0; touch-action: none; }
.onm-fabs { position: absolute; right: 10px; bottom: calc(28px + env(safe-area-inset-bottom));
  display: flex; flex-direction: column; gap: 8px; }
.onm-fabs button { width: 44px; height: 44px; border-radius: 50%; border: none; background: #fff;
  box-shadow: 0 2px 6px rgba(0,0,0,.3); font-size: 1.1rem; }
.onm-fabs button.on { background: #f97316; color: #fff; }
.onm-sim { background: #f97316; color: #fff; font-weight: 800; font-size: .7rem; letter-spacing: .06em;
  padding: 3px 6px; border-radius: 4px; }
.onm-sheet { position: absolute; left: 0; right: 0; bottom: 0; max-height: 70%; overflow-y: auto;
  display: flex; flex-direction: column; gap: 8px; padding: 12px 14px;
  padding-bottom: calc(14px + env(safe-area-inset-bottom)); background: #fff; color: #1e293b;
  border-radius: 14px 14px 0 0; box-shadow: 0 -4px 16px rgba(0,0,0,.25); font-size: .9rem; }
.onm-sheet-head { display: flex; align-items: center; justify-content: space-between; }
.onm-sheet button { border: none; border-radius: 8px; padding: 8px 12px; font-weight: 600;
  font-size: .85rem; background: #e2e8f0; color: #1e293b; }
.onm-sheet button.on { background: #1e3a8a; color: #fff; }
.onm-seg { display: flex; gap: 4px; }
.onm-seg button { flex: 1; }
.onm-row { display: flex; gap: 6px; align-items: center; }
.onm-row .onm-seg { flex: 1; }
.onm-sheet select { width: 100%; padding: 8px; border-radius: 8px; border: 1px solid #cbd5e1;
  background: #fff; color: inherit; font-size: .9rem; }
.onm-label { font-size: .72rem; font-weight: 700; text-transform: uppercase; color: #64748b;
  margin-top: 4px; }
.onm-sheet small { color: #64748b; font-size: .78rem; }
.onm-friend { width: 26px; height: 26px; border-radius: 50%; background: #f97316; color: #fff;
  font: 700 11px system-ui, sans-serif; display: flex; align-items: center; justify-content: center;
  border: 2px solid #fff; box-shadow: 0 1px 4px rgba(0,0,0,.35); }
";

/// `MapLibre` is ~1 MB; evaluate it once per `WebView`, not on every tab switch.
static MAPLIBRE_LOADED: AtomicBool = AtomicBool::new(false);

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum JsMsg {
    Ready,
    Fix {
        lat: f64,
        lon: f64,
        accuracy: f64,
        #[serde(default)]
        simulated: bool,
    },
    Error {
        message: String,
    },
}

/// Fake friends so the "friends on the map" UI can be tried before any backend
/// exists. This is the shape a presence query would return: (name, zone id).
const DEMO_FRIENDS: &[(&str, &str)] = &[
    ("Arun Kumar", "SOC"),
    ("Divya S", "New Krishna Canteen (KC)"),
    ("Karthik R", "New Krishna Canteen (KC)"),
    ("Meena V", "New Canopy"),
];

/// `~312 km` / `~1.4 km`.
fn fmt_km(km: f64) -> String {
    if km >= 10.0 {
        format!("~{km:.0} km")
    } else {
        format!("~{km:.1} km")
    }
}

/// `m:ss` for replay progress.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // non-negative, minutes-scale
fn fmt_clock(s: f64) -> String {
    let s = s.max(0.0).round() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Hand a simulated fix to the `WebView`: it draws the dot, moves the camera
/// (`"fly"`, `"follow"` or `"none"`) and reports it back as a `fix` message with
/// `simulated: true`, so it takes the same path as a real one.
fn emit_sim_fix(fix: Fix, camera: &str) {
    document::eval(&format!(
        "window.opennetMap.simFix({}, {}, {}, \"{camera}\")",
        fix.lat, fix.lon, fix.accuracy_m
    ));
}

/// Replays are seeded per route so a run is reproducible.
fn route_seed(ix: usize) -> u64 {
    0x5A57_0000 + ix as u64
}

/// Full-screen campus map. `on_close` leaves the map (the Back button).
#[component]
pub fn CampusMap(on_close: EventHandler<()>) -> Element {
    let index = use_hook(|| {
        Rc::new(ZoneIndex::from_geojson(CAMPUS_GEOJSON).expect("bundled campus.geojson is valid"))
    });
    let mut status = use_signal(|| "Loading map…".to_string());
    let mut zone = use_signal(|| None::<String>);
    let mut demo_on = use_signal(|| false);
    // Distance to campus of the last fix, when it was off campus.
    let mut off_km = use_signal(|| None::<f64>);
    let mut tracker = use_signal(|| ZoneTracker::new(TrackerConfig::default()));
    // Location simulator state.
    let mut sim_on = use_signal(|| false);
    let mut sheet_open = use_signal(|| false);
    let mut route_ix = use_signal(|| 0usize);
    let mut speed = use_signal(|| SPEEDS[0]);
    let mut playing = use_signal(|| false);
    let mut replay = use_signal(|| None::<Replay>);
    let targets = use_hook(|| {
        Rc::new(
            sim::teleport_zones(&index)
                .into_iter()
                .map(|z| (z.id.clone(), z.name.clone()))
                .collect::<Vec<_>>(),
        )
    });

    let idx = index.clone();
    use_future(move || {
        let idx = idx.clone();
        async move {
            // Evals run in order in the WebView, so no need to await this one
            // (awaiting it is racy: a fast script reports `EvalError::Finished`).
            // `start()` waits for `window.maplibregl` itself.
            if !MAPLIBRE_LOADED.swap(true, Ordering::SeqCst) {
                document::eval(MAPLIBRE_JS);
            }
            let opts = serde_json::json!({
                "glyphs": base64::engine::general_purpose::STANDARD.encode(LABEL_GLYPHS),
                "simulateTaps": SIMULATE_TAPS,
            });
            let mut ev = document::eval(&format!(
                "{MAP_JS}\nawait window.opennetMap.start(dioxus, {CAMPUS_GEOJSON}, {opts});"
            ));
            loop {
                let msg = match ev.recv::<JsMsg>().await {
                    Ok(m) => m,
                    Err(e) => {
                        status.set(format!("Map channel closed: {e}"));
                        return;
                    }
                };
                match msg {
                    JsMsg::Ready => {
                        if !*sim_on.peek() {
                            status.set("Waiting for GPS… (🧪 to simulate)".into());
                        }
                    }
                    JsMsg::Error { message } => status.set(message),
                    JsMsg::Fix {
                        lat,
                        lon,
                        accuracy,
                        simulated,
                    } => {
                        // A fix still in flight from the source we just switched away from.
                        if simulated != *sim_on.peek() {
                            continue;
                        }
                        let src = if simulated { "sim" } else { "GPS" };
                        let snap = accuracy.min(TrackerConfig::default().max_snap_m);
                        let located = idx.locate(lat, lon, snap);
                        let away_km = located
                            .is_none()
                            .then(|| sim::distance_from_campus_m(&idx, lat, lon))
                            .flatten()
                            .map(|m| m / 1000.0);
                        off_km.set(away_km);
                        let raw = match (located, away_km) {
                            (Some(Match::Inside(z)), _) => format!("inside {}", z.name),
                            (Some(Match::Near(z, d)), _) => format!("{d:.0} m from {}", z.name),
                            (None, Some(km)) => format!("off campus, {} away", fmt_km(km)),
                            (None, None) => "off campus".to_string(),
                        };
                        // Real GPS far from campus: point at the simulator (never auto-switch).
                        let hint = if !simulated && away_km.is_some() {
                            " — try 🧪 simulated location"
                        } else {
                            ""
                        };
                        let fix = Fix {
                            lat,
                            lon,
                            accuracy_m: accuracy,
                        };
                        let update = tracker.write().update(&idx, fix);
                        match update {
                            Update::Rejected => status
                                .set(format!("{src} ±{accuracy:.0} m — too inaccurate, ignored")),
                            Update::Same => {
                                status.set(format!("{src} ±{accuracy:.0} m · {raw}{hint}"));
                            }
                            Update::Changed(id) => {
                                status.set(format!("{src} ±{accuracy:.0} m · {raw}{hint}"));
                                let name = id
                                    .as_deref()
                                    .and_then(|id| idx.get(id))
                                    .map(|z| z.name.clone());
                                zone.set(name);
                                let js_id = serde_json::to_string(&id.unwrap_or_default())
                                    .unwrap_or_default();
                                document::eval(&format!("window.opennetMap.highlight({js_id})"));
                            }
                        }
                    }
                }
            }
        }
    });

    // Route replay clock: one fix per tick while playing. Speed-ups advance
    // simulated time faster; the fix rate stays the same.
    use_future(move || async move {
        loop {
            tokio::time::sleep(Duration::from_secs_f64(TICK_S)).await;
            if !*playing.peek() {
                continue;
            }
            let dt = TICK_S * f64::from(*speed.peek());
            let fix = replay.write().as_mut().and_then(|r| r.next_fix(dt));
            match fix {
                Some(f) => emit_sim_fix(f, "follow"),
                None => playing.set(false),
            }
        }
    });

    // Switch between real GPS and the simulator. Starts from a clean slate:
    // replay stopped, tracker reset, no zone.
    let mut set_source = move |on: bool| {
        if *sim_on.peek() == on {
            return;
        }
        sim_on.set(on);
        playing.set(false);
        replay.set(None);
        tracker.set(ZoneTracker::new(TrackerConfig::default()));
        zone.set(None);
        off_km.set(None);
        let src = if on { "sim" } else { "gps" };
        document::eval(&format!(
            "window.opennetMap.setSource(\"{src}\"); window.opennetMap.highlight(\"\")"
        ));
        status.set(if on {
            format!("Simulated location · {PLACE_TIP}")
        } else {
            "Waiting for GPS…".into()
        });
    };

    let teleport = {
        let idx = index.clone();
        move |e: Event<FormData>| {
            let Some(z) = idx.get(&e.value()) else {
                return;
            };
            set_source(true);
            playing.set(false);
            replay.set(None);
            // A teleport is a jump, not a walk: accept it without debounce.
            tracker.set(ZoneTracker::new(TrackerConfig::default()));
            emit_sim_fix(sim::teleport_fix(&idx, z), "fly");
        }
    };

    let mut stop_replay = move || {
        playing.set(false);
        replay.set(None);
    };

    let toggle_play = move |_| {
        if playing() {
            playing.set(false);
            return;
        }
        set_source(true);
        if replay.peek().as_ref().is_none_or(Replay::is_finished) {
            let ix = route_ix();
            let mut r = Replay::new(&ROUTES[ix], route_seed(ix));
            // Walking starts at the route's first point; don't debounce the jump there.
            tracker.set(ZoneTracker::new(TrackerConfig::default()));
            if let Some(f) = r.next_fix(TICK_S * f64::from(speed())) {
                emit_sim_fix(f, "fly");
            }
            replay.set(Some(r));
        }
        playing.set(true);
    };

    use_drop(|| {
        document::eval("window.opennetMap && window.opennetMap.stop()");
    });

    let toggle_demo = {
        let idx = index.clone();
        move |_| {
            let on = !demo_on();
            demo_on.set(on);
            let friends: Vec<_> = if on {
                DEMO_FRIENDS
                    .iter()
                    .filter_map(|(name, zone_name)| {
                        let z = idx.zones().iter().find(|z| z.name == *zone_name)?;
                        Some(serde_json::json!({ "name": name, "zone": z.id }))
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let arg = serde_json::Value::Array(friends);
            document::eval(&format!("window.opennetMap.setFriends({arg})"));
        }
    };

    let here = zone().unwrap_or_else(|| match off_km() {
        Some(km) => format!("Off campus · {} from SASTRA", fmt_km(km)),
        None => "Off campus / unknown".into(),
    });
    let demo_class = if demo_on() { "on" } else { "" };
    let sim_class = if sim_on() { "on" } else { "" };
    let progress = match replay.read().as_ref() {
        Some(r) if r.is_finished() => format!("Finished · {}", fmt_clock(r.total_s())),
        Some(r) => format!(
            "{} / {} · {}×{}",
            fmt_clock(r.elapsed_s()),
            fmt_clock(r.total_s()),
            speed(),
            if playing() { "" } else { " · paused" }
        ),
        None => {
            let r = Replay::new(&ROUTES[route_ix()], 0);
            format!(
                "{:.1} km · ~{} at walking pace",
                r.length_m() / 1000.0,
                fmt_clock(r.total_s())
            )
        }
    };

    rsx! {
        style { {MAPLIBRE_CSS} }
        style { {MAP_CSS} }
        div { class: "onm-screen",
            div { class: "onm-bar",
                button { onclick: move |_| on_close.call(()), "← Back" }
                if sim_on() {
                    span { class: "onm-sim", title: "Simulated location, not your real position", "SIM" }
                }
                div { class: "onm-where",
                    b { "📍 {here}" }
                    small { "{status}" }
                }
            }
            div { id: "campus-map" }
            if sheet_open() {
                div { class: "onm-sheet",
                    div { class: "onm-sheet-head",
                        b { "Location source" }
                        button { title: "Close", onclick: move |_| sheet_open.set(false), "✕" }
                    }
                    div { class: "onm-seg",
                        button {
                            class: if sim_on() { "" } else { "on" },
                            onclick: move |_| set_source(false),
                            "📡 Real GPS"
                        }
                        button {
                            class: "{sim_class}",
                            onclick: move |_| set_source(true),
                            "🧪 Simulated"
                        }
                    }
                    small { "{PLACE_TIP} Simulated fixes never leave the device." }
                    span { class: "onm-label", "Teleport to" }
                    select { value: "", onchange: teleport,
                        option { value: "", "Choose a place…" }
                        for (id , name) in targets.iter() {
                            option { key: "{id}", value: "{id}", "{name}" }
                        }
                    }
                    span { class: "onm-label", "Walk a route" }
                    select {
                        value: "{route_ix}",
                        onchange: move |e: Event<FormData>| {
                            if let Ok(ix) = e.value().parse::<usize>() {
                                if ix < ROUTES.len() {
                                    stop_replay();
                                    route_ix.set(ix);
                                }
                            }
                        },
                        for (i , r) in ROUTES.iter().enumerate() {
                            option { key: "{i}", value: "{i}", "{r.name}" }
                        }
                    }
                    div { class: "onm-row",
                        div { class: "onm-seg",
                            for s in SPEEDS {
                                button {
                                    key: "{s}",
                                    class: if speed() == s { "on" } else { "" },
                                    onclick: move |_| speed.set(s),
                                    "{s}×"
                                }
                            }
                        }
                        button { class: "on", onclick: toggle_play,
                            if playing() {
                                "⏸ Pause"
                            } else {
                                "▶ Play"
                            }
                        }
                        button { title: "Stop", onclick: move |_| stop_replay(), "■" }
                    }
                    small { "{progress}" }
                }
            } else {
            div { class: "onm-fabs",
                button {
                    title: "Simulate location",
                    class: "{sim_class}",
                    onclick: move |_| sheet_open.set(true),
                    "🧪"
                }
                button {
                    title: "Show demo friends",
                    class: "{demo_class}",
                    onclick: toggle_demo,
                    "👥"
                }
                button {
                    title: "Whole campus",
                    onclick: |_| {
                        document::eval("window.opennetMap.resetView()");
                    },
                    "🗺️"
                }
                button {
                    title: "My location",
                    onclick: |_| {
                        document::eval("window.opennetMap.recenter()");
                    },
                    "◎"
                }
            }
            }
        }
    }
}
