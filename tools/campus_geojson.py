#!/usr/bin/env python3
"""Build assets/map/campus.geojson from OpenStreetMap data.

Usage:
    python3 tools/campus_geojson.py                 # download the campus area from the OSM API
    python3 tools/campus_geojson.py --input a.osm   # use an already-downloaded .osm file

Every feature gets these properties:
    id     stable id, "w<way id>" / "r<relation id>" / "n<node id>"
    name   display name (may be empty for unnamed buildings)
    kind   campus | building | area | road | poi
    zone   true when the feature is a place a phone can be "in"
    levels building levels (buildings only, default 2), used for 2.5D extrusion
    class  finer type used for styling (see CLASS RULES below), e.g. path, water, pitch, food
    sport  pitches only: the OSM sport tag (cricket, tennis, ...)

Then assets/map/campus-extra.geojson (hand-curated, our own data) is merged on
top. OSM is thin for this campus, so the extra layer always wins:
    properties.patch = "<id>"     merge these properties into that OSM feature (and, when
                                  the entry has a geometry, replace the outline with it)
    properties.replaces = [ids]   drop those OSM features (e.g. a POI now drawn as a building)
    anything else                 a new feature (ids start with "x-")

Finally, building footprints detected from satellite imagery (tools/data/
overture-buildings.geojson, see tools/fetch_overture_buildings.py) fill in the
buildings that neither layer has: unnamed, class "other", ids "o-<overture id>"
(stable across rebuilds, so campus-extra can patch them too). One is skipped
when it overlaps an existing building or is under MIN_DETECTED_M2.

Tree canopy (tools/data/tree-canopy.geojson, see tools/tree_canopy.py) is added
as areas of class "trees" (ids "t-<n>", never zones), drawn with a crown texture
and individual tree icons.

Order: OSM -> new campus-extra features -> detected footprints -> tree canopy -> campus-extra
patches/replaces (which may target OSM, "x-" or "o-" features) -> clip to
tools/data/map-boundary.geojson (the area the user wants shown, smoothed: see
smooth_ring; the app blanks everything outside it).

Optional extra properties used by the renderer: height / base (metres, override
levels * 3.5 for low structures like seating tiers); kind "roof" for see-through
canopies drawn floating at base..height.

Map data (c) OpenStreetMap contributors, ODbL 1.0.
"""

import argparse
import json
import math
import sys
import urllib.request
import xml.etree.ElementTree as ET
from pathlib import Path

# Main campus (Thirumalaisamudram) plus the hostels and shops around it.
BBOX = (79.010, 10.722, 79.030, 10.738)  # min lon, min lat, max lon, max lat
CAMPUS_WAY = "133144257"
OUT = Path(__file__).resolve().parent.parent / "assets" / "map" / "campus.geojson"
AREA_TAGS = ("leisure", "landuse", "amenity", "sport", "natural", "water")
EXTRA = OUT.with_name("campus-extra.geojson")
DETECTED = Path(__file__).resolve().parent / "data" / "overture-buildings.geojson"
TREES = Path(__file__).resolve().parent / "data" / "tree-canopy.geojson"
BOUNDARY = Path(__file__).resolve().parent / "data" / "map-boundary.geojson"
MIN_DETECTED_M2 = 20
ROUND = 6  # ~0.1 m


def fetch(bbox):
    url = "https://api.openstreetmap.org/api/0.6/map?bbox=" + ",".join(map(str, bbox))
    req = urllib.request.Request(url, headers={"User-Agent": "opennet-campus-map/0.1"})
    with urllib.request.urlopen(req, timeout=120) as r:
        return r.read()


def tags_of(el):
    return {t.get("k"): t.get("v") for t in el.findall("tag")}


def ring_coords(way, nodes):
    pts = [nodes[nd.get("ref")] for nd in way.findall("nd") if nd.get("ref") in nodes]
    return [[round(lon, ROUND), round(lat, ROUND)] for lat, lon in pts]


def classify(tags, closed):
    if "highway" in tags and not closed:
        return "road"
    if "building" in tags:
        return "building"
    if closed and (tags.get("name") or any(k in tags for k in AREA_TAGS)):
        return "area"
    if "highway" in tags:
        return "road"
    return None


MAJOR = {"motorway", "trunk", "trunk_link", "primary", "primary_link", "secondary",
         "secondary_link", "tertiary", "tertiary_link"}
