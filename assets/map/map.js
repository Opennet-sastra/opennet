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

  function bounds(geo) {
    const b = [180, 90, -180, -90];
    for (const f of geo.features) {
      if (f.properties.kind !== "campus") continue;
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

  function style(geo) {
    const isZoneLabel = ["all", ["get", "zone"], ["!=", ["get", "kind"], "campus"], ["!=", ["get", "name"], ""]];
    return {
      version: 8,
      glyphs: "onm://fonts/{fontstack}/{range}.pbf",
      sources: {
        campus: { type: "geojson", data: geo, attribution: geo.attribution },
        me: { type: "geojson", data: EMPTY },
      },
      layers: [
        { id: "bg", type: "background", paint: { "background-color": "#eef2e6" } },
        { id: "campus", type: "fill", source: "campus", filter: ["==", ["get", "kind"], "campus"],
          paint: { "fill-color": "#dfe9d0", "fill-outline-color": "#7c9a5c" } },
        { id: "areas", type: "fill", source: "campus", filter: ["==", ["get", "kind"], "area"],
          paint: { "fill-color": "#b9d89a", "fill-opacity": 0.8 } },
        { id: "roads", type: "line", source: "campus", filter: ["==", ["get", "kind"], "road"],
          layout: { "line-cap": "round", "line-join": "round" },
          paint: { "line-color": "#ffffff", "line-width": ["interpolate", ["linear"], ["zoom"], 15, 1, 19, 8] } },
        { id: "buildings", type: "fill-extrusion", source: "campus",
          filter: ["==", ["get", "kind"], "building"],
          paint: {
            "fill-extrusion-color": ["case", ["get", "zone"], "#94a3b8", "#cbd5e1"],
            "fill-extrusion-height": ["*", ["get", "levels"], 3.5],
            "fill-extrusion-opacity": 0.9,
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
        // GPU-rendered labels with collision detection: overlapping names are
        // dropped instead of piling up.
        { id: "labels", type: "symbol", source: "campus", minzoom: 15.5, filter: isZoneLabel,
          layout: {
            "text-field": ["get", "name"],
            "text-font": [FONT],
            "text-size": ["interpolate", ["linear"], ["zoom"], 15.5, 10, 18, 13, 20, 15],
            "text-max-width": 8,
            "text-padding": 4,
            "symbol-sort-key": ["case", ["==", ["get", "kind"], "building"], 0, 1],
          },
          paint: { "text-color": "#1e293b", "text-halo-color": "rgba(255,255,255,0.9)", "text-halo-width": 1.5 } },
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
      maxBounds: [[b[0][0] - 0.01, b[0][1] - 0.01], [b[1][0] + 0.01, b[1][1] + 0.01]],
      pitch: 40,
      maxPitch: 65,
      // Phones report DPR 3+; rendering at 2x looks the same and is far cheaper.
      pixelRatio: Math.min(window.devicePixelRatio || 1, 2),
      attributionControl: { compact: true },
    });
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
