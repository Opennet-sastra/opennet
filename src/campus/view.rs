//! The campus map screen: an offline `MapLibre` map inside the `WebView`, with the
//! zone you are in worked out on-device in Rust.

use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

use dioxus::prelude::*;
use serde::Deserialize;

use super::tracker::{Fix, TrackerConfig, Update, ZoneTracker};
use super::zones::{Match, ZoneIndex};

const MAPLIBRE_JS: &str = include_str!("../../assets/map/vendor/maplibre-gl.js");
const MAPLIBRE_CSS: &str = include_str!("../../assets/map/vendor/maplibre-gl.css");
const MAP_JS: &str = include_str!("../../assets/map/map.js");
const CAMPUS_GEOJSON: &str = include_str!("../../assets/map/campus.geojson");

const MAP_CSS: &str = "
.onm-label { font: 600 10px system-ui, sans-serif; color: #1e293b; background: rgba(255,255,255,.8);
  padding: 1px 4px; border-radius: 3px; white-space: nowrap; pointer-events: none; }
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

#[component]
pub fn CampusMap() -> Element {
    let index = use_hook(|| {
        Rc::new(ZoneIndex::from_geojson(CAMPUS_GEOJSON).expect("bundled campus.geojson is valid"))
    });
    let mut status = use_signal(|| "Loading map…".to_string());
    let mut zone = use_signal(|| None::<String>);
    let mut raw = use_signal(String::new);
    let mut demo_on = use_signal(|| false);

    let idx = index.clone();
    use_future(move || {
        let idx = idx.clone();
        async move {
            if !MAPLIBRE_LOADED.swap(true, Ordering::SeqCst) {
                if let Err(e) = document::eval(MAPLIBRE_JS).await {
                    status.set(format!("Could not load MapLibre: {e}"));
                    return;
                }
            }
            let mut ev = document::eval(&format!(
                "{MAP_JS}\nawait window.opennetMap.start(dioxus, {CAMPUS_GEOJSON});"
            ));
            let mut tracker = ZoneTracker::new(TrackerConfig::default());
            loop {
                let msg = match ev.recv::<JsMsg>().await {
                    Ok(m) => m,
                    Err(e) => {
                        status.set(format!("Map channel closed: {e}"));
                        return;
                    }
                };
                match msg {
                    JsMsg::Ready => status.set("Waiting for GPS… (tap the map to simulate)".into()),
                    JsMsg::Error { message } => status.set(message),
                    JsMsg::Fix {
                        lat,
                        lon,
                        accuracy,
                        simulated,
                    } => {
                        let fix = Fix {
                            lat,
                            lon,
                            accuracy_m: accuracy,
                        };
                        let src = if simulated { "tap" } else { "GPS" };
                        let snap = accuracy.min(TrackerConfig::default().max_snap_m);
                        raw.set(match idx.locate(lat, lon, snap) {
                            Some(Match::Inside(z)) => {
                                format!("{src} ±{accuracy:.0} m → inside {}", z.name)
                            }
                            Some(Match::Near(z, d)) => {
                                format!("{src} ±{accuracy:.0} m → {d:.0} m from {}", z.name)
                            }
                            None => format!("{src} ±{accuracy:.0} m → off campus"),
                        });
                        match tracker.update(&idx, fix) {
                            Update::Rejected => {
                                status.set(format!("Ignoring fix, accuracy ±{accuracy:.0} m"));
                            }
                            Update::Same => status.set("Tracking".into()),
                            Update::Changed(id) => {
                                status.set("Tracking".into());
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

    let here = zone().unwrap_or_else(|| "Off campus / unknown".into());

    rsx! {
        style { {MAPLIBRE_CSS} }
        style { {MAP_CSS} }
        div {
            style: "display: flex; flex-direction: column; gap: 8px;",
            div {
                style: "display: flex; justify-content: space-between; align-items: center; gap: 8px; flex-wrap: wrap;",
                div {
                    div { style: "font-weight: 700; color: #1e3a8a;", "📍 You are in: {here}" }
                    div { style: "font-size: 0.75rem; color: #64748b;", "{status}" }
                    if !raw().is_empty() {
                        div { style: "font-size: 0.75rem; color: #64748b;", "Last fix: {raw}" }
                    }
                }
                button {
                    style: "background: #f97316; color: white; border: none; padding: 6px 10px; \
                            border-radius: 6px; font-weight: 600; cursor: pointer;",
                    onclick: toggle_demo,
                    if demo_on() { "Hide demo friends" } else { "Show demo friends" }
                }
            }
            div {
                id: "campus-map",
                style: "width: 100%; height: 65vh; min-height: 320px; border-radius: 8px; overflow: hidden;",
            }
            div {
                style: "font-size: 0.7rem; color: #94a3b8;",
                "Map data © OpenStreetMap contributors (ODbL). Tap the map to simulate a position."
            }
        }
    }
}