PATHS = {"footway", "pedestrian", "path", "steps", "cycleway", "corridor"}
FOOD = {"restaurant", "cafe", "fast_food", "food_court", "canteen", "ice_cream"}


def class_of(kind, tags):
    """CLASS RULES: a styling class per kind; unknown -> "other"."""
    if kind == "road":
        h = tags.get("highway", "")
        if tags.get("bridge") == "yes" and h in PATHS:
            return "bridge"
        if h in MAJOR:
            return "major"
        if h in PATHS:
            return "path"
        if h == "track" or tags.get("surface") in ("dirt", "unpaved", "sand", "dirt/sand", "ground"):
            return "track"
        return "minor"
    if kind == "area":
        lei, lu, nat = tags.get("leisure"), tags.get("landuse"), tags.get("natural")
        if nat == "water" or "water" in tags or lu in ("reservoir", "basin"):
            return "water"
        if lei == "pitch":
            return "pitch"
        if lei in ("sports_centre", "stadium", "track"):
            return "sports"
        if lei in ("park", "garden") or lu in ("grass", "meadow", "village_green", "recreation_ground"):
            return "park"
        if nat in ("wood", "scrub", "tree_row") or lu in ("forest", "orchard"):
            return "trees"
        if lu in ("farmland", "farmyard"):
            return "farm"
        if tags.get("amenity") in ("parking", "motorcycle_parking", "bicycle_parking"):
            return "parking"
        if nat in ("sand", "bare_rock") or lu in ("construction", "brownfield"):
            return "bare"
        return "other"
    if kind == "building":
        b, a = tags.get("building", ""), tags.get("amenity", "")
        if a in FOOD:
            return "food"
        if b in ("hostel", "dormitory", "residential", "apartments", "house"):
            return "hostel"
        if b in ("college", "university", "school") or a in ("university", "college", "library"):
            return "academic"
        if b in ("commercial", "retail", "kiosk", "shop"):
            return "shop"
        return "other"
    if kind == "poi":
        a = tags.get("amenity", "")
        if a in FOOD or tags.get("shop") in ("bakery", "convenience", "supermarket"):
            return "food"
        if a in ("atm", "bank"):
            return "money"
        if tags.get("barrier") == "gate" or "entrance" in tags:
            return "gate"
        if a == "place_of_worship":
            return "worship"
        if tags.get("tourism") in ("hostel", "hotel", "guest_house"):
            return "stay"
        return "other"
    return "other"


def levels(tags):
    try:
        return max(1, int(float(tags.get("building:levels", "2"))))
    except ValueError:
        return 2


def build(xml_bytes):
    root = ET.fromstring(xml_bytes)
    nodes = {n.get("id"): (float(n.get("lat")), float(n.get("lon"))) for n in root.iter("node")}
    ways = {w.get("id"): w for w in root.iter("way")}
    features = []

    def add(fid, geom, tags, kind):
        name = tags.get("name", "").strip()
        props = {"id": fid, "name": name, "kind": kind,
                 "zone": kind == "campus" or (kind in ("building", "area") and bool(name))}
        if kind != "campus":
            props["class"] = class_of(kind, tags)
        if kind == "building":
            props["levels"] = levels(tags)
        if tags.get("leisure") == "pitch" and tags.get("sport"):
            props["sport"] = tags["sport"]
        features.append({"type": "Feature", "properties": props, "geometry": geom})

    for wid, w in ways.items():
        tags = tags_of(w)
        if not tags:
            continue
        coords = ring_coords(w, nodes)
        if len(coords) < 2:
            continue
        closed = len(coords) >= 4 and coords[0] == coords[-1]
        kind = "campus" if wid == CAMPUS_WAY else classify(tags, closed)
        if kind is None:
            continue
        if kind == "road":
            add("w" + wid, {"type": "LineString", "coordinates": coords}, tags, kind)
        elif closed:
            add("w" + wid, {"type": "Polygon", "coordinates": [coords]}, tags, kind)

    # Multipolygon relations whose outer members are each closed rings.
    for rel in root.iter("relation"):
        tags = tags_of(rel)
        if tags.get("type") != "multipolygon":
            continue
        rings = []
        for m in rel.findall("member"):
            if m.get("type") == "way" and m.get("role") in ("outer", "") and m.get("ref") in ways:
                c = ring_coords(ways[m.get("ref")], nodes)
                if len(c) >= 4 and c[0] == c[-1]:
                    rings.append([c])
        kind = classify(tags, True)
        if rings and kind:
            add("r" + rel.get("id"), {"type": "MultiPolygon", "coordinates": rings}, tags, kind)
        elif kind:
            print(f"skipped relation {rel.get('id')} ({tags.get('name')}): open outer ring",
                  file=sys.stderr)

    for n in root.iter("node"):
        tags = tags_of(n)
        if tags.get("name") or tags.get("barrier") == "gate" or "entrance" in tags:
            lat, lon = nodes[n.get("id")]
            add("n" + n.get("id"), {"type": "Point",
                                     "coordinates": [round(lon, ROUND), round(lat, ROUND)]},
                tags, "poi")

    return {
        "type": "FeatureCollection",
        "attribution": "© OpenStreetMap contributors (ODbL)",
        "features": features,
    }


