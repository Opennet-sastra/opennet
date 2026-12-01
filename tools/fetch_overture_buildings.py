#!/usr/bin/env python3
"""Refresh tools/data/overture-buildings.geojson (building footprints in the campus bbox).

Needs duckdb (pip install duckdb). Slow: scans Overture parquet footers on S3 (~5-10 min).
Usage: python3 tools/fetch_overture_buildings.py <release, e.g. 2026-11-18.0> <out.geojson>
The output is read by tools/campus_geojson.py (--detected) to fill buildings OSM lacks.
"""
import json
import sys

import duckdb

rel, out = sys.argv[1], sys.argv[2]
con = duckdb.connect()
con.execute("INSTALL httpfs; LOAD httpfs; INSTALL spatial; LOAD spatial; SET s3_region='us-west-2'; SET http_timeout=120000; SET http_retries=8; SET threads=16;")
rows = con.execute(f"""
  SELECT id, sources[1].dataset, num_floors, ST_AsGeoJSON(geometry)
  FROM read_parquet('s3://overturemaps-us-west-2/release/{rel}/theme=buildings/type=building/*', hive_partitioning=1)
  WHERE bbox.xmin > 79.010 AND bbox.xmax < 79.030 AND bbox.ymin > 10.722 AND bbox.ymax < 10.738
""").fetchall()
def rnd(c):
    return [rnd(x) for x in c] if isinstance(c[0], list) else [round(c[0], 6), round(c[1], 6)]


fc = {"type": "FeatureCollection",
      "attribution": f"Overture Maps Foundation buildings (ODbL), incl. Google Open Buildings and "
                     f"Microsoft ML Building Footprints; release {rel}",
      "features": []}
for fid, src, floors, geom in rows:
    g = json.loads(geom)
    fc["features"].append({"type": "Feature", "properties": {"id": fid, "src": src, "floors": floors},
                           "geometry": {"type": g["type"], "coordinates": rnd(g["coordinates"])}})
with open(out, "w") as f:
    f.write(json.dumps(fc, separators=(",", ":")) + "\n")
print(len(rows), "buildings")
