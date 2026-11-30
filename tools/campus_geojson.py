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

Map data (c) OpenStreetMap contributors, ODbL 1.0.
"""

import argparse
import json
import sys
import urllib.request
import xml.etree.ElementTree as ET
from pathlib import Path

# Main campus (Thirumalaisamudram) plus the hostels and shops around it.
BBOX = (79.010, 10.722, 79.030, 10.738)  # min lon, min lat, max lon, max lat
CAMPUS_WAY = "133144257"
OUT = Path(__file__).resolve().parent.parent / "assets" / "map" / "campus.geojson"
AREA_TAGS = ("leisure", "landuse", "amenity", "sport")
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
        if kind == "building":
            props["levels"] = levels(tags)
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
        if tags.get("name"):
            lat, lon = nodes[n.get("id")]
            add("n" + n.get("id"), {"type": "Point",
                                     "coordinates": [round(lon, ROUND), round(lat, ROUND)]},
                tags, "poi")

    return {
        "type": "FeatureCollection",
        "attribution": "© OpenStreetMap contributors (ODbL)",
        "features": features,
    }


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--input", type=Path, help="read this .osm file instead of downloading")
    ap.add_argument("--output", type=Path, default=OUT)
    args = ap.parse_args()

    data = args.input.read_bytes() if args.input else fetch(BBOX)
    fc = build(data)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(fc, separators=(",", ":"), ensure_ascii=False) + "\n")

    kinds = {}
    for f in fc["features"]:
        kinds[f["properties"]["kind"]] = kinds.get(f["properties"]["kind"], 0) + 1
    zones = sum(f["properties"]["zone"] for f in fc["features"])
    print(f"wrote {args.output} : {kinds}, {zones} zones", file=sys.stderr)


if __name__ == "__main__":
    main()