def add_extra(fc, extra):
    """Add campus-extra's new ("x-") features. Patches come later: apply_patches."""
    by_id = {f["properties"]["id"]: f for f in fc["features"]}
    for f in extra["features"]:
        p = {k: v for k, v in f["properties"].items() if k != "replaces"}
        if "patch" in p:
            continue
        if not p.get("id", "").startswith("x-"):
            sys.exit(f"campus-extra: new feature needs an id starting with 'x-': {p}")
        if p["id"] in by_id:
            sys.exit(f"campus-extra: duplicate id {p['id']}")
        p.setdefault("name", "")
        p.setdefault("class", "other")
        if p["kind"] == "building":
            p.setdefault("levels", 2)
        p["zone"] = p["kind"] in ("building", "area") and bool(p["name"])
        feat = {"type": "Feature", "properties": p, "geometry": f["geometry"]}
        fc["features"].append(feat)
        by_id[p["id"]] = feat
    return fc


def apply_patches(fc, extra):
    """Apply campus-extra's patch / replaces entries to whatever is in fc by now."""
    by_id = {f["properties"]["id"]: f for f in fc["features"]}
    drop = set()
    for f in extra["features"]:
        p = dict(f["properties"])
        drop.update(p.pop("replaces", []))
        target = p.pop("patch", None)
        if not target:
            continue
        if target not in by_id:
            sys.exit(f"campus-extra: patch target {target} not found")
        tp = by_id[target]["properties"]
        tp.update(p)
        if f.get("geometry"):
            by_id[target]["geometry"] = f["geometry"]
        if tp["kind"] in ("building", "area"):
            tp["zone"] = bool(tp.get("name"))
    missing = drop - by_id.keys()
    if missing:
        sys.exit(f"campus-extra: replaces unknown ids {sorted(missing)}")
    fc["features"] = [f for f in fc["features"] if f["properties"]["id"] not in drop]
    return fc


def outer_rings(geom):
    if geom["type"] == "Polygon":
        return [geom["coordinates"][0]]
    if geom["type"] == "MultiPolygon":
        return [p[0] for p in geom["coordinates"]]
    return []


def inside(pt, ring):
    x, y = pt
    hit = False
    for (x1, y1), (x2, y2) in zip(ring, ring[1:]):
        if (y1 > y) != (y2 > y) and x < (x2 - x1) * (y - y1) / (y2 - y1) + x1:
            hit = not hit
    return hit


def ring_area_m2(ring):
    # Shoelace in degrees, scaled to metres at the ring's latitude.
    k = 111_320.0
    lat = sum(p[1] for p in ring) / len(ring)
    a = sum(x1 * y2 - x2 * y1 for (x1, y1), (x2, y2) in zip(ring, ring[1:])) / 2
    return abs(a) * k * k * math.cos(math.radians(lat))


def ring_centroid(ring):
    pts = ring[:-1]
    return (sum(p[0] for p in pts) / len(pts), sum(p[1] for p in pts) / len(pts))


def add_detected(fc, detected):
    """Add detected footprints that don't overlap a building we already have."""
    have = [r for f in fc["features"] if f["properties"]["kind"] == "building"
            for r in outer_rings(f["geometry"])]
    boxes = [(min(p[0] for p in r), min(p[1] for p in r), max(p[0] for p in r), max(p[1] for p in r))
             for r in have]
    for f in detected["features"]:
        rings = outer_rings(f["geometry"])
        if not rings or ring_area_m2(rings[0]) < MIN_DETECTED_M2:
            continue
        ring = rings[0]
        pts = ring[:-1] + [ring_centroid(ring)]
        overlap = False
        for r, (x0, y0, x1, y1) in zip(have, boxes):
            if any(x0 <= x <= x1 and y0 <= y <= y1 and inside((x, y), r) for x, y in pts) \
                    or inside(ring_centroid(r), ring):
                overlap = True
                break
        if overlap:
            continue
        floors = f["properties"].get("floors") or 1
        fc["features"].append({"type": "Feature", "geometry": f["geometry"], "properties": {
            "id": "o-" + f["properties"]["id"], "name": "", "kind": "building", "class": "other", "zone": False,
            "levels": max(1, int(floors)), "detected": True}})
    fc["attribution"] += " · " + detected.get("attribution", "Overture Maps Foundation")
    return fc


