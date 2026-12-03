// Validate the MapLibre style that assets/map/map.js builds, against the real
// campus.geojson. One invalid expression makes MapLibre drop the whole style
// (blank map), so run this after touching style(): cd tools/map-style && npm i && npm run check
import { readFileSync } from "node:fs";
import { validateStyleMin } from "@maplibre/maplibre-gl-style-spec";

const root = new URL("../../", import.meta.url);
const src = readFileSync(new URL("assets/map/map.js", root), "utf8").replace(/return \{ start,/, "return { style, start,");
const window = {};
new Function("window", "document", "navigator", src)(window, {}, {});
const geo = JSON.parse(readFileSync(new URL("assets/map/campus.geojson", root), "utf8"));
const style = window.opennetMap.style(geo);
const errors = validateStyleMin(style);
if (errors.length) {
  for (const e of errors) console.error(e.message);
  process.exit(1);
}
console.log(`style valid: ${style.layers.length} layers, ${style.sources.trees.data.features.length} trees`);
