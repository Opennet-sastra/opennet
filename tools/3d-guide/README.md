# Names from the SASTRA 3D campus guide

The interactive 3D guide (https://sas.sastra.edu/3dcampusmap/, built by a student
with the college) names ~69 places. Its model is stylised, so **we take names from
it, never shapes**: each label is snapped to a real outline we already have.

1. `node extract.js scene.json` — opens the guide in headless Chromium (Playwright;
   needs `libnss3 libnspr4`), lets it stream in like a visitor, and dumps every
   `GLABEL_*` label and building block from the rendered three.js scene.
2. `python georef.py` / `tps.py` — fit scene units to lat/lon on ~26 shared
   landmarks. One affine fit: median error 24 m. Thin-plate spline: ~17 m
   (leave-one-out). Good enough to identify a building, not to draw one.
3. `python match.py` — snaps each label to the nearest feature in
   `assets/map/campus.geojson`, flags OK / ? / NEW. Output snapshot:
   `tools/data/3d-guide-matches.json`.

Only unambiguous matches (within 20 m, next candidate >= 10 m further) go into
`assets/map/campus-extra.geojson`, by hand. Credit the guide's author in the app
before shipping this data.