def smooth_ring(ring, tolerance_m=6.0, radius_m=45.0, step_deg=12):
    """The hand-drawn boundary, cleaned up: Douglas-Peucker drops the wobble (points
    within tolerance_m of a straight edge), then every corner is rounded with an arc
    of up to radius_m (less where the neighbouring edges are short)."""
    lat0 = sum(p[1] for p in ring) / len(ring)
    kx, ky = 111_320.0 * math.cos(math.radians(lat0)), 110_574.0
    pts = [(x * kx, y * ky) for x, y in ring[:-1]]

    def dp(seq):
        (ax, ay), (bx, by) = seq[0], seq[-1]
        d = math.hypot(bx - ax, by - ay) or 1e-9
        far, i_far = 0.0, 0
        for i, (px_, py_) in enumerate(seq[1:-1], 1):
            dist = abs((bx - ax) * (ay - py_) - (ax - px_) * (by - ay)) / d
            if dist > far:
                far, i_far = dist, i
        if far <= tolerance_m:
            return [seq[0], seq[-1]]
        return dp(seq[:i_far + 1])[:-1] + dp(seq[i_far:])

    # Split the closed ring at its two farthest-apart points so DP sees two open chains.
    i0 = 0
    i1 = max(range(len(pts)), key=lambda i: math.hypot(pts[i][0] - pts[0][0], pts[i][1] - pts[0][1]))
    simple = dp(pts[i0:i1 + 1])[:-1] + dp(pts[i1:] + [pts[0]])[:-1]

    out, n = [], len(simple)
    for i in range(n):
        p0, p1, p2 = simple[i - 1], simple[i], simple[(i + 1) % n]
        u = (p0[0] - p1[0], p0[1] - p1[1]); v = (p2[0] - p1[0], p2[1] - p1[1])
        lu, lv = math.hypot(*u), math.hypot(*v)
        u, v = (u[0] / lu, u[1] / lu), (v[0] / lv, v[1] / lv)
        theta = math.acos(max(-1.0, min(1.0, u[0] * v[0] + u[1] * v[1])))  # interior angle
        if theta > math.radians(178):
            out.append(p1)
            continue
        # Tangent length for a fillet of radius r is r / tan(theta / 2); keep it within
        # 40% of each neighbouring edge so consecutive fillets never overlap.
        t = min(radius_m / math.tan(theta / 2), 0.4 * lu, 0.4 * lv)
        r = t * math.tan(theta / 2)
        a, b = (p1[0] + u[0] * t, p1[1] + u[1] * t), (p1[0] + v[0] * t, p1[1] + v[1] * t)
        bis = (u[0] + v[0], u[1] + v[1]); lb = math.hypot(*bis)
        c = (p1[0] + bis[0] / lb * r / math.sin(theta / 2), p1[1] + bis[1] / lb * r / math.sin(theta / 2))
        a0, a1 = math.atan2(a[1] - c[1], a[0] - c[0]), math.atan2(b[1] - c[1], b[0] - c[0])
        sweep = (a1 - a0 + math.pi) % (2 * math.pi) - math.pi
        steps = max(2, int(abs(math.degrees(sweep)) / step_deg))
        out += [(c[0] + r * math.cos(a0 + sweep * k / steps), c[1] + r * math.sin(a0 + sweep * k / steps))
                for k in range(steps + 1)]
    res = [[round(x / kx, ROUND), round(y / ky, ROUND)] for x, y in out]
    return res + [res[0]]


