// Load the public 3D campus guide like a visitor and capture the three.js scene it renders.
const { chromium } = require("playwright");
(async () => {
  const b = await chromium.launch({
    executablePath: process.env.HOME + "/.cache/ms-playwright/chromium-1255/chrome-linux64/chrome",
    args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
  });
  const p = await b.newPage({ viewport: { width: 1280, height: 800 } });
  const errs = [];
  p.on("pageerror", (e) => errs.push(e.message));
  // When three.js registers itself, wrap the renderer so we can see which scene it draws.
  // three.js marks prototypes with flags like "isObject3D = true". Trap that assignment
  // once to reach Object3D.prototype, then note any Scene that updates its matrices (every frame).
  await p.addInitScript(() => {
    Object.defineProperty(Object.prototype, "isObject3D", { configurable: true, set(v) {
      delete Object.prototype.isObject3D;
      Object.defineProperty(this, "isObject3D", { value: v, writable: true, configurable: true });
      const proto = this, orig = proto.updateMatrixWorld;
      const wrap = (fn) => function () { if (this.isScene) { (window.__scenes ||= new Set()).add(this); } return fn.apply(this, arguments); };
      if (orig) proto.updateMatrixWorld = wrap(orig);
      else {
        let f; Object.defineProperty(proto, "updateMatrixWorld", { configurable: true,
          get: () => f, set: (fn) => { f = wrap(fn); } });
      }
    } });
  });
  await p.goto("https://sas.sastra.edu/3dcampusmap/", { waitUntil: "load", timeout: 120000 });
  await p.waitForTimeout(40000); // let streaming finish (counts were stable from ~25 s)
  const dump = await p.evaluate(() => {
    const all = [...(window.__scenes || [])].sort((a, b) => b.children.length - a.children.length);
    const scene = all[0];
    scene.updateMatrixWorld(true);
    const prefixes = {};
    const blocks = [], labels = [];
    const V = scene.position.constructor; // THREE.Vector3 via any object's position
    scene.traverse((o) => {
      const pre = (o.name || "(unnamed)").replace(/[_-]?\d+$/, "").replace(/_.*$/, "");
      prefixes[pre] = (prefixes[pre] || 0) + 1;
      if (o.name.startsWith("GLABEL_")) {
        const w = new V(); o.getWorldPosition(w);
        labels.push({ name: o.name.slice(7), x: w.x, y: w.y, z: w.z, text: (o.userData && (o.userData.text || o.userData.label)) || null });
      }
      if ((o.isMesh) && o.geometry) {
        let g = o, grp = null;
        while (g) { if (g.name && g.name.startsWith("GROUP_")) { grp = g.name.slice(6); break; } g = g.parent; }
        if (!grp) return;
        o.geometry.computeBoundingBox && o.geometry.computeBoundingBox();
        const bb = o.geometry.boundingBox; if (!bb) return;
        const c = [[bb.min.x, bb.min.z], [bb.max.x, bb.min.z], [bb.max.x, bb.max.z], [bb.min.x, bb.max.z]]
          .map(([x, z]) => new V(x, bb.min.y, z).applyMatrix4(o.matrixWorld));
        const top = new V(0, bb.max.y, 0).applyMatrix4(o.matrixWorld).y;
        blocks.push({ group: grp, name: o.name, corners: c.map((v) => [v.x, v.z]), y0: Math.min(...c.map((v) => v.y)), y1: top });
      }
    });
    return { prefixes, labels, blocks, userData: Object.keys(scene.userData || {}) };
  });
  require("fs").writeFileSync(process.argv[2] || "scene.json", JSON.stringify(dump));
  console.log("prefixes", JSON.stringify(dump.prefixes));
  console.log("labels", dump.labels.length, "blocks", dump.blocks.length, "groups", new Set(dump.blocks.map((b) => b.group)).size);
  console.log("errors:", errs.slice(0, 5));
  await b.close();
})();
