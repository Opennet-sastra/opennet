# Campus map

An offline, full-screen map of the SASTRA campus. It shows where you are and
which building or area you're in. Everything runs on the phone: the map data,
the renderer, the fonts and the zone detection are all inside the app. No tile
server, no network, and your location never leaves the device.

> Status: **spike / alpha.** The map, GPS and zone detection work on Android
> and desktop. "Friends on the map" is a demo with fake data. There is no
> backend yet.

---

## Contents

1. [What the user sees](#what-the-user-sees)
2. [How it works (overview)](#how-it-works-overview)
3. [Files](#files)
4. [Map data: `campus.geojson`](#map-data-campusgeojson)
5. [Zone detection (`zones.rs`)](#zone-detection-zonesrs)
6. [Smoothing GPS (`tracker.rs`)](#smoothing-gps-trackerrs)
7. [The map screen (`view.rs`)](#the-map-screen-viewrs)
8. [Rust ⇄ JavaScript bridge (`map.js`)](#rust--javascript-bridge-mapjs)
9. [Rendering choices and performance](#rendering-choices-and-performance)
10. [Permissions and privacy](#permissions-and-privacy)
11. [Building, running and testing](#building-running-and-testing)
12. [Testing without being on campus](#testing-without-being-on-campus)
13. [Updating the map data](#updating-the-map-data)
14. [Troubleshooting](#troubleshooting)
15. [Limitations and next steps](#limitations-and-next-steps)
16. [Licences and attribution](#licences-and-attribution)

---

## What the user sees

Tapping **🗺️ Map** in the tab bar opens the map full screen. It works both
logged in and logged out.

| Element | What it does |
|---|---|
| **← Back** | Leaves the map (goes back to the Updates tab). |
| **SIM badge** | Orange `SIM` next to Back while the location is simulated. Never shown for real GPS. |
| **📍 header** | The *confirmed* zone you're in, e.g. "SOC". Off campus it shows the distance, e.g. "Off campus · ~312 km from SASTRA"; before any fix, "Off campus / unknown". |
| **Status line** | The latest raw fix: source (GPS/sim), accuracy, and where it fell, e.g. `GPS ±9 m · 4 m from New Canopy`. A real fix off campus adds a hint to try the simulator. |
| **Map** | 2.5D campus with extruded buildings, roads, green areas and labels. Your zone is highlighted in blue. A blue dot and an accuracy circle show your position. |
| **Zoom / compass** (top right) | MapLibre navigation control. Drag the compass to tilt. |
| **🧪** | Opens the location simulator sheet (orange while simulating). See [Testing without being on campus](#testing-without-being-on-campus). |
| **👥** | Shows or hides demo friends (orange initials) on their zones. |
| **🗺️** | Fits the whole campus back into view. |
| **◎** | Centres on your last position. |

The map always starts on **real GPS**. In **simulated** mode you can place
yourself by clicking the map (desktop) or long-pressing it (phones, ~500 ms
without dragging), teleport to a named place, or replay a walking route. A
normal tap always just pans.

---

## How it works (overview)

```text
┌──────────────────────── Rust (Dioxus) ────────────────────────┐
│  CampusMap component (src/features/campus_map/ui/map_view.rs)                     │
│    • evals MapLibre + map.js into the WebView                 │
│    • receives {ready | fix | error} messages                  │
│    • ZoneIndex::locate()  ── point-in-polygon + snap          │
│    • ZoneTracker::update() ── accuracy filter + debounce      │
│    • calls highlight(zoneId) / setFriends / recenter / ...    │
└───────────────▲───────────────────────────────┬───────────────┘
   dioxus.send  │  JSON messages                │ document::eval
┌───────────────┴──────── WebView (JS) ─────────▼───────────────┐
│  window.opennetMap (assets/map/map.js)                        │
│    • MapLibre GL map from the embedded GeoJSON                │
│    • navigator.geolocation.watchPosition → fix messages       │
│    • glyphs served from memory via the custom onm:// protocol │
└───────────────────────────────────────────────────────────────┘
```

The split is deliberate:

- **JavaScript only draws and reports GPS.** MapLibre is the most mature
  offline vector renderer that runs in a WebView.
- **Rust decides where you are.** Zone matching and smoothing are plain,
  unit-tested Rust with no WebView in the loop. The same code can later run on
  a server or in a background service.

All assets are compiled into the binary with `include_str!` /
`include_bytes!`, so there's nothing to download or unpack at run time.

---

## Files

| Path | Purpose |
|---|---|
| `src/features/campus_map/mod.rs` | Module root. Exports `CampusMap`, `tracker`, `zones`. |
| `src/features/campus_map/ui/map_view.rs` | The Dioxus component: UI, CSS, eval channel, demo friends. |
| `src/features/campus_map/zones.rs` | `ZoneIndex`: parses the GeoJSON and maps a lat/lon to a zone. Has tests. |
| `src/features/campus_map/tracker.rs` | `ZoneTracker`: turns noisy fixes into a stable current zone. Has tests. |
| `src/features/campus_map/sim.rs` | Location simulator, pure Rust: teleport points, built-in routes, replay, seeded GPS noise, distance to campus. Has tests, including route replays through the real tracker. |
| `assets/map/map.js` | WebView side: map style, GPS, highlight, friends, glyph protocol. |
| `assets/map/campus.geojson` | **Generated** map data the app embeds (~140 KB). Don't edit by hand. |
| `assets/map/campus-extra.geojson` | **Hand-curated** places, paths and fixes; wins over OSM. Edit this. |
| `tools/data/overture-buildings.geojson` | Frozen snapshot of satellite-detected building footprints (Overture). |
| `assets/map/vendor/maplibre-gl.{js,css}` | MapLibre GL JS **5.24.1** (UMD build, ~1 MB). Version in `vendor/VERSION`. |
| `assets/map/vendor/fonts/Noto-Sans-Medium-0-255.pbf` | SDF glyphs for labels (Latin range only). |
| `tools/campus_geojson.py` | Builds `campus.geojson`: OSM + `campus-extra` + detected footprints. |
| `tools/fetch_overture_buildings.py` | Refreshes the footprint snapshot (needs `duckdb`, slow). |
| `tools/data/map-boundary.geojson` | The area the map shows, drawn by the user (the build smooths it: wobble removed, corners rounded, see `smooth_ring`). The build drops or cuts everything outside it; the app paints the outside blank and keeps the camera within ~400 m of it (min zoom 14). Edit this polygon to grow or shrink the map. |
| `tools/data/campus.osm` | Frozen OSM snapshot the build uses (`--input`), so rebuilds don't drift with live OSM. |
| `tools/tree_canopy.py` → `tools/data/tree-canopy.geojson` | Tree canopy from Sentinel-2 NDVI, minus buildings, roads and pitches. |
| `tools/map-style/` | `npm run check`: validates the style `map.js` builds. **Run it after touching `style()`**: one bad expression blanks the whole map. |
| `Dioxus.toml` → `[permissions] location` | Android fine-location permission for the WebView. |
| `src/screens.rs` | the map route renders `CampusMap { on_close }`. |
| `Cargo.toml` → `tokio` (`time`) | 1 s replay clock. Already in the tree through Dioxus' desktop/mobile runtime. |

---

## Map data: `campus.geojson`

A single GeoJSON `FeatureCollection` built by `tools/campus_geojson.py` from
three layers, later layers filling in or overriding earlier ones:

1. **OpenStreetMap** — the base: campus outline, roads, named buildings.
2. **`campus-extra.geojson`** — our own hand-curated data. OSM is thin here
   (two footpaths, no grass or tree areas, cafés missing), so this layer is
   where real campus knowledge goes, and it always wins.
3. **Detected footprints** — buildings found in satellite imagery by Google
   Open Buildings and Microsoft ML Footprints (via Overture Maps). They only
   fill gaps: one is skipped if it overlaps a building from layers 1–2 or is
   under 20 m². They are unnamed and never zones.

The bounding box is lon 79.010–79.030, The bounding box is lon 79.010–79.030,
lat 10.722–10.738: the Thirumalaisamudram campus plus nearby hostels and shops.

Every feature has these properties:

| Property | Meaning |
|---|---|
| `id` | Stable id: `w<way>`, `r<relation>`, `n<node>` (OSM), `x-…` (campus-extra), `o-<n>` (detected). |
| `name` | Display name. Empty for unnamed buildings. |
| `kind` | `campus` · `building` · `area` · `road` · `poi` |
| `zone` | `true` if a phone can be "in" it: the campus outline, plus every **named** building or area. |
| `levels` | Buildings only. `building:levels`, default 2. Used for extrusion height (levels × 3.5 m). |
| `class` | Styling class. Roads: `major` `minor` `track` `path` `bridge`. Areas: `park` `trees` `pitch` `sports` `water` `farm` `parking` `bare` `other`. Buildings: `academic` `hostel` `food` `shop` `other`. POIs: `food` `money` `gate` `stay` `worship` `other`. |
| `sport` | Pitches only (`cricket`, `tennis`, …). Courts get a clay colour, fields a striped grass texture. |
| `walkway` | `true` on routes students actually walk (drawn with an amber glow). |
| `aliases` | Optional list of other names people use ("gl", "red chelly"), for search later. |
| `detected` | `true` on satellite-detected footprints. |

The current file has 515 features: 1 campus outline, 307 buildings (74 from
OSM + campus-extra, 233 detected), 17 areas, 101 roads and 19 POIs. That makes
**64 zones**.

The campus outline is OSM way `133144257` ("Sastra Deemed University"). It's
picked out by id because nothing in its tags distinguishes it.

---

## Zone detection (`zones.rs`)

`ZoneIndex::from_geojson` keeps only features with `zone: true` and
`Polygon` / `MultiPolygon` geometry. It stores each outer ring as `(lon, lat)`
and works out an approximate area in m². Holes (inner rings) are ignored.

`ZoneIndex::locate(lat, lon, snap_m)` returns `Inside(zone)`,
`Near(zone, distance_m)` or `None`:

1. **Inside test.** Even-odd ray casting against every ring. If several zones
   contain the point, the **smallest by area** wins, so "SOC" beats the campus
   outline around it.
2. If that winner is a real building or area (not `campus`), return
   `Inside(it)`.
3. **Snap.** Otherwise, find the building or area whose edge is closest. If it
   is within `snap_m` metres, return `Near(it, d)`. This handles GPS drift just
   outside a small building, like standing at the canteen door.
4. **Fallback.** Inside the campus outline but near nothing → `Inside(campus)`.
   Outside everything → `None` (off campus).

Distances use an equirectangular projection around the point (metres per
degree = 111 320 × cos(lat) for longitude). That's accurate to well under a
metre at campus scale. Areas use the shoelace formula in the same projection.

---

## Smoothing GPS (`tracker.rs`)

Raw phone GPS jumps around. The old canopy and SOC are only ~30 m apart, so
taking each fix as-is makes the header flicker between buildings.
`ZoneTracker` adds three rules:

| Setting (`TrackerConfig`) | Default | Effect |
|---|---|---|
| `max_accuracy_m` | 50 | Fixes with a worse accuracy radius are **rejected** outright. |
| `max_snap_m` | 15 | Snap distance = `min(fix accuracy, 15 m)`, so a precise fix doesn't snap far. |
| `confirmations` | 2 | A **new** zone must be seen this many times in a row before it replaces the current one. |

The **first** usable fix is accepted immediately, so the header fills in
quickly. A one-off jump to another zone followed by a return resets the streak.

`update()` returns `Rejected`, `Same`, or `Changed(Option<zone id>)`. Only
`Changed` updates the header and the blue highlight. The status line always
shows the raw fix, which makes debugging easy.

---

## The map screen (`view.rs`)

`CampusMap(on_close)` does the following:

1. **Parses the zones once** (`use_hook`) from the embedded GeoJSON.
2. **Loads MapLibre once per WebView.** A static `MAPLIBRE_LOADED` flag skips
   re-evaluating the ~1 MB bundle when you leave the tab and come back.
   *It is not awaited.* Awaiting it was racy: a fast script reports
   `EvalError::Finished` and the map stayed blank. Evals run in order, and
   `start()` polls for `window.maplibregl` itself.
3. **Starts the map.** It evals `map.js` followed by
   `await window.opennetMap.start(dioxus, <geojson>, {glyphs, simulateTaps})`.
   The glyph PBF goes in as base64. `simulateTaps` is `true` on desktop only:
   there a click places you in simulated mode; phones use a long-press.
4. **Runs a message loop** on that eval channel. It feeds each `fix` through
   `locate()` (for the status line) and `ZoneTracker` (for the confirmed zone).
   On `Changed`, it calls `window.opennetMap.highlight(id)`.
5. **Runs the simulator.** A second `use_future` ticks once a second and, while
   a route is playing, feeds the next replay fix to `simFix`. Switching the
   source resets the tracker; fixes from the other source are ignored.
6. **Cleans up.** `use_drop` calls `window.opennetMap.stop()`, which stops the
   GPS watch and removes the map.

**Demo friends.** `DEMO_FRIENDS` is a hard-coded list of `(name, zone name)`
pairs. It has the same shape a future "who's where" query would return. The 👥
button resolves the names to zone ids and calls `setFriends([...])`.

The screen uses `position: fixed; inset: 0; z-index: 1000` to cover the app's
own header and tab bar. It also respects `env(safe-area-inset-*)` for notches.

---

## Rust ⇄ JavaScript bridge (`map.js`)

`map.js` defines `window.opennetMap`. All messages are JSON.

**JS → Rust** (via `dioxus.send`, read with `ev.recv::<JsMsg>()`):

| Message | When |
|---|---|
| `{kind: "ready"}` | Map style loaded. GPS watch starts right after. |
| `{kind: "fix", lat, lon, accuracy, simulated}` | Each `watchPosition` update (`simulated: false`), or a simulated fix: click/long-press placement, teleport or route replay (`simulated: true`). |
| `{kind: "error", message}` | No geolocation, GPS error (code + message), MapLibre error, or MapLibre not loaded within 15 s. |

**Rust → JS** (via `document::eval`):

| Call | Effect |
|---|---|
| `start(dioxus, geo, opts)` | Builds the map. Never resolves, which keeps the eval channel open. |
| `highlight(zoneId)` | Paints that zone blue. Pass `""` to clear. |
| `setFriends([{name, zone}])` | Replaces friend markers. Initials are placed at the zone's centroid and offset when several people share a zone. |
| `recenter()` | Eases to your last position (zoom ≥ 17.5). |
| `resetView()` | Fits the campus outline. |
| `setSource("gps" \| "sim")` | `sim` clears the geolocation watch; `gps` starts it again. |
| `simFix(lat, lon, accuracy, move)` | Draws a simulated fix, moves the camera (`"fly"`, `"follow"` keeps it in view, `"none"`) and reports it as a `fix` with `simulated: true`. |
| `stop()` | Clears the GPS watch and removes the map. |

GPS options: `enableHighAccuracy: true, maximumAge: 5000, timeout: 30000`.

**Map style layers**, bottom to top: background → campus fill + dashed edge →
areas (textured by `class`; tree canopy has a crown texture and a soft shadow)
→ walkway glow → roads and paths (casing + fill at **real widths in metres**,
`ROAD_M`: major 12 m, minor 6 m, track 4 m, path 2.5 m) → foot bridge →
individual trees (from zoom 16.5) → buildings (`fill-extrusion`, coloured by
`class`) → highlight → accuracy circle → position dot → POI dots → road names
→ labels.

Three sources are derived in `map.js` from `campus.geojson` at start-up:
`trees` (one point per ~10 m inside canopy, deterministic jitter, ~14k),
`labels` (one point per named place, so big polygons aren't labelled twice)
and `me`. Label priority: `important: true` places (set in campus-extra),
then food buildings, other buildings, food pins, areas, other pins.

Textures are tiny canvases drawn in `map.js` (`PATTERNS`) and handed to
MapLibre on its `styleimagemissing` event, so there are no image files to ship.

---

## Rendering choices and performance

These came out of testing on real phones:

- **Labels are a MapLibre `symbol` layer**, drawn on the GPU with collision
  detection, so overlapping names are dropped instead of piling up. They used
  to be ~60 DOM markers repositioned every frame, which was the main cause of
  jank on phones. Labels appear from zoom 15.5, and buildings win collisions
  over areas (`symbol-sort-key`).
- **Fonts work offline.** MapLibre needs SDF glyph PBFs from a URL. The style
  points at `onm://fonts/{fontstack}/{range}.pbf`, and a custom
  `maplibregl.addProtocol("onm", …)` handler serves the embedded Noto Sans
  Medium 0–255 range from memory. Other ranges get an empty PBF, so non-Latin
  characters don't render (campus names are all Latin).
- **Pixel ratio is capped at 2×.** Phones report a DPR of 3 or more. 2× looks
  the same and costs far less fill-rate.
- **A `ResizeObserver`** keeps the canvas matched to its container. The map
  can be created before layout settles.
- **Panning is bounded** to the campus ±0.01° (`maxBounds`). Pitch starts at
  40° (max 65°).

---

## Permissions and privacy

- `Dioxus.toml` declares `location = { precision = "fine", … }`, so the APK
  asks for `ACCESS_FINE_LOCATION`. The WebView reads it through
  `navigator.geolocation`.
- If permission is denied, GPS errors appear in the status line. The map still
  works, but no zone is detected.
- **Nothing is sent anywhere.** Fixes go only from the WebView to Rust in the
  same process. Zone matching happens on the device. When a friends feature
  exists, the design is to share **only the zone id**, never coordinates. See
  the module doc in `zones.rs`.

---

## Building, running and testing

```bash
just run          # desktop: open the Map tab, 🧪 → Simulated, click on buildings
just apk          # Android APK (ARM64)
cargo test campus # zone, tracker and simulator tests (20 tests, run in CI via `just check`)
```

Install on a phone (Windows, from the repo root):

```bat
"%ANDROID_HOME%\platform-tools\adb.exe" install -r target\dx\opennet\debug\android\app\app\build\outputs\apk\debug\app-debug.apk
```

The unit tests use the real `campus.geojson` and check known points:

- Inside SOC, KC and New Canopy, the building wins over the campus.
- 5 m north of KC snaps to KC (`Near`, < 6 m).
- Open ground inside the campus resolves to `campus`.
- A point in Thanjavur town resolves to `None`.
- Tracker: the first fix is accepted, a single jump is ignored, two in a row
  switch, and inaccurate fixes are rejected.

If you regenerate the GeoJSON, these tests tell you whether a zone the app
relies on was renamed or lost.

---

## Testing without being on campus

Real GPS anywhere but Thirumalaisamudram reports "Off campus · ~N km from
SASTRA" (haversine to the campus outline's centre), and the status line
suggests the simulator. The map stays fully browsable. Nothing switches
automatically: open **🧪** and choose **Simulated**.

In simulated mode the real geolocation watch is stopped, the header shows an
orange **SIM** badge, and every fix comes from one of these:

| Tool | How | What it sends |
|---|---|---|
| **Place yourself** | Desktop: click the map. Phone: long-press (~500 ms, don't drag). | One fix, ±5 m. Goes through the normal 2-fix debounce, so place twice to switch zone. |
| **Teleport** | Pick a place in "Teleport to" (all zones but the campus outline, A–Z). | One ±5 m fix at a point inside the zone, then the camera flies there. The tracker is reset, so the header switches at once. |
| **Route replay** | Pick a route, a speed (1× / 5× / 20×), then ▶. ⏸ pauses, ■ stops. | One noisy fix per second of wall time, walking at 1.4 m/s × speed. The camera follows when you leave the view. |

Switching back to **Real GPS** stops any replay, resets the tracker and
restarts the geolocation watch.

**Built-in routes** (`ROUTES` in `sim.rs`; waypoints follow roads in
`campus.geojson`, stops are zone centroids with a short pause):

| Route | Expected confirmed zones, in order |
|---|---|
| Vinaya Hostel → SOC → KC → Library | Vinaya Hostel Block 2 → SOC → New Krishna Canteen (KC) → Saraswati Sadan - Central Library |
| Ahalya → Library → New Canopy | Ahalya → Central Library → New Canopy |
| KC → ASK 1 → Sandipani Sadan → Tennis Ground | KC → ASK 1 → Sandipani Sadan → Tennis Ground |
| Nattani Road (off campus) → Mega → TDC → SOC | off campus → Mega → TDC → SOC |

**Noise model** (deterministic; each route has a fixed seed, so a replay is
reproducible): a few metres of Gaussian jitter (σ 2.5 m per axis), accuracy
uniform 5–20 m, and a 5% chance of a bad fix 45 m off with ±60 m accuracy,
which the tracker rejects.

**Speed-ups** move simulated time faster but keep one fix per second. At 20×
that is ~28 m between fixes, so small buildings passed on the way can be
skipped (the tracker needs 2 fixes in a row). 1× and 5× are what the tests
cover.

**Tests** (`cargo test campus`): `sim.rs` checks interpolation distance and
timing, the fix count per tick, noise determinism per seed and its envelope,
that every teleport lands inside its zone, the off-campus distance, and that
every built-in route, replayed through the real `ZoneIndex` + `ZoneTracker`
with 20 seeds (and at 5×), confirms its expected zones in order.

To add a route, append to `ROUTES` with `wp(lat, lon)` / `stop(lat, lon,
pause_s)` points and its `expected` zone names; the tests pick it up.

---

## Updating the map data

1. Add or fix things in **`assets/map/campus-extra.geojson`**:
   - **New place / path:** a Feature with `id` starting `x-`, a `kind`, and
     usually `name`, `class` (and `walkway: true` for student routes).
   - **Fix an OSM feature:** `{"patch": "<osm id>", …}` with `geometry: null`;
     its properties are merged in (e.g. give an unnamed building a name).
     Give the patch a geometry to also redraw its outline (Southern Canopy,
     Gnyana Vihar).
   - **Low or floating structures:** `height` (metres) overrides
     `levels × 3.5` for an extrusion (the open auditorium's seating tiers,
     stage and columns); `kind: "roof"` with `base`/`height` draws a canopy
     floating over what it shelters (class `rib` solid, anything else a faint
     membrane).
   - **Hide an OSM feature:** `"replaces": ["<osm id>"]` on the feature that
     takes its place (e.g. a café drawn as a building replaces its OSM dot).

   Get coordinates from a satellite view (geojson.io with its satellite
   layer is easiest: draw, then copy the GeoJSON), pinned to OSM features you
   can see on both. Don't trace from Google Maps: its terms forbid copying
   geometry. Screenshots are fine for knowing *what* is where.
   Upstream fixes to OpenStreetMap are welcome too.
2. Regenerate:
   ```bash
   python3 tools/campus_geojson.py                  # downloads from the OSM API
   python3 tools/campus_geojson.py --input map.osm  # or from a saved .osm export
   ```
   The script stops with an error if a `patch`/`replaces` id no longer
   exists in OSM.
   It prints the feature counts per kind and the number of zones.
3. Run `cargo test campus`. If a test names a zone that changed (e.g. a
   renamed canteen), update the test **and** `DEMO_FRIENDS` in `view.rs`.
4. Rebuild. The file is embedded at compile time.

Classification rules (`classify` in the script): `building=*` → building;
`leisure`, `landuse`, `amenity` or `sport` on a closed way → area;
`highway=*` → road; named nodes → poi. Only *named* buildings and areas become
zones. Multipolygon relations are kept only when every outer member is a
closed way.

---

## Troubleshooting

| Symptom | Cause / fix |
|---|---|
| Map area stays blank or beige | MapLibre didn't load. The status line shows "MapLibre failed to load" after 15 s. Check the WebView console (desktop: right-click → Inspect). |
| "Location is not available in this WebView" | No `navigator.geolocation`. On Linux, WebKitGTK may need geoclue. |
| `GPS error 1: …` | Permission denied. Allow location for the app in Android settings. |
| `GPS error 3: …` | Timeout (30 s). Common indoors. Move near a window. |
| Header stuck on the old building | Expected for one fix: a switch needs 2 consecutive fixes. Fixes worse than ±50 m are ignored ("too inaccurate"). |
| Long-press does nothing | Only works in **Simulated** mode (🧪). Keep your finger still; moving more than ~10 px counts as a pan. |
| `SIM` badge showing | You're on simulated location. 🧪 → **Real GPS** to go back. |
| Labels missing | Below zoom 15.5, labels are hidden by design. Non-Latin names don't render (Latin glyphs only). |
| Laggy on a phone | Check that you're on a build from `ce920b4` or later (GPU labels, 2× DPR cap). |

---

## Limitations and next steps

- **Friends are fake.** A real version needs a presence backend that stores
  only `(user, zone id, time)`, plus opt-in and visibility controls.
- **Only polygons are zones.** POIs (shops, gates) are in the data but not
  matched. Holes in multipolygons are ignored.
- **No indoor or floor detection.** GPS can't tell floors apart.
- **Edge flicker.** Route replays show the confirmed zone flipping between a
  building and the campus outline (e.g. SOC → campus → SOC → campus → SOC)
  when the walk runs close to its edge: the snap distance follows each fix's accuracy, and
  leaving a zone is debounced no harder than entering one (no hysteresis).
- **The GPS watch runs only while the map is open.** There's no background
  tracking, by design.
- **Fonts cover Latin only.**
- **Not built for battery yet.** `enableHighAccuracy` stays on the whole time
  the map is open.

---

## Licences and attribution

- Map data © OpenStreetMap contributors, **ODbL 1.0**. The attribution is
  shown in the map's (compact) attribution control.
- Tree canopy: derived from Copernicus Sentinel-2 imagery ("contains modified
  Copernicus Sentinel data"), credited in the attribution string.
- Detected building footprints: Overture Maps Foundation (**ODbL**), derived
  from Google Open Buildings and Microsoft ML Building Footprints. Credited in
  the same attribution string.
- MapLibre GL JS: BSD-3-Clause (`assets/map/vendor/LICENSE.txt`).
- Noto Sans glyphs: SIL Open Font License 1.1
  (`assets/map/vendor/fonts/OFL.txt`).