def clip_line(coords, ring):
    """Pieces of a polyline that lie inside `ring` (split at every boundary crossing)."""
    def cross(p, q, a, b):
        d = (q[0] - p[0]) * (b[1] - a[1]) - (q[1] - p[1]) * (b[0] - a[0])
        if d == 0:
            return None
        t = ((a[0] - p[0]) * (b[1] - a[1]) - (a[1] - p[1]) * (b[0] - a[0])) / d
        u = ((a[0] - p[0]) * (q[1] - p[1]) - (a[1] - p[1]) * (q[0] - p[0])) / d
        return t if 0 < t < 1 and 0 <= u <= 1 else None
    pieces, cur = [], []
    for p, q in zip(coords, coords[1:]):
        ts = sorted(t for a, b in zip(ring, ring[1:]) if (t := cross(p, q, a, b)) is not None)
        cuts = [0.0, *ts, 1.0]
        for t0, t1 in zip(cuts, cuts[1:]):
            at = lambda t: [round(p[0] + (q[0] - p[0]) * t, 7), round(p[1] + (q[1] - p[1]) * t, 7)]
            if inside(at((t0 + t1) / 2), ring):
                if not cur:
                    cur = [at(t0)]
                cur.append(at(t1))
            elif cur:
                pieces.append(cur)
                cur = []
    if cur:
        pieces.append(cur)
    return [c for c in pieces if len(c) >= 2]


def clip_to_boundary(fc, ring):
    """Keep only what lies in the map boundary: lines are cut at the edge, points and
    buildings kept when inside, areas kept when any corner is inside (the app masks
    the part outside). The campus outline is always kept."""
    out = []
    for f in fc["features"]:
        p, g = f["properties"], f["geometry"]
        if p["kind"] == "campus":
            out.append(f)
        elif g["type"] == "Point":
            if inside(g["coordinates"], ring):
                out.append(f)
        elif g["type"] == "LineString":
            for i, piece in enumerate(clip_line(g["coordinates"], ring)):
                q = dict(p)
                if i:
                    q["id"] = f"{p['id']}~{i}"
                out.append({"type": "Feature", "properties": q, "geometry": {"type": "LineString", "coordinates": piece}})
        else:
            rings = outer_rings(g)
            if p["kind"] == "area":
                keep = any(inside(pt, ring) for r in rings for pt in r)
            else:
                keep = any(inside(ring_centroid(r), ring) for r in rings)
            if keep:
                out.append(f)
    out.append({"type": "Feature", "geometry": {"type": "Polygon", "coordinates": [ring]},
                "properties": {"id": "map-boundary", "name": "", "kind": "boundary", "zone": False}})
    fc["features"] = out
    return fc


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--input", type=Path, help="read this .osm file instead of downloading")
    ap.add_argument("--output", type=Path, default=OUT)
    ap.add_argument("--extra", type=Path, default=EXTRA, help="hand-curated layer merged on top")
    ap.add_argument("--boundary", type=Path, default=BOUNDARY,
                    help="only keep what lies inside this polygon (pass '' to keep everything)")
    ap.add_argument("--trees", type=Path, default=TREES, help="tree canopy areas (pass '' to skip)")
    ap.add_argument("--detected", type=Path, default=DETECTED,
                    help="detected building footprints that fill gaps (pass '' to skip)")
    args = ap.parse_args()

    data = args.input.read_bytes() if args.input else fetch(BBOX)
    fc = build(data)
    extra = json.loads(args.extra.read_text()) if args.extra and args.extra.is_file() else None
    if extra:
        fc = add_extra(fc, extra)
    if args.detected and args.detected.is_file():
        fc = add_detected(fc, json.loads(args.detected.read_text()))
    if args.trees and args.trees.is_file():
        trees = json.loads(args.trees.read_text())
        for f in trees["features"]:
            fc["features"].append({"type": "Feature", "geometry": f["geometry"], "properties": {
                "id": f["properties"]["id"], "name": "", "kind": "area", "class": "trees", "zone": False}})
        fc["attribution"] += " · " + trees.get("attribution", "Copernicus Sentinel-2")
    if extra:
        fc = apply_patches(fc, extra)
    if args.boundary and args.boundary.is_file():
        ring = json.loads(args.boundary.read_text())["features"][0]["geometry"]["coordinates"][0]
        ring = smooth_ring(ring)
        fc = clip_to_boundary(fc, ring)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(fc, separators=(",", ":"), ensure_ascii=False) + "\n")

    kinds = {}
    for f in fc["features"]:
        kinds[f["properties"]["kind"]] = kinds.get(f["properties"]["kind"], 0) + 1
    zones = sum(f["properties"]["zone"] for f in fc["features"])
    print(f"wrote {args.output} : {kinds}, {zones} zones", file=sys.stderr)


if __name__ == "__main__":
    main()
