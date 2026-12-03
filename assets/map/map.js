// Campus map glue: runs inside the app WebView, talks to Rust over the Dioxus
// eval channel. MapLibre is loaded beforehand from the bundled UMD build.
//
// JS -> Rust:  {kind: "ready"} | {kind: "fix", lat, lon, accuracy, simulated} | {kind: "error", message}
// Rust -> JS:  window.opennetMap.highlight(zoneId) / .setFriends([...]) / .recenter() / .resetView() / .stop()
//               .setSource("gps" | "sim") / .simFix(lat, lon, accuracy, move)
window.opennetMap = (() => {
  const EMPTY = { type: "FeatureCollection", features: [] };
  const FONT = "Noto Sans Medium";
  let map = null;
  let watchId = null;
  let send = () => {};
  let friendMarkers = [];
  let centroids = {};
  let campusBounds = null;
  let me = null;
  let source = "gps"; // "gps": real geolocation watch; "sim": fixes come from simFix()

  // Average of the outer ring's vertices; good enough to anchor a friend marker.
  function centroid(geom) {
    const ring = geom.type === "Polygon" ? geom.coordinates[0] : geom.coordinates[0][0];
    const pts = ring.slice(0, -1);
    const s = pts.reduce((a, p) => [a[0] + p[0], a[1] + p[1]], [0, 0]);
    return [s[0] / pts.length, s[1] / pts.length];
  }

  // The map boundary (tools/data/map-boundary.geojson) when present, else the campus.
  function bounds(geo) {
    const b = [180, 90, -180, -90];
    const kind = geo.features.some((f) => f.properties.kind === "boundary") ? "boundary" : "campus";
    for (const f of geo.features) {
      if (f.properties.kind !== kind) continue;
      for (const [x, y] of f.geometry.coordinates[0]) {
        b[0] = Math.min(b[0], x); b[1] = Math.min(b[1], y);
        b[2] = Math.max(b[2], x); b[3] = Math.max(b[3], y);
      }
    }
    return [[b[0], b[1]], [b[2], b[3]]];
  }

  // Glyphs are embedded (no font server offline). Only the Latin range 0-255 is
  // bundled; any other range gets an empty, valid PBF.
  function registerGlyphs(glyphsB64) {
    if (window.__onmGlyphs) return;
    const bin = atob(glyphsB64);
    const bytes = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
    maplibregl.addProtocol("onm", async (params) => {
      const latin = params.url.endsWith("/0-255.pbf");
      return { data: latin ? bytes.buffer.slice(0) : new ArrayBuffer(0) };
    });
    window.__onmGlyphs = true;
  }

  // Pixel radius at zoom 22 for a circle of `metres`, so it scales with the map.
  // MapLibre uses 512 px tiles: metres/pixel = 40075016.686 * cos(lat) / (512 * 2^z).
  function metresAtZ22(metres, lat) {
    return metres / ((40075016.686 * Math.cos((lat * Math.PI) / 180)) / (512 * 2 ** 22));
  }

  function setMe(lat, lon, acc) {
    me = [lon, lat];
    const src = map && map.getSource("me");
    if (!src) return;
    src.setData({
      type: "Feature",
      properties: { acc_px: metresAtZ22(acc, lat) },
      geometry: { type: "Point", coordinates: [lon, lat] },
    });
  }

  // ---- Look --------------------------------------------------------------
  // Area textures are small canvases generated here (no image files to ship).
  // MapLibre asks for each one on first use via "styleimagemissing".
  const PATTERNS = {
    "p-grass": { bg: "#cfe6b3", draw: (g) => { g.strokeStyle = "#b2d48f"; g.lineWidth = 1.2;
      for (const [x, y] of [[4, 6], [14, 20], [24, 9], [8, 26], [22, 28]]) {
        g.beginPath(); g.moveTo(x, y + 3); g.lineTo(x + 1.5, y); g.moveTo(x + 3, y + 3); g.lineTo(x + 2, y - 0.5); g.stroke(); } } },
    // Canopy seen from above: overlapping crowns, each shaded dark bottom-right, lit top-left.
    "p-trees": { bg: "#8fc06e", draw: (g) => {
      for (const [x, y, r] of [[7, 7, 7], [23, 5, 6], [16, 18, 7.5], [3, 25, 6], [28, 24, 6.5], [-4, 7, 7], [16, -3, 5], [16, 34, 5]]) {
        g.fillStyle = "#79ad5a"; g.beginPath(); g.arc(x + 1, y + 1.2, r, 0, 7); g.fill();
        g.fillStyle = "#97c776"; g.beginPath(); g.arc(x, y, r - 0.8, 0, 7); g.fill();
        g.fillStyle = "#b0d791"; g.beginPath(); g.arc(x - r * 0.3, y - r * 0.3, r * 0.42, 0, 7); g.fill();
      } } },
    "p-pitch": { bg: "#a7d68f", draw: (g) => { g.fillStyle = "#99cc80"; g.fillRect(0, 0, 16, 32); } },
    "p-water": { bg: "#a9d5f1", draw: (g) => { g.strokeStyle = "#8ec5ea"; g.lineWidth = 1.2;
      for (const y of [8, 24]) { g.beginPath(); g.moveTo(2, y);
        g.bezierCurveTo(8, y - 3, 10, y + 3, 16, y); g.bezierCurveTo(22, y - 3, 24, y + 3, 30, y); g.stroke(); } } },
    "p-farm": { bg: "#ece2bd", draw: (g) => { g.strokeStyle = "#dccd96"; g.lineWidth = 2;
      for (let i = -32; i < 32; i += 8) { g.beginPath(); g.moveTo(i, 32); g.lineTo(i + 32, 0); g.stroke(); } } },
    "p-parking": { bg: "#e4e6ea", draw: (g) => { g.strokeStyle = "#d3d6dc"; g.lineWidth = 1;
      for (let i = -32; i < 32; i += 6) { g.beginPath(); g.moveTo(i, 0); g.lineTo(i + 32, 32); g.stroke(); } } },
    "p-construction": { bg: "#efe3cf", draw: (g) => { g.strokeStyle = "#e0a458"; g.lineWidth = 3;
      for (let i = -32; i < 32; i += 10) { g.beginPath(); g.moveTo(i, 32); g.lineTo(i + 32, 0); g.stroke(); } } },
    "p-bare": { bg: "#eadfc8", draw: (g) => { g.fillStyle = "#d9cba9";
      for (const [x, y] of [[5, 5], [19, 11], [11, 21], [27, 25], [3, 29]]) g.fillRect(x, y, 2, 2); } },
  };

  function addPattern(m, id) {
    const p = PATTERNS[id];
    if (!p || m.hasImage(id)) return;
    const c = document.createElement("canvas");
    c.width = c.height = 64; // 32 css px at pixelRatio 2
    const g = c.getContext("2d");
    g.scale(2, 2);
    g.fillStyle = p.bg; g.fillRect(0, 0, 32, 32);
    p.draw(g);
    m.addImage(id, g.getImageData(0, 0, 64, 64), { pixelRatio: 2 });
  }

  const COURT = ["tennis", "basketball", "volleyball", "badminton", "table_tennis"];
  const BUILDING_COLOR = ["match", ["get", "class"],
    "academic", "#b9c3da", "hostel", "#dccbb0", "food", "#f4bd8a", "shop", "#e7cdb4", "#cfd6df"];
  const POI_COLOR = ["match", ["get", "class"],
    "food", "#ea580c", "money", "#16a34a", "gate", "#334155", "stay", "#7c3aed",
    "worship", "#b45309", "#64748b"];
  const roadIs = (...c) => ["all", ["==", ["get", "kind"], "road"], ["in", ["get", "class"], ["literal", c]]];
  const zw = (a, b) => ["interpolate", ["exponential", 1.6], ["zoom"], 15, a, 19, b];
  // Widths in real metres: MapLibre's line-width is pixels, and a pixel is
  // MPP15 m at zoom 15 here (lat 10.73, 512-px tiles), halving per zoom level.
  const MPP15 = 2.347;
  const ROAD_M = { major: 12, minor: 6, track: 4, path: 2.5, bridge: 3.5 };
  const px = (m, z, minPx) => Math.max(minPx, (m / MPP15) * 2 ** (z - 15));
  // Per-class metre width; zoom stays the outermost expression (MapLibre rule).
  const metresBy = (extra = 0, minPx = 0.8) => {
    const at = (z) => ["match", ["get", "class"],
      ...Object.entries(ROAD_M).flatMap(([c, m]) => [c, px(m + extra, z, minPx)]), px(5 + extra, z, minPx)];
    return ["interpolate", ["exponential", 2], ["zoom"], 15, at(15), 22, at(22)];
  };
  const ROAD_SORT = ["match", ["get", "class"], "major", 3, "minor", 2, "track", 1, 0];

  // One tree crown, drawn once and placed by the "trees" layer (top view: shadow, crown, highlight).
  function addTreeIcon(m) {
    if (m.hasImage("tree")) return;
    const c = document.createElement("canvas"); c.width = c.height = 64;
    const g = c.getContext("2d");
    g.fillStyle = "rgba(40,70,30,0.28)"; g.beginPath(); g.ellipse(35, 37, 26, 24, 0, 0, 7); g.fill();
    g.fillStyle = "#5f9a43"; g.beginPath(); g.arc(31, 31, 26, 0, 7); g.fill();
    g.fillStyle = "#79b45a"; g.beginPath(); g.arc(28, 28, 21, 0, 7); g.fill();
    g.fillStyle = "#9bcf78"; g.beginPath(); g.arc(22, 21, 10, 0, 7); g.fill();
    m.addImage("tree", g.getImageData(0, 0, 64, 64), { pixelRatio: 2 });
  }

  function insideRing(x, y, ring) {
    let hit = false;
    for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
      const [xi, yi] = ring[i], [xj, yj] = ring[j];
      if ((yi > y) !== (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) hit = !hit;
    }
    return hit;
  }

  // Individual trees scattered (deterministically) inside the canopy areas,
  // about one per 10 m, so close-up views show trees rather than a flat fill.
  function treePoints(geo) {
    const out = [];
    const edge = geo.features.find((f) => f.properties.kind === "boundary");
    // No trees on buildings or on open ground (pitches, yards, parking, sites).
    const OPEN = ["pitch", "sports", "bare", "parking", "construction", "water", "paved", "farm"];
    const blockers = geo.features
      .filter((f) => f.geometry.type === "Polygon" &&
        (f.properties.kind === "building" || (f.properties.kind === "area" && OPEN.includes(f.properties.class))))
      .map((f) => {
        const r = f.geometry.coordinates[0];
        return [r, Math.min(...r.map((c) => c[0])), Math.min(...r.map((c) => c[1])),
                Math.max(...r.map((c) => c[0])), Math.max(...r.map((c) => c[1]))];
      });
    const blocked = (x, y) => blockers.some(([r, x0, y0, x1, y1]) =>
      x >= x0 && x <= x1 && y >= y0 && y <= y1 && insideRing(x, y, r));
    const shown = (x, y) => (!edge || insideRing(x, y, edge.geometry.coordinates[0])) && !blocked(x, y);
    const dLat = 10 / 110574, dLon = 10 / (111320 * Math.cos((10.73 * Math.PI) / 180));
    const rnd = (a, b) => { const v = Math.sin(a * 12.9898 + b * 78.233) * 43758.5453; return v - Math.floor(v); };
    for (const f of geo.features) {
      const p = f.properties;
      if (p.kind !== "area" || p.class !== "trees") continue;
      const polys = f.geometry.type === "Polygon" ? [f.geometry.coordinates] : f.geometry.coordinates;
      for (const poly of polys) {
        let x0 = 180, y0 = 90, x1 = -180, y1 = -90;
        for (const [x, y] of poly[0]) { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y); }
        for (let i = Math.floor(y0 / dLat); i * dLat <= y1; i++) {
          for (let j = Math.floor(x0 / dLon); j * dLon <= x1; j++) {
            const y = (i + 0.15 + rnd(i, j) * 0.7) * dLat, x = (j + 0.15 + rnd(j, i) * 0.7) * dLon;
            if (insideRing(x, y, poly[0]) && !poly.slice(1).some((h) => insideRing(x, y, h)) && shown(x, y)) {
              out.push({ type: "Feature", properties: { s: 0.75 + rnd(i + 7, j) * 0.5 },
                         geometry: { type: "Point", coordinates: [x, y] } });
            }
          }
        }
      }
    }
    return { type: "FeatureCollection", features: out };
  }

  // One label point per named place (area centroid of its largest ring). Labelling
  // the polygons directly repeats big ones (football ground) across tile edges.
  function labelPoints(geo) {
    const ringCentroid = (r) => {
      let a = 0, x = 0, y = 0;
      for (let i = 0; i < r.length - 1; i++) {
        const k = r[i][0] * r[i + 1][1] - r[i + 1][0] * r[i][1];
        a += k; x += (r[i][0] + r[i + 1][0]) * k; y += (r[i][1] + r[i + 1][1]) * k;
      }
      return a ? [[x / (3 * a), y / (3 * a)], Math.abs(a)] : [r[0], 0];
    };
    const out = [];
    for (const f of geo.features) {
      const p = f.properties, g = f.geometry;
      if (!p.name || p.kind === "campus" || p.kind === "road" || !(p.zone || p.kind === "poi")) continue;
      let at;
      if (g.type === "Point") at = g.coordinates;
      else {
        const rings = g.type === "Polygon" ? [g.coordinates[0]] : g.coordinates.map((q) => q[0]);
        const [c] = rings.map(ringCentroid).sort((u, v) => v[1] - u[1])[0];
        // concave shapes: fall back to the vertex average if the centroid lands outside
        at = rings.some((r) => insideRing(c[0], c[1], r)) ? c : centroid(g);
      }
      out.push({ type: "Feature", properties: p, geometry: { type: "Point", coordinates: at } });
    }
    return { type: "FeatureCollection", features: out };
  }

  // Everything outside the map boundary is painted over with the background:
  // a world-sized polygon with the boundary as its hole.
  function outsideMask(geo) {
    const edge = geo.features.find((f) => f.properties.kind === "boundary");
    if (!edge) return EMPTY;
    const world = [[-180, -85], [180, -85], [180, 85], [-180, 85], [-180, -85]];
    return { type: "Feature", properties: {},
             geometry: { type: "Polygon", coordinates: [world, edge.geometry.coordinates[0]] } };
  }

  function style(geo) {
    const area = (cls) => ["all", ["==", ["get", "kind"], "area"], ["==", ["get", "class"], cls]];
    const court = ["all", area("pitch"), ["in", ["get", "sport"], ["literal", COURT]]];
    return {
      version: 8,
      glyphs: "onm://fonts/{fontstack}/{range}.pbf",
      sources: {
        campus: { type: "geojson", data: geo, attribution: geo.attribution },
        me: { type: "geojson", data: EMPTY },
        trees: { type: "geojson", data: treePoints(geo) },
        labels: { type: "geojson", data: labelPoints(geo) },
        outside: { type: "geojson", data: outsideMask(geo) },
      },
      layers: [
        { id: "bg", type: "background", paint: { "background-color": "#f1efe8" } },
        { id: "campus", type: "fill", source: "campus", filter: ["==", ["get", "kind"], "campus"],
          paint: { "fill-color": "#e6eedb" } },
        { id: "campus-edge", type: "line", source: "campus", filter: ["==", ["get", "kind"], "campus"],
          paint: { "line-color": "#8fae6e", "line-width": 1.5, "line-dasharray": [3, 2] } },
        // Areas: textured by class; courts get a flat clay colour and a white edge.
        { id: "area-other", type: "fill", source: "campus",
          filter: ["all", ["==", ["get", "kind"], "area"], ["!", ["in", ["get", "class"],
            ["literal", ["park", "trees", "pitch", "water", "farm", "parking", "bare", "construction", "paved"]]]]],
          paint: { "fill-color": "#dfe7d2", "fill-outline-color": "#c5d1b4" } },
        // Canopy casts a soft shadow down-right, so tree cover reads as raised.
        { id: "area-trees-shadow", type: "fill", source: "campus", filter: area("trees"),
          paint: { "fill-color": "#5d8a45", "fill-opacity": 0.35, "fill-translate": [2, 3] } },
        ...[["park", "p-grass"], ["trees", "p-trees"], ["farm", "p-farm"], ["parking", "p-parking"],
            ["bare", "p-bare"], ["water", "p-water"], ["construction", "p-construction"]].map(([cls, img]) => (
          { id: `area-${cls}`, type: "fill", source: "campus", filter: area(cls), paint: { "fill-pattern": img } })),
        // Cement/concrete aprons (hostel courtyards): flat pale grey with a thin edge.
        { id: "area-paved", type: "fill", source: "campus", filter: area("paved"),
          paint: { "fill-color": "#e4e2dd", "fill-outline-color": "#cfccc4" } },
        { id: "area-pitch", type: "fill", source: "campus", filter: ["all", area("pitch"), ["!", court]],
          paint: { "fill-pattern": "p-pitch" } },
        { id: "area-court", type: "fill", source: "campus", filter: court,
          paint: { "fill-color": ["match", ["get", "sport"], "tennis", "#c9714f", "#d48a5e"] } },
        { id: "area-pitch-edge", type: "line", source: "campus", filter: area("pitch"),
          paint: { "line-color": "rgba(255,255,255,0.85)", "line-width": zw(0.5, 2) } },
        { id: "area-sports-edge", type: "line", source: "campus", filter: area("sports"),
          paint: { "line-color": "#9ab67c", "line-width": 1 } },
        // Roads and paths at their real width (ROAD_M): a casing under a clean fill.
        // Footpaths are pale paving, tracks packed earth. Student walkways glow amber.
        { id: "walkway-glow", type: "line", source: "campus", filter: ["==", ["get", "walkway"], true],
          layout: { "line-cap": "round", "line-join": "round" },
          paint: { "line-color": "#fbbf24", "line-opacity": 0.45, "line-width": metresBy(5, 3), "line-blur": 2 } },
        { id: "road-case", type: "line", source: "campus", filter: roadIs("major", "minor", "track", "path"),
          layout: { "line-cap": "round", "line-join": "round", "line-sort-key": ROAD_SORT },
          paint: { "line-color": ["match", ["get", "class"], "major", "#d6a24c", "track", "#d2bd99", "path", "#d5c9b3", "#cdd2d9"],
                   "line-width": metresBy(1.6, 1.6) } },
        { id: "road", type: "line", source: "campus", filter: roadIs("major", "minor", "track", "path"),
          layout: { "line-cap": "round", "line-join": "round", "line-sort-key": ROAD_SORT },
          paint: { "line-color": ["match", ["get", "class"], "major", "#ffdb94", "track", "#efe3cb", "path", "#f8f3ea", "#ffffff"],
                   "line-width": metresBy(0, 0.8) } },
        { id: "bridge-case", type: "line", source: "campus", filter: roadIs("bridge"),
          layout: { "line-cap": "round" },
          paint: { "line-color": "#1d4ed8", "line-width": metresBy(1.6, 2.5) } },
        { id: "bridge", type: "line", source: "campus", filter: roadIs("bridge"),
          layout: { "line-cap": "round" },
          paint: { "line-color": "#93c5fd", "line-width": metresBy(0, 1.5) } },
        // Blank out everything beyond the map boundary (areas and roads that cross it).
        { id: "outside", type: "fill", source: "outside", paint: { "fill-color": "#f1efe8" } },
        { id: "outside-edge", type: "line", source: "outside",
          paint: { "line-color": "#c9c3b4", "line-width": 1.5 } },
        // Individual trees inside canopy areas, from zoom 16.5. Size follows the
        // map (a ~7 m crown) with some variety per tree (property s).
        { id: "trees", type: "symbol", source: "trees", minzoom: 16.5,
          layout: {
            "icon-image": "tree", "icon-allow-overlap": true, "icon-ignore-placement": true,
            "icon-rotation-alignment": "map", "icon-pitch-alignment": "map",
            "icon-size": ["interpolate", ["exponential", 2], ["zoom"],
              16.5, ["*", ["get", "s"], 0.3], 20, ["*", ["get", "s"], 2.6]],
          },
          paint: { "icon-opacity": ["interpolate", ["linear"], ["zoom"], 16.5, 0, 17.2, 1] } },
        // Buildings: coloured by use, extruded by levels.
        { id: "buildings", type: "fill-extrusion", source: "campus",
          filter: ["==", ["get", "kind"], "building"],
          paint: {
            "fill-extrusion-color": BUILDING_COLOR,
            "fill-extrusion-height": ["*", ["get", "levels"], 3.5],
            "fill-extrusion-opacity": 0.92,
            "fill-extrusion-vertical-gradient": true,
          } },
        { id: "highlight", type: "fill-extrusion", source: "campus",
          filter: ["==", ["get", "id"], ""],
          paint: {
            "fill-extrusion-color": "#2563eb",
            "fill-extrusion-height": ["*", ["coalesce", ["get", "levels"], 0.3], 3.6],
            "fill-extrusion-opacity": 0.85,
          } },
        { id: "me-acc", type: "circle", source: "me",
          paint: {
            "circle-color": "#3b82f6", "circle-opacity": 0.15,
            "circle-radius": ["interpolate", ["exponential", 2], ["zoom"], 0, 0, 22, ["get", "acc_px"]],
            "circle-pitch-alignment": "map",
          } },
        { id: "me", type: "circle", source: "me",
          paint: { "circle-color": "#2563eb", "circle-radius": 7,
                   "circle-stroke-color": "#fff", "circle-stroke-width": 2 } },
        // Points: food, money, gates, stays. Coloured dots with white rings.
        { id: "poi", type: "circle", source: "campus", minzoom: 15,
          filter: ["==", ["get", "kind"], "poi"],
          paint: { "circle-color": POI_COLOR, "circle-radius": zw(3, 7),
                   "circle-stroke-color": "#fff", "circle-stroke-width": 1.5 } },
        { id: "road-labels", type: "symbol", source: "campus", minzoom: 16,
          filter: ["all", ["==", ["get", "kind"], "road"], ["!=", ["get", "name"], ""]],
          layout: { "symbol-placement": "line", "text-field": ["get", "name"], "text-font": [FONT],
                    "text-size": 11 },
          paint: { "text-color": "#57534e", "text-halo-color": "#fff", "text-halo-width": 1.2 } },
        // GPU-rendered labels with collision detection: overlapping names are
        // dropped instead of piling up. Food wins, then buildings, then areas.
        { id: "labels", type: "symbol", source: "labels", minzoom: 15.5,
          layout: {
            "text-field": ["get", "name"],
            "text-font": [FONT],
            "text-size": ["interpolate", ["linear"], ["zoom"], 15.5, 10, 18, 13, 20, 15],
            "text-max-width": 8,
            "text-padding": 4,
            "text-variable-anchor": ["center", "top", "bottom", "left", "right"],
            "text-radial-offset": ["case", ["==", ["get", "kind"], "poi"], 0.8, 0],
            // Lower wins: places marked important in campus-extra, then food
            // buildings, other buildings, food pins, areas, other pins.
            "symbol-sort-key": ["case", ["to-boolean", ["get", "important"]], -1,
              ["==", ["get", "kind"], "building"], ["match", ["get", "class"], "food", 0, 1],
              ["==", ["get", "kind"], "poi"], ["match", ["get", "class"], "food", 2, 4],
              3],
          },
          paint: {
            "text-color": ["match", ["get", "class"], "food", "#9a3412", "#1e293b"],
            "text-halo-color": "rgba(255,255,255,0.92)", "text-halo-width": 1.5,
          } },
      ],
    };
  }

  function startGps() {
    if (!navigator.geolocation) {
      send({ kind: "error", message: "Location is not available in this WebView" });
      return;
    }
    watchId = navigator.geolocation.watchPosition(
      (p) => {
        setMe(p.coords.latitude, p.coords.longitude, p.coords.accuracy);
        send({ kind: "fix", lat: p.coords.latitude, lon: p.coords.longitude,
               accuracy: p.coords.accuracy, simulated: false });
      },
      (e) => send({ kind: "error", message: `GPS error ${e.code}: ${e.message}` }),
      { enableHighAccuracy: true, maximumAge: 5000, timeout: 30000 },
    );
  }

  // opts: {glyphs: base64 PBF, simulateTaps: bool}
  async function start(dioxus, geo, opts) {
    send = (m) => dioxus.send(m);
    // Wait for our container and for the separately-evaluated MapLibre bundle.
    const deadline = Date.now() + 15000;
    while (!(document.getElementById("campus-map") && window.maplibregl)) {
      if (Date.now() > deadline) {
        send({ kind: "error", message: "MapLibre failed to load" });
        return;
      }
      await new Promise((r) => setTimeout(r, 30));
    }
    registerGlyphs(opts.glyphs);
    centroids = {};
    for (const f of geo.features) {
      if (f.properties.zone && f.properties.kind !== "campus") centroids[f.properties.id] = centroid(f.geometry);
    }
    campusBounds = bounds(geo);
    const b = campusBounds;
    const container = document.getElementById("campus-map");
    map = new maplibregl.Map({
      container,
      style: style(geo),
      bounds: b,
      fitBoundsOptions: { padding: 16 },
      // Keep the camera on the campus: a little slack past the boundary, no further.
      maxBounds: [[b[0][0] - 0.004, b[0][1] - 0.004], [b[1][0] + 0.004, b[1][1] + 0.004]],
      minZoom: 14,
      pitch: 40,
      maxPitch: 65,
      // Phones report DPR 3+; rendering at 2x looks the same and is far cheaper.
      pixelRatio: Math.min(window.devicePixelRatio || 1, 2),
      attributionControl: { compact: true },
    });
    map.on("styleimagemissing", (e) => (e.id === "tree" ? addTreeIcon(map) : addPattern(map, e.id)));
    map.addControl(new maplibregl.NavigationControl({ visualizePitch: true }), "top-right");
    map.on("error", (e) => send({ kind: "error", message: String(e.error && e.error.message) }));
    map.on("load", () => {
      send({ kind: "ready" });
      if (source === "gps") startGps();
    });
    // The container can be laid out after the map is created; keep the canvas in sync.
    new ResizeObserver(() => map && map.resize()).observe(container);
    installPlacement(opts.simulateTaps);
    // Keep the eval channel open for as long as the map lives.
    await new Promise(() => {});
  }

  // --- Location simulator (see docs/campus-map.md, "Testing without being on campus") ---

  // "sim" stops the real GPS watch so only simulated fixes reach Rust; "gps" restarts it.
  function setSource(s) {
    source = s === "sim" ? "sim" : "gps";
    if (source === "sim" && watchId !== null) {
      navigator.geolocation.clearWatch(watchId);
      watchId = null;
    } else if (source === "gps" && watchId === null && map && map.loaded()) {
      startGps();
    }
  }

  // A simulated fix: draw it, move the camera ("fly" | "follow" | "none"), report it to Rust.
  function simFix(lat, lon, acc, move) {
    setMe(lat, lon, acc);
    if (map && move === "fly") {
      map.flyTo({ center: [lon, lat], zoom: Math.max(map.getZoom(), 18), duration: 900 });
    } else if (map && move === "follow" && !map.getBounds().contains([lon, lat])) {
      map.easeTo({ center: [lon, lat], duration: 600 });
    }
    send({ kind: "fix", lat, lon, accuracy: acc, simulated: true });
  }

  // In simulated mode you place yourself on the map: click on desktop, long-press
  // (~500 ms without dragging) on touch screens, so a normal tap still pans.
  function installPlacement(clickToPlace) {
    const place = (ll) => {
      if (source !== "sim") return;
      if (navigator.vibrate) navigator.vibrate(15);
      simFix(ll.lat, ll.lng, 5, "none");
    };
    if (clickToPlace) map.on("click", (e) => place(e.lngLat));
    let timer = null;
    let origin = null;
    const cancel = () => { clearTimeout(timer); timer = null; };
    map.on("touchstart", (e) => {
      cancel();
      if (source !== "sim" || e.points.length !== 1) return;
      origin = e.point;
      const ll = e.lngLat;
      timer = setTimeout(() => { timer = null; place(ll); }, 500);
    });
    map.on("touchmove", (e) => {
      if (timer && (e.points.length !== 1 || Math.hypot(e.point.x - origin.x, e.point.y - origin.y) > 10)) cancel();
    });
    map.on("touchend", cancel);
    map.on("touchcancel", cancel);
  }

  function highlight(id) {
    if (map && map.getLayer("highlight")) map.setFilter("highlight", ["==", ["get", "id"], id || ""]);
  }

  function recenter() {
    if (map && me) map.easeTo({ center: me, zoom: Math.max(map.getZoom(), 17.5), duration: 600 });
  }

  function resetView() {
    if (map && campusBounds) map.fitBounds(campusBounds, { padding: 16, pitch: 40, bearing: 0, duration: 600 });
  }

  // friends: [{name, zone}] where zone is a zone id from campus.geojson.
  function setFriends(friends) {
    for (const m of friendMarkers) m.remove();
    friendMarkers = [];
    if (!map) return;
    const perZone = {};
    for (const f of friends) {
      const c = centroids[f.zone];
      if (!c) continue;
      const n = (perZone[f.zone] = (perZone[f.zone] || 0) + 1) - 1;
      const el = document.createElement("div");
      el.className = "onm-friend";
      el.textContent = f.name.split(/\s+/).map((w) => w[0]).join("").slice(0, 2).toUpperCase();
      el.title = f.name;
      friendMarkers.push(
        new maplibregl.Marker({ element: el, offset: [n * 22 - 10, -18] }).setLngLat(c).addTo(map),
      );
    }
  }

  function stop() {
    if (watchId !== null) navigator.geolocation.clearWatch(watchId);
    watchId = null;
    if (map) map.remove();
    map = null;
    friendMarkers = [];
    send = () => {};
  }

  return { start, highlight, setFriends, recenter, resetView, stop, setSource, simFix };
})();
