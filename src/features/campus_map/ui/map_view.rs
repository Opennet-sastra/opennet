//! The campus map screen: an offline `MapLibre` map inside the `WebView`, with the
//! zone you are in worked out on-device in Rust.

use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

use base64::Engine as _;
use dioxus::prelude::*;
use serde::Deserialize;

use crate::features::campus_map::tracker::{Fix, TrackerConfig, Update, ZoneTracker};
use crate::features::campus_map::zones::{Match, ZoneIndex};

const MAPLIBRE_JS: &str = include_str!("../../../../assets/map/vendor/maplibre-gl.js");
const MAPLIBRE_CSS: &str = include_str!("../../../../assets/map/vendor/maplibre-gl.css");
const MAP_JS: &str = include_str!("../../../../assets/map/map.js");
const CAMPUS_GEOJSON: &str = include_str!("../../../../assets/map/campus.geojson");
/// Latin glyphs for map labels (`MapLibre` needs SDF glyph PBFs; there is no font server offline).
const LABEL_GLYPHS: &[u8] =
    include_bytes!("../../../../assets/map/vendor/fonts/Noto-Sans-Medium-0-255.pbf");

/// On a phone a tap must pan the map; only on desktop does a click stand in for GPS.
const SIMULATE_TAPS: bool = !cfg!(any(target_os = "android", target_os = "ios"));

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

/// Full-screen campus map. `on_close` leaves the map (the Back button).
#[component]
pub fn CampusMap(on_close: EventHandler<()>) -> Element {
    let index = use_hook(|| {
        Rc::new(ZoneIndex::from_geojson(CAMPUS_GEOJSON).expect("bundled campus.geojson is valid"))
    });
    let mut status = use_signal(|| "Loading map…".to_string());
    let mut zone = use_signal(|| None::<String>);
    let mut demo_on = use_signal(|| false);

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
                    JsMsg::Ready => status.set(
                        if SIMULATE_TAPS {
                            "Waiting for GPS… (click the map to simulate)"
                        } else {
                            "Waiting for GPS…"
                        }
                        .into(),
                    ),
                    JsMsg::Error { message } => status.set(message),
                    JsMsg::Fix {
                        lat,
                        lon,
                        accuracy,
                        simulated,
                    } => {
                        let src = if simulated { "tap" } else { "GPS" };
                        let snap = accuracy.min(TrackerConfig::default().max_snap_m);
                        let raw = match idx.locate(lat, lon, snap) {
                            Some(Match::Inside(z)) => format!("inside {}", z.name),
                            Some(Match::Near(z, d)) => format!("{d:.0} m from {}", z.name),
                            None => "off campus".to_string(),
                        };
                        let fix = Fix {
                            lat,
                            lon,
                            accuracy_m: accuracy,
                        };
                        match tracker.update(&idx, fix) {
                            Update::Rejected => status
                                .set(format!("{src} ±{accuracy:.0} m — too inaccurate, ignored")),
                            Update::Same => status.set(format!("{src} ±{accuracy:.0} m · {raw}")),
                            Update::Changed(id) => {
                                status.set(format!("{src} ±{accuracy:.0} m · {raw}"));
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
    let demo_class = if demo_on() { "on" } else { "" };

    rsx! {
        style { {MAPLIBRE_CSS} }
        style { {MAP_CSS} }
        div { class: "onm-screen",
            div { class: "onm-bar",
                button { onclick: move |_| on_close.call(()), "← Back" }
                div { class: "onm-where",
                    b { "📍 {here}" }
                    small { "{status}" }
                }
            }
            div { id: "campus-map" }
            div { class: "onm-fabs",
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
