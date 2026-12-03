#!/usr/bin/env python3
"""Build tools/data/tree-canopy.geojson: tree cover from Sentinel-2 NDVI.

OSM barely maps trees here, ESA WorldCover (10 m) files the campus as "built",
and Meta's 1 m canopy-height map reads ~0 m for this area. Greenness (NDVI) from
the clearest recent Sentinel-2 scene matches the real canopy well. NDVI can't
tell trees from grass, so buildings, roads and pitches/fields are cut out first.

Needs: pip install rasterio numpy scipy shapely pyproj
Usage: python3 tools/tree_canopy.py [--threshold 0.45]
Then:  python3 tools/campus_geojson.py   (merges it)
Data: contains modified Copernicus Sentinel data (free, attribution required).
"""
import argparse, json, urllib.request
from pathlib import Path

import numpy as np
import rasterio
import rasterio.features
from affine import Affine
from pyproj import Transformer
from rasterio.warp import transform_bounds
from rasterio.windows import from_bounds
from scipy.ndimage import gaussian_filter, zoom
from shapely import transform as shp_transform
from shapely.geometry import mapping, shape
from shapely.ops import unary_union

ROOT = Path(__file__).resolve().parent.parent
BBOX = [79.010, 10.722, 79.030, 10.738]
OUT = ROOT / "tools" / "data" / "tree-canopy.geojson"
GEO = ROOT / "assets" / "map" / "campus.geojson"
CUT_AREAS = ("pitch", "sports", "water", "parking", "construction", "bare")
ROAD_HALF_M = {"major": 9, "minor": 4, "track": 2.5, "path": 1.5, "bridge": 2}


def clearest_scene():
    q = {"collections": ["sentinel-2-l2a"], "bbox": BBOX,
         "datetime": "2025-01-01T00:00:00Z/2030-01-01T00:00:00Z",
         "query": {"eo:cloud_cover": {"lt": 5}},
         "sortby": [{"field": "properties.eo:cloud_cover", "direction": "asc"}], "limit": 20}
    req = urllib.request.Request("https://earth-search.aws.element84.com/v1/search",
                                 data=json.dumps(q).encode(),
                                 headers={"Content-Type": "application/json", "User-Agent": "opennet-campus-map/0.1"})
    items = json.load(urllib.request.urlopen(req, timeout=60))["features"]
    # Green season (Oct-Mar) first, so seasonal grass/crops don't hide the difference.
    return next((i for i in items if i["properties"]["datetime"][5:7] in ("10", "11", "12", "01", "02", "03")), items[0])


def ndvi(item):
    bands = {}
    with rasterio.Env(GDAL_DISABLE_READDIR_ON_OPEN="EMPTY_DIR"):
        for b in ("red", "nir"):
            with rasterio.open("/vsicurl/" + item["assets"][b]["href"]) as src:
                w = from_bounds(*transform_bounds("EPSG:4326", src.crs, *BBOX), src.transform)
                bands[b] = src.read(1, window=w).astype("float32")
                t, crs = src.window_transform(w), src.crs.to_string()
    return (bands["nir"] - bands["red"]) / np.maximum(bands["nir"] + bands["red"], 1), t, crs


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--threshold", type=float, default=0.45)
    args = ap.parse_args()
    item = clearest_scene()
    a, t, crs = ndvi(item)
    up = 4  # 2.5 m cells for smooth edges
    hi = gaussian_filter(zoom(a, up, order=1), 1.2)
    mask = (hi > args.threshold).astype("uint8")
    cells = [shape(g) for g, _ in rasterio.features.shapes(mask, mask=mask.astype(bool), transform=t * Affine.scale(1 / up))]
    canopy = unary_union(cells)

    to_utm = Transformer.from_crs("EPSG:4326", crs, always_xy=True)
    to_ll = Transformer.from_crs(crs, "EPSG:4326", always_xy=True)
    utm = lambda g: shp_transform(g, lambda c: np.column_stack(to_utm.transform(c[:, 0], c[:, 1])))
    cut = []
    for f in json.loads(GEO.read_text())["features"]:
        p, g = f["properties"], f["geometry"]
        if p["kind"] == "building" or (p["kind"] == "area" and p.get("class") in CUT_AREAS):
            cut.append(utm(shape(g)).buffer(2))
        elif p["kind"] == "road" and g["type"] == "LineString":
            cut.append(utm(shape(g)).buffer(ROAD_HALF_M.get(p.get("class"), 3)))
    canopy = canopy.difference(unary_union(cut))
    canopy = canopy.buffer(2.5, join_style=1).buffer(-3.5, join_style=1).buffer(1, join_style=1).simplify(1.2)
    parts = sorted((q for q in getattr(canopy, "geoms", [canopy]) if q.area >= 120), key=lambda q: -q.area)

    def rnd(c):
        return [rnd(x) for x in c] if isinstance(c[0], (list, tuple)) else [round(c[0], 6), round(c[1], 6)]
    feats = []
    for i, q in enumerate(parts):
        ll = shp_transform(q, lambda c: np.column_stack(to_ll.transform(c[:, 0], c[:, 1])))
        gj = mapping(ll)
        feats.append({"type": "Feature", "properties": {"id": f"t-{i + 1}", "area_m2": round(q.area)},
                      "geometry": {"type": gj["type"], "coordinates": rnd(gj["coordinates"])}})
    out = {"type": "FeatureCollection",
           "attribution": f"Tree canopy: contains modified Copernicus Sentinel data ({item['id']})",
           "threshold": args.threshold, "features": feats}
    OUT.write_text(json.dumps(out, separators=(",", ":")) + "\n")
    print(f"{item['id']}: {len(feats)} canopy areas, {sum(q.area for q in parts) / 1e4:.1f} ha -> {OUT}")


if __name__ == "__main__":
    main()
