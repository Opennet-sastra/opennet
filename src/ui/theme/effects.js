// Motion and sound for the special themes. One canvas over the app that never
// takes touches; nothing runs while the theme in force has no effect.
//
// The theme names its effect in the CSS variable `--fx`, so Auto mode, previews
// and saved choices need no extra state here. The root element may also carry
// data-fx="off" (motion off) and data-fx-sound="on".
//
// Everything is drawn and synthesised here, without audio files. The exception
// is the props of some themes: pictures of 3D models (`ART_FILES` in effects.rs).
// The app sends them when such a theme comes into force. Without
// them the main figures are drawn by hand and the extra props are left out.
(function () {
  if (window.__uiFx) return;
  window.__uiFx = 1;

  var TAU = Math.PI * 2, IDLE_MS = 20000, FRAME_MS = 1000 / 60, CALM_MS = 1000 / 30;
  var root = null, canvas = null, c = null, W = 0, H = 0;
  var name = '', col = {}, items = [], ambient = [], raf = 0, last = 0, lastTouch = 0, lastTap = 0, lastScroll = -1e9, clock = 0, busy = false;
  // Fixed colours of the drawn parts (`FX_INKS` in palette.rs), put here by the app.
  var INK = window.__uiFxInk;
  var still = window.matchMedia('(prefers-reduced-motion: reduce)');
  var osDark = window.matchMedia('(prefers-color-scheme: dark)');

  function rnd(a, b) { return a + (b - a) * Math.random(); }
  function clamp(v) { return v < 0 ? 0 : v > 1 ? 1 : v; }
  function out(t) { return 1 - Math.pow(1 - clamp(t), 3); }
  function back(t) { t = clamp(t) - 1; return 1 + 2.7 * t * t * t + 1.7 * t * t; }
  function rgba(hex, a) {
    var n = parseInt(hex.slice(1), 16);
    return 'rgba(' + (n >> 16) + ',' + ((n >> 8) & 255) + ',' + (n & 255) + ',' + clamp(a) + ')';
  }
  function line(points, width, style) {
    c.beginPath();
    for (var i = 0; i < points.length; i++) c[i ? 'lineTo' : 'moveTo'](points[i][0], points[i][1]);
    c.lineWidth = width; c.strokeStyle = style; c.stroke();
  }
  function ring(x, y, r, width, style, from, to) {
    c.beginPath(); c.arc(x, y, Math.max(0, r), from || 0, to === undefined ? TAU : to);
    c.lineWidth = width; c.strokeStyle = style; c.stroke();
  }
  function glow(x, y, r, hex, a) {
    if (r <= 0) return;
    var g = c.createRadialGradient(x, y, 0, x, y, r);
    g.addColorStop(0, rgba(hex, a)); g.addColorStop(0.4, rgba(hex, a * 0.4)); g.addColorStop(1, rgba(hex, 0));
    c.fillStyle = g; c.fillRect(x - r, y - r, r * 2, r * 2);
  }
  function add(ms, draw, delay) {
    items.push({ t0: performance.now() + (delay || 0), ms: ms, draw: draw });
    wake();
  }
  // Runs `start` later, unless the effects were switched off or changed meanwhile.
  function later(ms, start) { var was = name; setTimeout(function () { if (canvas && name === was) start(); }, ms); }
  // Moving dots: each has a place, a speed, a pull downwards and a size.
  function sparks(list, ms, hex, hot, delay) {
    add(ms, function (p) {
      var t = p * ms / 1000;
      c.globalCompositeOperation = 'lighter';
      list.forEach(function (s) {
        var life = clamp(1 - p / s.life); if (!life) return;
        var x = s.x + s.vx * t, y = s.y + s.vy * t + s.g * t * t / 2, k = 0.03;
        line([[x - s.vx * k, y - (s.vy + s.g * t) * k], [x, y]], s.r * life, rgba(life > 0.6 ? hot : hex, life));
      });
    }, delay);
  }
  function burst(x, y, n, speed, g, size) {
    var list = [];
    for (var i = 0; i < n; i++) {
      var a = rnd(0, TAU), v = rnd(0.3, 1) * speed;
      list.push({ x: x, y: y, vx: Math.cos(a) * v, vy: Math.sin(a) * v, g: g, r: rnd(0.8, size), life: rnd(0.5, 1) });
    }
    return list;
  }

  // ---- lightning --------------------------------------------------------
  function jag(x0, y0, x1, y1, rough) {
    var p = [[x0, y0], [x1, y1]], d, i, q;
    for (d = 0; d < 6; d++) {
      q = [p[0]];
      for (i = 1; i < p.length; i++) {
        var a = p[i - 1], b = p[i], k = rnd(-rough, rough);
        q.push([(a[0] + b[0]) / 2 - (b[1] - a[1]) * k, (a[1] + b[1]) / 2 + (b[0] - a[0]) * k], b);
      }
      p = q;
    }
    return p;
  }
  function bolt(x0, y0, x1, y1, size, ms, delay) {
    var shape, limbs, made = -1;
    add(ms, function (p) {
      var step = Math.floor(p * ms / 70), a = p < 0.55 ? 1 : (1 - p) / 0.45;
      if (step !== made) {
        made = step; shape = jag(x0, y0, x1, y1, 0.17); limbs = [];
        for (var i = 0; i < 4; i++) {
          var s = shape[Math.floor(rnd(0.12, 0.85) * shape.length)], l = Math.hypot(x1 - x0, y1 - y0) * rnd(0.12, 0.3), t = Math.atan2(y1 - y0, x1 - x0) + rnd(0.35, 0.9) * (Math.random() < 0.5 ? -1 : 1);
          limbs.push(jag(s[0], s[1], s[0] + Math.cos(t) * l, s[1] + Math.sin(t) * l, 0.2));
        }
      }
      c.globalCompositeOperation = 'lighter'; c.lineJoin = 'round';
      line(shape, size * 9, rgba(col.primary, a * 0.10)); line(shape, size * 4, rgba(col.primary, a * 0.28));
      line(shape, size * 1.7, rgba(col.emphasis, a * 0.9)); line(shape, size * 0.7, rgba(INK.white, a));
      limbs.forEach(function (l) { line(l, size * 1.7, rgba(col.primary, a * 0.35)); line(l, size * 0.6, rgba(col.emphasis, a * 0.9)); });
    }, delay);
  }
  // One soft brightening per strike, never a strobe.
  // Never more than two a second, however fast the taps come.
  var flashed = -1e9;
  function flash(hex, a, ms, delay) {
    var at = performance.now() + (delay || 0); if (Math.abs(at - flashed) < 500) return; flashed = at;
    add(ms, function (p) { c.fillStyle = rgba(hex, a * (1 - p) * (1 - p)); c.fillRect(0, 0, W, H); }, delay);
  }

  // ---- drawn parts --------------------------------------------------------
  // SVG path data, drawn on the canvas so each part takes the theme's colours.
  var ART = {
    abdomen: 'M0 3C9 5 10 17 0 29C-10 17-9 5 0 3Z',
    head: 'M0-9C5-9 6-3 4 2C2 5-2 5-4 2C-6-3-5-9 0-9Z',
    hammer: 'M-40-14L-32-23H32L40-14V14L32 23H-32L-40 14Z',
    bevel: 'M-40-14L-28-11V11L-40 14M40-14L28-11V11L40 14M-32-23L-28-11H28L32-23M-32 23L-28 11H28L32 23',
    knot: 'M0-8C6-4 6 3 0 7C-6 3-6-4 0-8M-8 5C-7-2-1-5 6-3C5 4-1 7-8 5M8 5C7-2 1-5-6-3C-5 4 1 7 8 5',
    grip: 'M-5 23H5V82H-5Z',
    wrap: 'M-5 31L5 26M-5 39L5 34M-5 47L5 42M-5 55L5 50M-5 63L5 58M-5 71L5 66M-5 79L5 74',
    strap: 'M0 88C-13 95-11 112 0 112C11 112 13 95 0 88',
    fist: 'M-44-14C-46-26-34-32-26-30L30-30C42-30 46-20 44-8L42 20C41 32 28 34 24 28C22 38 6 38 4 30C1 38-15 38-17 30C-20 37-36 35-38 24Z',
    creases: 'M-18 30C-19 16-19 4-17-6M4 31C4 17 4 6 5-5M24 29C25 16 26 6 27-4M-42-10C-22-2-4 4 14 2C24 1 26-8 18-12C4-18-14-20-24-24',
// The panther helmet: whole outlines first, then the right half of each detail, drawn twice.
    helm: 'M0-67C13-67 23-65 31-61L46-79C54-68 58-56 58-44C61-25 60-6 56 13L51 35L40 55L23 69C14 73-14 73-23 69L-40 55L-51 35L-56 13C-60-6-61-25-58-44C-58-56-54-68-46-79L-31-61C-23-65-13-67 0-67Z',
    bust: 'M-46 38C-46 62-50 74-62 82C-82 90-100 97-106 118L-110 150H110L106 118C100 97 82 90 62 82C50 74 46 62 46 38Z',
    nose: 'M-13 25C-6 21 6 21 13 25L9 33L0 38L-9 33Z',
    eye: 'M11 3L21-5C29-9 37-12 47-15C44-7 37 0 28 3C21 5 15 5 11 3Z',
    brow: 'M4-8C13-19 30-25 55-31C55-25 53-21 49-19C36-16 26-13 18-7L9 2C7-1 5-4 4-8Z',
    plates: 'M0-66V-32L4-8M10-66C9-50 8-40 4-30M22-64C21-50 24-41 33-34M37-59L46-71L52-50M9 3C9 12 10 18 13 25M13 25C24 27 31 36 32 47C28 57 16 63 0 64M0 38V46C8 45 17 46 25 49M10 55C6 57 3 57 0 57M53 1C46 14 34 20 19 21M55 17C49 28 42 34 34 38M50 36L35 49',
    collar: 'M0 98C24 98 46 89 60 74M0 118L22 114L44 128M62 84C62 104 54 120 44 128L40 150M106 118C92 112 78 112 66 120',
    fangs: 'M3 99L12 98L8 114ZM17 97L26 95L24 111ZM31 93L39 89L40 105ZM44 86L51 81L55 96Z',
    don: 'M-62-52V52M-60-10L-22 12M-30-50L-22-34M-14-54L-6-38M14-40L38-22M10 46C44 38 66 10 76-34',
    petal: 'M0-2C-9-7-9-16-4-20L0-17L4-20C9-16 9-7 0-2Z',
    edge: 'M4-6C80-10 160-14 222-26C214-14 204-6 192-2C130 5 70 7 4 6Z',
    temper: 'M8 2C24-2 34 5 50 1C68-3 78 4 96 0C114-5 124 2 142-3C160-8 174-3 194-10',
    hilt: 'M-76-5C-50-7-26-7-2-6V6C-26 6-50 6-76 5Z',
    cord: 'M-72-5L-62 5M-62-5L-72 5M-60-5L-50 5M-50-5L-60 5M-48-5L-38 5M-38-5L-48 5M-36-5L-26 5M-26-5L-36 5M-24-5L-14 5M-14-5L-24 5',
    fox: 'M0-36C8-40 14-43 19-46L48-108C60-82 66-56 62-34C68-20 72-8 84 12L64 12L70 32L48 30C42 46 26 66 12 76C6 80-6 80-12 76C-26 66-42 46-48 30L-70 32L-64 12L-84 12C-72-8-68-20-62-34C-66-56-60-82-48-108L-19-46C-14-43-8-40 0-36Z',
    foxEar: 'M27-49L46-92C54-72 56-56 52-42Z',
    foxRim: 'M9 6C18-15 36-27 62-30C58-6 42 11 25 13C17 13 11 11 9 6Z',
    foxEye: 'M18 1C26-9 36-15 51-19C47-6 37 4 26 5C22 5 19 4 18 1Z',
    foxFur: 'M5-28L12-10M20-36L26-26M36-38L40-32M52 18L42 22M54 4L46 10M0-20V-6',
    foxNose: 'M-10 38C-4 35 4 35 10 38L4 46L0 48L-4 46Z',
    foxGrin: 'M0 48V54C14 59 31 52 44 32',
    foxFang: 'M9 56.500L14 67L19 55.500ZM24 53L28 61L32 47.500Z',
    leaflet: 'M0-12C8-6 8 5 0 11C-8 5-8-6 0-12Z',
    gaze: 'M10 4C22-9 44-15 67-9C59 5 44 12 29 11C20 10 14 8 10 4Z',
    gazeLid: 'M5 6C18-12 44-20 72-10',
    gazeLash: 'M72-10L82-15M65-13L73-20M26 13C38 16 50 12 60 3',
    gazeBrow: 'M10-27C30-37 56-40 84-31',
    knightHelm: 'M0-94C11-94 19-88 21-75L23-58L16-43L6-34H-6L-16-43L-23-58L-21-75C-19-88-11-94 0-94Z',
    knightPlume: 'M-4-92C-4-116 18-130 48-122C60-118 66-108 64-96C54-108 34-106 15-86Z',
    knightBody: 'M-11-38H11L20-31C36-38 56-32 61-12L66 12L49 6L44 34L36 120H-36L-44 34L-49 6L-66 12L-61-12C-56-32-36-38-20-31Z',
    knightCape: 'M-40-26C-62 10-70 70-78 120H78C70 70 62 10 40-26Z',
    knightPlates: 'M0-94V-76M3-60L20-62M22-28C30-20 36-10 40 4M0-20L22-8L18 26L0 36M18 26L22 60M61-10C54-16 46-18 40-16',
    knightEye: 'M4-66L17-71L15-64Z',
    knightSword: 'M-4-16H4V104L0 116L-4 104ZM-17-22H17V-16H-17ZM-2.5-42H2.500V-22H-2.500Z',
    crown: 'M-34 6C-36-22-22-36 0-36C22-36 36-22 34 6C20 12-20 12-34 6Z',
    band: 'M-34.5 5C-35-1-34.5-6-34-10C-20-4 20-4 34-10C34.5-6 35-1 34.5 5C20 12-20 12-34.5 5Z',
    weave: 'M-31-16C-16-10 16-10 31-16M-25-26C-12-21 12-21 25-26M-18-33C-22-24-24-16-24-8M0-36V-6M18-33C22-24 24-16 24-8',
    hull: 'M-104-14L-86 0H84L112-18C106 14 88 38 66 44H-62C-84 38-98 14-104-14Z',
    planks: 'M-96 10H102M-88 24H92M-74 36H78',
    sail: 'M-44-46C-20-38 20-38 44-46C54-20 54 14 44 40C20 48-20 48-44 40C-34 14-34-20-44-46Z',
    seams: 'M-22-41C-14-16-14 18-22 45M22-41C30-16 30 18 22 45',
    punch: 'M-8-14H10C22-20 38-16 41-7C45 5 41 17 28 20H8L-8 13Z',
    knuckles: 'M20-15C22-10 32-8 40-7M21-5H42M21 5H42M20 13H37M-2-6C8-12 19-9 22-1C18 6 8 6 2 3',
    giant: 'M0-118C38-118 60-92 62-56C64-30 60-8 52 10L42 38C24 48-24 48-42 38L-52 10C-60-8-64-30-62-56C-60-92-38-118 0-118Z',
    giantNeck: 'M-40 20L-54 130H54L40 20Z',
    giantMouth: 'M-42-8C-20-14 20-14 42-8L37 25C18 32-18 32-37 25Z',
    giantMuscle: 'M7-113C10-94 9-78 5-64M22-109C28-92 29-80 25-70M40-98C46-86 47-76 44-68M58-62C51-54 46-46 47-34M58-38C50-28 46-18 46-6M52 4C46 12 42 22 40 34M14-32C20-22 32-16 46-14M10-26C16-18 24-15 34-14M24 34C28 38 32 40 36 40',
    giantSocket: 'M9-58C17-69 38-71 48-60C48-45 37-38 26-39C15-41 10-49 9-58Z',
    giantNose: 'M0-42L10-20L4-16L0-22L-4-16L-10-20Z',
    hook: 'M-6-2.500H8L4-9L20 0L4 9L8 2.500H-6Z',
    runes: ['M0-6V6M0-3L5 0M0 1L5 4', 'M-4 6V-6L4 6V-6', 'M0-6V6M-4-2L0-6L4-2', 'M-4-6L4 0L-4 6', 'M0-6L5 0L0 6L-5 0ZM0-6V6', 'M-4-6V6M-4-1L4-6M-4-1L4 6', 'M-4 6L0-6L4 6M-2 1H2'],
    oval: 'M0-62C32-62 46-40 46-6C46 26 28 62 0 74C-28 62-46 26-46-6C-46-40-32-62 0-62Z',
    knife: 'M0-62C8-46 9-20 6 8H-6C-9-20-8-46 0-62Z',
    knifeGuard: 'M-22 5C-12 10-8 8 0 8C8 8 12 10 22 5C22 14 12 18 0 18C-12 18-22 14-22 5ZM-4 18H4V44L0 50L-4 44Z',
    hood: 'M0-90C42-90 63-62 63-20C63 14 54 42 34 64C16 78-16 78-34 64C-54 42-63 14-63-20C-63-62-42-90 0-90Z',
    patch: 'M11-16C10-40 26-51 40-44C54-36 54-8 46 12C40 27 24 25 17 9C13 0 11-8 11-16Z',
    slit: 'M20-11C24-21 34-27 43-26C44-15 37-5 27-4C22-4 20-7 20-11Z',
    hoodSeams: 'M0-90V74M0 22C16 30 32 42 40 57M36-44C34-62 26-76 14-88',
    strap2: 'M40 80C46 100 40 126 26 150M-2 128H70',
    wildEye: 'M15-6C24-14 36-18 48-17C44-5 32 2 22 1C18 0 16-2 15-6Z',
    spike: 'M-5 0C-6-52-4-104 5-150C8-104 8-52 5 0Z',
    lips: 'M-12 44C-6 39-3 41 0 42C3 41 6 39 12 44C6 51-6 51-12 44Z',

    // Halves: drawn once and mirrored, so they are left open along the middle.
    hook2: 'M36-34C58-56 73-88 80-130C84-158 78-184 61-184C48-184 42-167 38-148C45-162 52-171 58-167C65-162 66-146 63-128C59-100 46-76 20-56L18-38Z',
    hookLine: 'M31-44C52-64 66-92 72-130C75-154 72-174 60-176M50-60L44-68M61-82L52-88M68-104L59-107M72-124L64-125',
    helmet: 'M-0.6-93C30-93 46-75 48-47C55-30 55 0 51 24L31 66L24 52C35 34 40 8 37-15C26-20 10-13 -0.6 0',
    crest: 'M-0.6-90C20-90 33-81 33-70C33-61 25-53 20-46L9-34H-0.6',
    crestLine: 'M-0.6-80C14-80 24-75 25-68C24-60 15-54 11-44M33-70C40-62 46-54 48-46',
    browWing: 'M-0.6-9L11-22L47-35L52-14L38-15C26-20 10-13 -0.6 0',
    browGem: 'M0-42L8-36L5-18L0-8L-5-18L-8-36Z',
    guardLine: 'M45-10C48 10 44 30 32 52M12-20C22-24 34-28 46-30',
    sideHair: 'M40 8C58 22 64 44 58 62C66 72 62 88 52 96C44 100 34 98 28 92C36 76 40 40 40 8Z',
    lapel: 'M22 88C52 82 92 94 108 120L111 150H54C48 124 38 104 22 88Z',
    pauldron: 'M60 90C86 88 106 102 112 124L114 150H90C88 126 78 106 60 90Z',
    pauldronLine: 'M70 94C90 98 102 110 105 130M76 100C90 106 96 118 98 134',
    gorget: 'M-34 92C-20 112 20 112 34 92C34 114 18 128 0 128C-18 128-34 114-34 92Z',
    calmEye: 'M12-1C19-9 31-10 39-3C32 4 20 5 12-1Z',
    calmBrow: 'M9-9C18-17 32-18 43-10C32-13 20-12 10-6Z',
    faceNose: 'M5-4C5 10 9 18 9 24C6 29 1 29 0 29',
    thinLips: 'M-15 44C-6 41 6 41 17 40C10 47-6 49-15 44Z',
    // The painted mask: staring eyes, and a moustache that climbs to them.
    mask: 'M-0.6-94C34-94 51-72 52-37C53-6 49 22 39 47C31 67 17 79 -0.6 79',
    maskBrow: 'M5-40C7-57 19-74 34-72C46-69 50-55 47-40C43-51 39-58 32-58C25-57 19-49 15-37C12-32 5-34 5-40Z',
    maskBrowHair: 'M10-43C14-55 22-67 33-67M36-66C42-61 45-54 46-46M13-40C17-50 24-60 31-62',
    socket: 'M6-30C12-50 42-51 48-30C51-12 38 1 26 0C14-1 4-13 6-30Z',
    maskLids: 'M10-31C15-45 37-46 42-31M12-12C19-3 34-4 41-14M15-7C22 0 32 0 39-6',
    maskNose: 'M-0.6-44L4-42C5-20 6-4 12 7C19 17 12 25 5 22C4 26 -0.6 26 -0.6 26',
    nostril: 'M6 19C8 14 13 14 14 18C12 22 8 22 6 19Z',
    stache: 'M-0.6 27C8 24 15 31 25 30C36 28 40 20 40 10C40 3 40-2 41-9C43-2 45 4 45 11C45 26 39 37 26 39C15 41 8 37 -0.6 37',
    maskMouth: 'M-21 47C-10 42 10 42 21 47C18 57 9 60 0 60C-9 60-18 57-21 47Z',
    maskCrease: 'M4-84C14-87 24-86 31-82M3-77C14-80 26-79 34-75M5-70C15-73 26-72 34-69M45 4C46 20 42 36 35 48M9 66C5 70 0 70 0 70',
    cloak: 'M-0.6-124C30-118 62-94 76-50C88-8 86 44 74 92C64 108 46 114 40 114H-0.6',
    cloakIn: 'M-0.6-106C34-102 58-74 62-34C66 12 58 62 38 100H-0.6',
    cloakFold: 'M6-118C40-104 66-70 72-24C76 20 72 62 62 96M68-52C80-10 78 40 68 88',
    harness: 'M38 104C48 116 54 132 56 150H70C68 128 60 110 48 98Z',
    // A yellow dome in a black mask whose sides sweep up into wings.
    dome: 'M-0.6-99C30-99 51-82 51-57C46-45 35-37 25-31C13-24 5-18 -0.6-9',
    domeLine: 'M9-95C30-88 41-73 42-56C34-47 24-41 14-33',
    wings: 'M-0.6-9C5-18 13-24 25-31C39-39 49-51 55-63C70-70 86-84 97-108C102-76 101-44 91-26C80-6 64 12 50 30L38 31C29 22 17 22 9 27L-0.6 32',
    wingLine: 'M58-56C74-62 86-74 94-92M50 22C66 2 82-16 90-40M22-24C34-28 48-34 60-46M3-6L4 24',
    chin: 'M-0.6 22L9 26C17 21 29 21 38 30L49 28C50 54 36 82 15 91C9 93 -0.6 93 -0.6 93',
    beard: 'M50 27C52 55 38 83 16 92C9 94 -0.6 94 -0.6 94V64C10 66 19 61 20 51C20 43 10 39 -0.6 41V34C14 31 26 36 31 45C33 37 36 31 40 29Z',
    bite: 'M-15 50C-7 46 7 46 15 50C11 59-11 59-15 50Z',
    ruff: 'M-0.6 92C16 92 30 84 36 72L44 84C52 90 62 92 70 94L52 118C34 112 14 116 -0.6 128',
    suitBand: 'M46 86L62 91L74 150H52Z',
    suitPad: 'M72 91C96 94 112 108 115 130L116 150H94C92 126 86 108 72 91Z',
    hand: 'M-40 6C-44-14-36-24-26-24H26C36-24 44-14 40 6L36 44C34 58 30 68 28 82H-28C-30 68-34 58-36 44Z',
    handLine: 'M-13-22V14M13-22V14M-38 16C-20 24 20 24 38 16M-30 50C-14 56 14 56 30 50',
    cuff: 'M-30 80H30L34 178H-34Z',
    cuffLine: 'M-20 80L-24 178M20 80L24 178M-32 98H32',
    // A thin woven crown over long hair.
    crownBand: 'M-0.6-24C10-36 24-43 42-46C45-62 53-80 67-97C64-80 60-64 55-50C59-24 55 6 41 34C46 8 48-14 45-33C29-34 11-24 -0.6-7',
    weave2: 'M0-20C12-33 27-40 44-42M0-17C14-29 30-36 46-37M0-13C16-25 31-31 46-32M9-30C16-31 27-38 34-44M17-35C27-33 38-37 48-46M46-46C49-60 55-74 62-87M52-42C55-20 52 4 43 26',
    crownDrop: 'M0-31L4.500-22L0-3L-4.500-22Z',
    locks: 'M-0.6-90C22-100 54-88 65-60C74-36 70-10 80 12C92 34 84 52 92 74C100 98 88 114 94 134C82 148 62 152 46 156C54 134 40 114 47 90C42 62 48 32 46-4C48-24 42-42 30-54C18-64 6-68 -0.6-76',
    lockLine: 'M4-88C30-88 52-70 58-42M60-34C62-4 80 26 76 58C72 86 84 106 76 134M52-14C52 20 60 48 56 76C52 102 62 120 56 144M68-14C72 12 88 36 84 64C84 86 92 100 86 124M4-80C24-78 42-62 50-44',
    warpaint: 'M12 1C20 7 32 6 40-1',
    corset: 'M-28 90C-14 106 14 106 28 90L36 98C28 118 14 130 0 146C-14 130-28 118-36 98Z',
    corsetLine: 'M34 92C52 92 70 98 84 108M30 104C46 104 62 112 72 124M22 116C36 118 46 128 52 142M6 104L10 122M16 101L22 112'
  };
  var made = {};
  function art(d) { return made[d] || (made[d] = new Path2D(d)); }
  function etch(d, width, style) { c.lineWidth = width; c.strokeStyle = style; c.stroke(art(d)); }

  // ---- web ----------------------------------------------------------------
  function spider(x, y, k, turn, step, a) {
    c.save(); c.translate(x, y); c.rotate(turn); c.scale(k, k); c.lineCap = c.lineJoin = 'round';
    for (var i = 0; i < 8; i++) {
      var side = i < 4 ? -1 : 1, n = i % 4, wave = Math.sin(step + n * 1.7 + (side > 0 ? 1.6 : 0)) * 0.12, up = n < 2 ? -1 : 1;
      var t = [-0.85, -0.25, 0.3, 0.8][n] + wave, hx = side * 3.5, hy = -4 + n * 2.2;
      var kx = hx + side * Math.cos(t) * 15, ky = hy + Math.sin(t) * 15 - 3, l = n === 0 || n === 3 ? 23 : 18, b = up * (n === 0 || n === 3 ? 1.32 : 0.95) + wave;
      var fx = kx + side * Math.cos(b) * l, fy = ky + Math.sin(b) * l;
      c.beginPath(); c.moveTo(hx, hy); c.lineTo(kx, ky); c.lineTo(fx, fy);
      c.lineWidth = 5; c.strokeStyle = rgba(col.primary, a * 0.22); c.stroke();
      c.lineWidth = 2; c.strokeStyle = rgba(col.primary, a); c.stroke();
    }
    var g = c.createLinearGradient(-8, 0, 8, 26); g.addColorStop(0, rgba(col.primary, a)); g.addColorStop(1, rgba(INK.spiderDark, a));
    c.fillStyle = g; c.fill(art(ART.abdomen)); c.fill(art(ART.head));
    etch('M0 8V22M-4 13L0 10L4 13M-4 18L0 15L4 18', 1.1, rgba(INK.white, a * 0.75)); c.restore();
  }
  // Each web is spun once from random spokes, so no two look stamped.
  function spin(n, from, span) {
    var s = [], i; for (i = 0; i <= n; i++) s.push([from + span * (i + (i && i < n ? rnd(-0.22, 0.22) : 0)) / n, rnd(0.84, 1.14)]);
    if (span > 6) s[n] = [s[0][0] + TAU, s[0][1]];
    return s;
  }
  function span(s) { return s[s.length - 1][0] - s[0][0]; }
  function web(x, y, r, spokes, grow, a, sway, dew) {
    var i, k, R = span(spokes) > 6 ? 6 : 9, at = function (s, q, w) { var t = s[0] + Math.sin(sway + s[0] * 3) * 0.012, d = r * q * s[1] * Math.min(grow, 1.12) * (w || 1); return [x + Math.cos(t) * d, y + Math.sin(t) * d]; };
    c.lineCap = 'round';
    spokes.forEach(function (s) { var e = at(s, 1); line([[x, y], e], 4, rgba(col.primary, a * 0.16)); line([[x, y], e], 1.1, rgba(INK.silk, a * 0.8)); });
    for (k = 1; k <= R; k++) {
      var q = Math.pow(k / R, 1.3) * 0.93, show = clamp((grow - q) * 4); if (!show) continue;
      c.beginPath();
      for (i = 0; i + 1 < spokes.length; i++) {
        var p = at(spokes[i], q), n = at(spokes[i + 1], q), m = [(p[0] + n[0]) / 2, (p[1] + n[1]) / 2], sag = 0.72 + 0.03 * Math.sin(sway * 1.6 + i + k);
        c.moveTo(p[0], p[1]); c.quadraticCurveTo(x + (m[0] - x) * sag, y + (m[1] - y) * sag, n[0], n[1]);
      }
      c.lineWidth = 1.2; c.strokeStyle = rgba(k % 3 ? INK.silk : col.primary, a * show * 0.95); c.stroke();
      if (dew) for (i = k % 2; i < spokes.length; i += 2) { var o = at(spokes[i], q), tw = 0.5 + 0.5 * Math.sin(sway * 2.2 + i * 2 + k); c.fillStyle = rgba(INK.white, a * show * tw); c.beginPath(); c.arc(o[0], o[1], 1.5, 0, TAU); c.fill(); }
    }
  }
  function strand(x0, y0, x, y, quiet) {
    var side = Math.random() < 0.5 ? 1 : -1, len = Math.hypot(x - x0, y - y0) || 1, nx = -(y - y0) / len, ny = (x - x0) / len, net = spin(11, rnd(0, 1), TAU);
    add(720, function (p) {
      // Shoots out, twangs, then lets go at the far end and is pulled into the web.
      var reach = out(p / 0.14), gone = clamp((p - 0.5) / 0.4), from = gone * gone, tw = p > 0.14 ? Math.sin(p * 34) * 15 * Math.pow(1 - p, 2.4) : 0, b, i, pts;
      for (b = 0; b < 4; b++) {
        pts = [];
        for (i = 0; i <= 44; i++) {
          var u = from + (reach - from) * i / 44, o = (b ? Math.sin(u * len / 13 + b * 2.09) * 3.4 : 0) + Math.sin(u * Math.PI) * tw * side + Math.sin(u * 9) * 26 * gone * side;
          pts.push([x0 + (x - x0) * u + nx * o, y0 + (y - y0) * u + ny * o]);
        }
        if (!b) line(pts, 10, rgba(col.primary, 0.26 * (1 - gone)));
        line(pts, b ? 1 : 2.6, rgba(b ? INK.silkBlue : INK.white, 1 - gone * 0.8));
      }
    });
    if (quiet) return;
    add(1150, function (p) { web(x, y, 68, net, back(p / 0.2) * 1.02, clamp((1 - p) / 0.45), p * 9); glow(x, y, 46 * (1 - p), col.primary, 0.5 * (1 - p)); }, 95);
    add(300, function (p) { ring(x, y, 74 * out(p), 3 * (1 - p), rgba(col.primary, 1 - p)); }, 95);
    sparks(burst(x, y, 18, 260, 420, 1.8), 520, INK.silkBlue, INK.white);
  }

  // ---- storm --------------------------------------------------------------
  // `yaw` (0 to 1) spins it once round its handle.
  function hammer(x, y, k, turn, charge, a, yaw) {
    c.save(); c.translate(x, y); c.rotate(turn); c.scale(k, k); c.globalAlpha = a; c.lineJoin = 'round';
    if (charge) glow(0, 0, 95, col.primary, 0.75 * charge);
    if (yaw > 0 && yaw < 1 && angle('hammer', 0, 60, 176, yaw, 1) || prop('hammer', 0, 60, 176, 0, 1)) { c.restore(); return; }
    var g = c.createLinearGradient(-5, 0, 5, 0); g.addColorStop(0, INK.leatherDark); g.addColorStop(0.5, INK.leather); g.addColorStop(1, INK.leatherDeep);
    c.fillStyle = g; c.fill(art(ART.grip)); etch(ART.wrap, 1.6, INK.leatherLine); etch(ART.strap, 2.4, INK.strap);
    c.fillStyle = INK.steelBand; c.fillRect(-7, 80, 14, 8); c.fillRect(-8, 22, 16, 5);
    g = c.createLinearGradient(0, -23, 0, 23); g.addColorStop(0, INK.steelBright); g.addColorStop(0.26, INK.steelLight); g.addColorStop(0.3, INK.steelMid); g.addColorStop(0.72, INK.steel); g.addColorStop(0.76, INK.steelDark); g.addColorStop(1, INK.steelDeep);
    c.fillStyle = g; c.fill(art(ART.hammer));
    c.fillStyle = rgba(INK.shieldLine, 0.28); c.fill(art('M-40-14L-28-11V11L-40 14ZM40-14L28-11V11L40 14Z'));
    etch(ART.bevel, 1, rgba(INK.steelEdge, 0.5)); etch(ART.hammer, 1.4, rgba(INK.steelEdge, 0.75));
    etch(ART.knot, 1.5, charge > 0.1 ? rgba(INK.white, 0.5 + charge / 2) : INK.steelCut);
    [-19, 19].forEach(function (o, i) { c.save(); c.translate(o, 0); etch(ART.runes[i * 3], 1.5, charge > 0.1 ? rgba(col.emphasis, 0.5 + charge / 2) : INK.steelCut); c.restore(); });
    c.restore();
  }
  function cracks(x, y, r, ms, delay) {
    var list = [], i, t; for (i = 0; i < 9; i++) { t = TAU * i / 9 + rnd(-0.25, 0.25); list.push(jag(x, y, x + Math.cos(t) * r * rnd(0.5, 1), y + Math.sin(t) * r * rnd(0.35, 0.7), 0.22)); }
    add(ms, function (p) {
      var a = Math.pow(1 - p, 1.4), n = Math.ceil(65 * out(p / 0.18)); c.globalCompositeOperation = 'lighter'; c.lineJoin = 'round';
      list.forEach(function (l) { var s = l.slice(0, n); line(s, 7, rgba(col.primary, a * 0.22)); line(s, 1.8, rgba(col.emphasis, a)); line(s, 0.8, rgba(INK.white, a)); });
    }, delay);
  }
  function clouds(t, a) {
    c.globalCompositeOperation = 'lighter';
    for (var i = 0; i < 7; i++) { var x = ((i * 0.19 + t * 0.012) % 1.3 - 0.15) * W, k = 70 + 34 * Math.sin(i * 2.4); c.save(); c.translate(x, 4 + 12 * Math.sin(i * 1.9)); c.scale(1.7, 0.62); glow(0, 0, k, i % 3 ? col.primary : col.emphasis, a * (0.6 + 0.4 * Math.sin(t * 0.7 + i))); c.restore(); }
  }

  // ---- reactor ------------------------------------------------------------
  // `fit` 0..1 flies the coils in and locks them; `lit` 0..1 starts the core.
  function dial(x, y, r, turn, a, fit, lit) {
    var i, s, q; c.save(); c.translate(x, y); c.lineJoin = 'round';
    if (lit) glow(0, 0, r * 1.5, col.info, a * 0.42 * lit);
    ring(0, 0, r * 1.04, r * 0.09, rgba(INK.rim, a * clamp(fit * 3))); ring(0, 0, r * 1.09, 1.2, rgba(INK.rimLight, a * 0.7 * clamp(fit * 3))); ring(0, 0, r * 0.985, 1, rgba(INK.rimDark, a * clamp(fit * 3)));
    for (i = 0; i < 10; i++) {
      q = back((fit * 1.7 - i * 0.07) / 0.9); if (fit <= i * 0.04) continue;
      c.save(); c.rotate(TAU * i / 10 + turn * 0.25 + (1 - q) * 1.6); c.translate(0, -(1 - q) * r * 1.5); c.globalAlpha *= clamp(q);
      c.beginPath(); c.moveTo(-r * 0.2, -r * 0.93); c.lineTo(r * 0.2, -r * 0.93); c.lineTo(r * 0.135, -r * 0.62); c.lineTo(-r * 0.135, -r * 0.62); c.closePath();
      c.fillStyle = rgba(INK.coilDark, a * 0.9); c.fill(); if (lit) { c.fillStyle = rgba(col.info, a * lit * 0.72); c.fill(); }
      c.lineWidth = 1; c.strokeStyle = rgba(INK.plasmaEdge, a * (0.35 + 0.6 * lit)); c.stroke();
      if (r > 30) for (s = 0; s < 3; s++) line([[-r * (0.185 - s * 0.012), -r * (0.87 - s * 0.09)], [r * (0.185 - s * 0.012), -r * (0.87 - s * 0.09)]], Math.max(1, r * 0.018), rgba(lit > 0.3 ? INK.plasmaPale : INK.copper, a * 0.75));
      c.restore();
    }
    ring(0, 0, r * 0.53, r * 0.05, rgba(INK.ringSteel, a * clamp(fit * 2 - 0.8))); ring(0, 0, r * 0.4, Math.max(1.4, r * 0.05), rgba(col.info, a * lit)); ring(0, 0, r * 0.27, 1.2, rgba(INK.plasma, a * lit));
    for (i = 0; i < 3; i++) { s = turn + TAU * i / 3; line([[Math.cos(s) * r * 0.27, Math.sin(s) * r * 0.27], [Math.cos(s) * r * 0.5, Math.sin(s) * r * 0.5]], 2, rgba(INK.plasma, a * lit * 0.8)); }
    if (lit) { glow(0, 0, r * 0.62, col.info, a * lit); glow(0, 0, r * 0.3, INK.white, a * lit); }
    for (i = 0; i < 3; i++) { s = -turn * 1.5 + TAU * i / 3; ring(0, 0, r * 1.24, 2.4, rgba(col.emphasis, a * fit), s, s + 1.25); ring(0, 0, r * 1.33, 1, rgba(col.info, a * fit * 0.7), -s, -s + 0.8); }
    c.beginPath(); for (i = 0; i < 60; i++) { s = turn * 0.4 + TAU * i / 60; q = i % 5 ? 1.45 : 1.51; c.moveTo(Math.cos(s) * r * 1.41, Math.sin(s) * r * 1.41); c.lineTo(Math.cos(s) * r * q, Math.sin(s) * r * q); }
    c.lineWidth = 1; c.strokeStyle = rgba(col.emphasis, a * fit * 0.7); c.stroke(); c.restore();
  }
  function hex(x, y, r, edge, fill) {
    c.beginPath(); for (var i = 0; i < 6; i++) { var t = TAU * i / 6 + TAU / 12; c[i ? 'lineTo' : 'moveTo'](x + Math.cos(t) * r, y + Math.sin(t) * r); } c.closePath();
    if (fill) { c.fillStyle = fill; c.fill(); } c.lineWidth = 1; c.strokeStyle = edge; c.stroke();
  }
  function hexes(x, y, far, size, ms, a0, delay, tint) {
    var cells = [], i, j, dx = size * 1.732, dy = size * 1.5;
    for (j = -Math.ceil(far / dy); j <= far / dy; j++) for (i = -Math.ceil(far / dx); i <= far / dx; i++) { var X = (i + (j & 1) / 2) * dx, Y = j * dy, d = Math.hypot(X, Y); if (d < far) cells.push([x + X, y + Y, d / far, Math.random()]); }
    add(ms, function (p) {
      cells.forEach(function (h) {
        var q = clamp(1 - Math.abs(p * 1.35 - h[2] - 0.12) / 0.24) * (1 - h[2] * 0.6); if (!q) return;
        hex(h[0], h[1], size * 0.9, rgba(tint || col.info, q * a0), h[3] > 0.6 ? rgba(tint || col.info, q * a0 * 0.3) : 0);
      });
    }, delay);
  }
  // Broken rings around an open centre, like a target display. Each row turns at
  // its own speed: radius, width, strength, speed, then the arcs as start and length in degrees.
  var RINGS = [
    [0.17, 0.024, 0.95, 2.4, [[-150, 105], [50, 85]]], [0.195, 0.034, 0.7, 2.4, [[-22, 48], [160, 36]]],
    [0.31, 0.014, 0.55, -1.6, [[-120, 195], [105, 92]]],
    [0.54, 0.03, 0.9, 0.9, [[-176, 168], [14, 152]]], [0.565, 0.05, 0.55, 0.9, [[-134, 62], [22, 36]]],
    [0.69, 0.06, 0.4, -1.1, [[-128, 58], [8, 46], [122, 28]]], [0.7, 0.014, 0.5, -1.1, [[-60, 64], [58, 60], [156, 72]]],
    [0.78, 0.024, 0.9, 0.5, [[0, 360]]], [0.85, 0.07, 0.62, 0.5, [[-107, 56], [10, 42], [78, 50], [172, 44]]],
    [1, 0.018, 0.85, -0.7, [[-157, 113], [4, 82], [96, 54]]], [1.07, 0.022, 0.5, -1.2, [[-36, 46], [56, 66], [-126, 22]]]
  ];
  // `open` 0..1 sweeps the arcs out from the centre ring to the last; `hot` 0..1 whitens them.
  function rings(x, y, r, open, turn, a, hot) {
    c.save(); c.translate(x, y); c.globalCompositeOperation = 'lighter';
    RINGS.forEach(function (o) {
      var q = out(open * 1.5 - o[0] * 0.5), at = r * o[0] * (0.72 + 0.28 * q), spin = turn * o[3] - (1 - q) * 1.8 * (o[3] < 0 ? -1 : 1);
      if (q <= 0) return;
      c.beginPath();
      o[4].forEach(function (arc) { var from = arc[0] * TAU / 360 + spin; c.moveTo(Math.cos(from) * at, Math.sin(from) * at); c.arc(0, 0, at, from, from + arc[1] * TAU / 360 * q); });
      c.lineWidth = Math.max(1, r * o[1]); c.strokeStyle = rgba(col.info, a * o[2] * q); c.stroke();
      if (hot > 0) { c.strokeStyle = rgba(INK.white, a * o[2] * hot * 0.7); c.stroke(); }
    });
    c.restore();
  }
  function brackets(x, y, half, arm, turn, width, style) {
    c.save(); c.translate(x, y); c.rotate(turn); c.lineCap = 'square';
    for (var i = 0; i < 4; i++) { c.rotate(TAU / 4); line([[half - arm, -half], [half, -half], [half, -half + arm]], width, style); } c.restore();
  }
  function hud(delay, ms) {
    var bars = [], i; for (i = 0; i < 14; i++) bars.push([rnd(0.2, 1), rnd(3, 9)]);
    add(ms, function (p) {
      var a = clamp(p / 0.08) * clamp((1 - p) / 0.2), m = 18, top = 70, low = H - 96, open = out(p / 0.22), sweep = top + (low - top) * clamp((p - 0.12) / 0.5), i, g;
      c.strokeStyle = rgba(col.info, a * 0.8); c.lineWidth = 2;
      [[m, top, 1, 1], [W - m, top, -1, 1], [m, low, 1, -1], [W - m, low, -1, -1]].forEach(function (k) { c.beginPath(); c.moveTo(k[0], k[1] + 44 * open * k[3]); c.lineTo(k[0], k[1] + 10 * k[3]); c.lineTo(k[0] + 10 * k[2], k[1]); c.lineTo(k[0] + 74 * open * k[2], k[1]); c.stroke(); });
      if (p < 0.64) { g = c.createLinearGradient(0, sweep - 70, 0, sweep); g.addColorStop(0, rgba(col.info, 0)); g.addColorStop(1, rgba(col.info, a * 0.2)); c.fillStyle = g; c.fillRect(m, sweep - 70, W - m * 2, 70); line([[m, sweep], [W - m, sweep]], 1.4, rgba(INK.plasma, a)); }
      for (i = 0; i < 14; i++) { var w = 34 * bars[i][0] * (0.65 + 0.35 * Math.sin(p * 20 * bars[i][0] + i)) * open; c.fillStyle = rgba(i % 4 ? col.info : col.primary, a * 0.75); c.fillRect(m + 8, low - 24 - i * 7, w, 3); c.fillRect(W - m - 8 - w, top + 20 + i * 7, w, 3); }
    }, delay);
  }

  // ---- spell --------------------------------------------------------------
  function star(x, y, r, n, skip, turn) {
    c.beginPath();
    for (var i = 0; i < n; i++) {
      var a = turn + TAU * i / n, b = turn + TAU * (i + skip) / n;
      c.moveTo(x + Math.cos(a) * r, y + Math.sin(a) * r); c.lineTo(x + Math.cos(b) * r, y + Math.sin(b) * r);
    }
    c.stroke();
  }
  function circle(x, y, r, turn, a, drawn, lean, spinTo) {
    var i, s, end = TAU * drawn, gold = rgba(col.primary, a), pale = rgba(col.emphasis, a);
    c.save(); c.translate(x, y); if (lean) { c.rotate(spinTo); c.scale(Math.cos(lean), 1); }
    c.globalCompositeOperation = 'lighter'; c.lineCap = 'round';
    [[1, 14, 0.09], [1, 7, 0.2], [0.72, 7, 0.16]].forEach(function (g) { ring(0, 0, r * g[0], g[1], rgba(col.primary, a * g[2]), turn, turn + end); });
    ring(0, 0, r, 2.4, gold, turn, turn + end); ring(0, 0, r * 0.955, 0.9, pale, -turn, -turn + end); ring(0, 0, r * 0.76, 0.9, pale, turn, turn + end); ring(0, 0, r * 0.72, 1.8, gold, -turn, -turn + end);
    for (i = 0; i < 16 * drawn; i++) { s = turn + TAU * i / 16; c.save(); c.rotate(s); c.translate(0, -r * 0.857); c.scale(r / 100, r / 100); etch(ART.runes[i % 7], Math.max(1.1, 110 / r), pale); c.restore(); }
    // Two squares woven through a ring of petals.
    c.save(); c.rotate(-turn * 1.3); c.beginPath();
    for (i = 0; i < 12; i++) { s = TAU * i / 12; c.moveTo(Math.cos(s) * r * 0.3, Math.sin(s) * r * 0.3); c.quadraticCurveTo(Math.cos(s + 0.2) * r * 0.56, Math.sin(s + 0.2) * r * 0.56, Math.cos(s + 0.52) * r * 0.7, Math.sin(s + 0.52) * r * 0.7); c.quadraticCurveTo(Math.cos(s + 0.85) * r * 0.56, Math.sin(s + 0.85) * r * 0.56, Math.cos(s + 1.05) * r * 0.3, Math.sin(s + 1.05) * r * 0.3); }
    c.lineWidth = 0.9; c.strokeStyle = rgba(col.primary, a * drawn * 0.7); c.stroke(); c.restore();
    for (i = 0; i < 2; i++) { c.save(); c.rotate(turn + i * TAU / 8); s = r * 0.51 * drawn; c.lineWidth = 5; c.strokeStyle = rgba(col.primary, a * 0.15); c.strokeRect(-s, -s, s * 2, s * 2); c.lineWidth = 1.6; c.strokeStyle = i ? pale : gold; c.strokeRect(-s, -s, s * 2, s * 2); c.restore(); }
    ring(0, 0, r * 0.3, 1.8, gold, 0, end); ring(0, 0, r * 0.25, 0.8, pale, 0, end); star(0, 0, r * 0.25, 6, 2, turn * 2); glow(0, 0, r * 0.3, col.primary, a * drawn * 0.5); c.restore();
  }
  // Portals burn orange whatever the theme's own colour is.
  // A ring of flying sparks. `size(p)` is its radius, so it can open and close.
  function portal(x, y, size, ms, n, long) {
    var list = [], i; for (i = 0; i < n; i++) list.push([rnd(0, TAU), rnd(-0.06, 0.94), rnd(0.07, 0.2), rnd(0.35, 1.5), rnd(0.7, 2.3), rnd(-0.12, 0.35)]);
    add(ms, function (p) {
      var a = clamp(p / 0.05) * clamp((1 - p) / 0.12), whirl = p * ms / 260, r = size(p), i, px, py; if (r < 2) return;
      c.globalCompositeOperation = 'lighter';
      for (i = 0; i < 3; i++) { c.save(); c.translate(x, y); c.rotate(whirl * (1 + i * 0.35) + i * 2); c.scale(1, 0.975 + i * 0.012); ring(0, 0, r, [11, 4.5, 1.8][i], rgba(i > 1 ? INK.spark : INK.ember, a * [0.2, 0.55, 1][i]), 0, TAU * (0.9 - i * 0.1)); c.restore(); }
      list.forEach(function (s) {
        var q = (p - s[1]) / s[2]; if (q < 0 || q > 1) return;
        var t = s[0] + whirl, d = q * long * s[3], dir = t + 1.2 - s[5]; px = x + Math.cos(t) * r + Math.cos(dir) * d; py = y + Math.sin(t) * r + Math.sin(dir) * d + d * q * 0.45;
        var tail = long * 0.3 * (1 - q * 0.7); line([[px - Math.cos(dir) * tail, py - Math.sin(dir) * tail], [px, py]], s[4] * (1 - q * 0.6), rgba(q < 0.35 ? INK.spark : q < 0.7 ? INK.ember : INK.emberDeep, a * (1 - q)));
      });
    });
  }

  // ---- smash --------------------------------------------------------------
  function rubble(x, y, n, speed, ms, delay) {
    var list = [], i, j; for (i = 0; i < n; i++) { var t = -Math.PI / 2 + rnd(-1.15, 1.15), v = rnd(0.35, 1) * speed, pts = []; for (j = 0; j < 6; j++) pts.push([TAU * j / 6 + rnd(-0.3, 0.3), rnd(0.55, 1)]); list.push([Math.cos(t) * v, Math.sin(t) * v, rnd(4, 13), rnd(-9, 9), pts]); }
    add(ms, function (p) {
      var t = p * ms / 1000, a = clamp((1 - p) / 0.3);
      list.forEach(function (s) {
        c.save(); c.translate(x + s[0] * t, y + s[1] * t + 700 * t * t); c.rotate(s[3] * t); c.beginPath(); s[4].forEach(function (q, i) { c[i ? 'lineTo' : 'moveTo'](Math.cos(q[0]) * q[1] * s[2], Math.sin(q[0]) * q[1] * s[2]); }); c.closePath();
        c.fillStyle = rgba(INK.rock, a); c.fill(); c.lineWidth = 1.4; c.strokeStyle = rgba(col.primary, a); c.stroke(); c.restore();
      });
    }, delay);
  }
  function fist(x, y, k, a) {
    c.save(); c.translate(x, y); c.scale(k, k); c.globalAlpha = a; c.lineJoin = 'round';
    var g = c.createLinearGradient(-46, -60, 46, 34); g.addColorStop(0, INK.skinLight); g.addColorStop(0.45, INK.skin); g.addColorStop(1, INK.fistShade);
    // The forearm is round: dark at both sides, lit along the left.
    var arm = c.createLinearGradient(-50, 0, 50, 0); arm.addColorStop(0, INK.fistShade); arm.addColorStop(0.3, INK.skinLight); arm.addColorStop(0.55, INK.skin); arm.addColorStop(1, INK.fistShade);
    ['M-46-520C-46-300-52-190-46-130C-42-90-38-56-41-20L37-20C35-56 40-90 44-130C52-190 46-300 46-520Z', ART.fist].forEach(function (d, i) { c.fillStyle = i ? g : arm; c.fill(art(d)); etch(d, 2.6, INK.fistLine); });
    etch(ART.creases, 2.2, rgba(INK.fistLine, 0.85)); etch('M-24-190C-30-140-24-90-26-42M18-220C26-150 14-100 19-46M-4-150C-8-118-2-84-6-56', 1.8, rgba(INK.fistLine, 0.55)); etch('M-36 22C-34 17-30 16-27 18M-15 26C-13 21-9 20-6 22M6 26C8 21 12 20 15 22M25 21C27 17 31 17 33 19', 2, rgba(INK.white, 0.4)); c.restore();
  }
  function quake(x, y, r) {
    cracks(x, y, r, 1300, 0); cracks(x, y, r * 0.7, 1000, 60);
    add(600, function (p) { c.save(); c.translate(x, y); c.scale(1, 0.42); ring(0, 0, r * 1.5 * out(p), 12 * (1 - p), rgba(col.primary, (1 - p) * 0.8)); ring(0, 0, r * out(p), 4 * (1 - p), rgba(col.emphasis, 1 - p)); c.restore(); glow(x, y, r * 1.1 * (1 - p), col.primary, 0.8 * (1 - p)); });
  }
  // One crack from (x0, y0) to (x1, y1) with the zigzag of a lightning bolt. Each point keeps its distance from the
  // start, the way across the crack there, and how far out either lip is. `from` is where on its parent a fork starts.
  function fault(x0, y0, x1, y1, from, wide) {
    var p = jag(x0, y0, x1, y1, 0.2).filter(function (q, i) { return i % 4 === 0; }), s = 0;
    p = p.map(function (q, i) { var a = p[i - 1] || q, b = p[i + 1] || q, d = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1; s += Math.hypot(q[0] - a[0], q[1] - a[1]); return [q[0], q[1], s, (a[1] - b[1]) / d, (b[0] - a[0]) / d, rnd(0.55, 1.25), rnd(0.55, 1.25)]; });
    return { p: p, r: s, from: from, w: wide };
  }
  // `n` cracks out of one point, long and short in turn, with forks that lean the way their crack runs.
  function faults(r, n) {
    var all = [], turn = rnd(0, TAU), i, j, t, l, m, q, a, d, side, k;
    for (i = 0; i < n; i++) {
      t = turn + TAU * (i + rnd(-0.3, 0.3)) / n; l = r * (i % 2 ? rnd(0.5, 0.72) : rnd(0.8, 1.1)); m = fault(0, 0, Math.cos(t) * l, Math.sin(t) * l, 0, 1); all.push(m); k = i % 2 ? 1 : 2; side = Math.random() < 0.5 ? 1 : -1;
      for (j = 0; j < k; j++) { q = m.p[Math.round((0.18 + 0.62 * (j + rnd(0, 0.7)) / k) * 16)]; side = -side; a = t + side * rnd(0.45, 0.95); d = l * rnd(0.3, 0.5) * (1 - 0.5 * q[2] / m.r); all.push(fault(q[0], q[1], q[0] + Math.cos(a) * d, q[1] + Math.sin(a) * d, q[2], 0.8 * (1 - q[2] / m.r))); }
    }
    return all;
  }
  // Puts the cracks on one path, `w` wide at the start and closing to a point as far out as they have run.
  function gape(all, reach, w) {
    c.beginPath();
    all.forEach(function (f) {
      var tip = Math.min(f.r, reach - f.from), back = [], i, q, h, a, k; if (tip <= 1) return;
      for (i = 0; i < f.p.length; i++) {
        q = f.p[i]; if (q[2] >= tip) { a = f.p[i - 1]; k = (tip - a[2]) / (q[2] - a[2]); c.lineTo(a[0] + (q[0] - a[0]) * k, a[1] + (q[1] - a[1]) * k); break; }
        h = w * f.w * Math.pow(1 - q[2] / tip, 0.7) / 2; c[i ? 'lineTo' : 'moveTo'](q[0] + q[3] * h * q[5], q[1] + q[4] * h * q[5]); back.push([q[0] - q[3] * h * q[6], q[1] - q[4] * h * q[6]]);
      }
      while (back.length) { q = back.pop(); c.lineTo(q[0], q[1]); } c.closePath();
    });
  }
  // The ground splits at (x, y), seen from in front and above: the near lip catches the light, the far wall shows
  // and the rest is dark. The cracks run out at once, stay a moment and close again.
  function split(x, y, r) {
    var all = faults(r, 9), far = Math.max.apply(null, all.map(function (f) { return f.from + f.r; }));
    add(1150, function (p) {
      var reach = far * out(p * 1150 / 170), shut = Math.pow(clamp((p - 0.55) / 0.45), 2), w = 11 * (1 - 0.75 * shut), a = 1 - shut;
      c.translate(x, y); c.scale(1, 0.5);
      c.save(); c.translate(0.6, 3); gape(all, reach, w); c.fillStyle = rgba(col.emphasis, 0.8 * a); c.fill(); c.restore();
      gape(all, reach, w); c.fillStyle = rgba(INK.stoneDark, a); c.fill(); c.clip(); c.translate(0, w * 0.32); gape(all, reach, w); c.fillStyle = rgba(INK.black, a); c.fill();
    });
  }
  // Stone dust, low over the ground.
  function dust(x, y, r, ms, a) {
    var list = [], i, t; for (i = 0; i < 7; i++) { t = rnd(0, TAU); list.push([Math.cos(t) * r * rnd(0.3, 0.8), Math.sin(t) * r * rnd(0.1, 0.3), rnd(0.35, 0.6) * r]); }
    add(ms, function (p) { var q = out(p); list.forEach(function (d) { glow(x + d[0] * q, y + d[1] * q - 14 * p, d[2] * (0.4 + 0.8 * q), col.text, a * (1 - p) * (1 - p)); }); });
  }
  // Chips knocked out of the stone, each with a dark face and a lit one.
  function chips(x, y, n, speed, ms) {
    var list = [], i, j, t, v, m, b, pts; for (i = 0; i < n; i++) { t = -Math.PI / 2 + rnd(-1.3, 1.3); v = rnd(0.3, 1) * speed; m = 4 + i % 3; pts = []; for (j = 0; j < m; j++) { b = TAU * (j + rnd(-0.3, 0.3)) / m; pts.push([Math.cos(b) * rnd(0.55, 1), Math.sin(b) * rnd(0.4, 0.8)]); } list.push([Math.cos(t) * v, Math.sin(t) * v, i % 3 ? rnd(2, 4.5) : rnd(5, 9), rnd(-11, 11), pts]); }
    add(ms, function (p) {
      var t = p * ms / 1000, a = clamp((1 - p) / 0.3), face = function (q, i) { c[i ? 'lineTo' : 'moveTo'](q[0], q[1]); };
      list.forEach(function (s) {
        c.save(); c.translate(x + s[0] * t, y + s[1] * t + 700 * t * t); c.rotate(s[3] * t); c.scale(s[2], s[2]);
        c.beginPath(); s[4].forEach(face); c.closePath(); c.fillStyle = rgba(INK.stoneDark, a); c.fill();
        c.beginPath(); s[4].slice(0, 3).forEach(face); c.lineTo(0, 0); c.closePath(); c.fillStyle = rgba(INK.stoneLight, a); c.fill(); c.restore();
      });
    });
  }

  // ---- pictures -----------------------------------------------------------
  // `key` is a name in `ART_FILES`; null while the picture is missing.
  var pics = {}, asked = {}, hold = 0;
  function pic(key) { var p = pics[key]; return p && p.complete && p.naturalWidth ? p : null; }
  // Asks the app for the pictures of the theme in force. True while they are
  // on their way.
  function fetchArt() {
    if (window.__uiFxArtOf.indexOf(name) < 0 || asked[name] === 2) return false;
    if (!asked[name]) { asked[name] = 1; window.__uiFxAsk(name); }
    return true;
  }
  // The app's answer: the theme and its pictures as data URLs by name. They
  // are decoded first, so that the scene does not stop to do it.
  window.__uiFxArt = function (theme, art) {
    var keys = Object.keys(art), left = keys.length, done = function () { if (--left > 0) return; asked[theme] = 2; if (hold && theme === name) begin(); };
    keys.forEach(function (key) { var p = pics[key] = new Image(); p.src = art[key]; p.decode().then(done, done); });
  };
  // A picture centred on (x, y), its longer side `d`. False if there is none.
  function prop(key, x, y, d, turn, a) {
    var p = pic(key), k; if (!p) return false; k = d / Math.max(p.naturalWidth, p.naturalHeight);
    c.save(); c.translate(x, y); c.rotate(turn); c.globalAlpha *= clamp(a); c.imageSmoothingQuality = 'high';
    c.drawImage(p, -p.naturalWidth * k / 2, -p.naturalHeight * k / 2, p.naturalWidth * k, p.naturalHeight * k); c.restore(); return true;
  }
  // One angle of a turning prop: the sheet named `key` + 'Turn' holds square
  // cells in rows of 4, and `t` runs through them from 0 to 1.
  function angle(key, x, y, d, t, a) {
    var p = pic(key + 'Turn'); if (!p) return false;
    var n = p.naturalWidth / 4, all = Math.round(p.naturalHeight / n) * 4, i = Math.min(all - 1, Math.floor(clamp(t) * all));
    c.save(); c.globalAlpha *= clamp(a); c.imageSmoothingQuality = 'high'; c.drawImage(p, i % 4 * n, Math.floor(i / 4) * n, n, n, x - d / 2, y - d / 2, d, d); c.restore(); return true;
  }
  // A prop that turns to the front while `t` goes from 0 to 1; the sharper
  // still then fades in over the last angle.
  function arrive(key, x, y, d, t, a) {
    if (!pic(key)) return false; var over = clamp((t - 1) / 0.3);
    if (over < 1 && !angle(key, x, y, d, t, a)) over = 1;
    if (over > 0) prop(key, x, y, d, 0, a * over); return true;
  }
  // A band of light running up a square picture as `q` goes from 0 to 1. Dark
  // parts stay dark, so it lights the edges and seams.
  var spare = null;
  function shine(key, x, y, d, q, hex) {
    var p = pic(key), s, g, m = 400 - 480 * q; if (!p || !(q > 0 && q < 1)) return;
    if (!spare) { spare = document.createElement('canvas'); spare.width = spare.height = 320; }
    s = spare.getContext('2d'); g = s.createLinearGradient(0, m - 80, 0, m + 80); g.addColorStop(0, INK.black); g.addColorStop(0.5, hex); g.addColorStop(1, INK.black);
    s.globalCompositeOperation = 'copy'; s.drawImage(p, 0, 0, 320, 320); s.globalCompositeOperation = 'multiply'; s.fillStyle = g; s.fillRect(0, 0, 320, 320); s.globalCompositeOperation = 'destination-in'; s.drawImage(p, 0, 0, 320, 320);
    c.save(); c.globalCompositeOperation = 'lighter'; c.drawImage(spare, x - d / 2, y - d / 2, d, d); c.restore();
  }

  // ---- shield -------------------------------------------------------------
  // The picture is lit evenly, so it can turn; the light over it stays put.
  function metal(p, r, turn) {
    var g; c.imageSmoothingQuality = 'high';
    c.save(); c.rotate(turn); c.drawImage(p, -r, -r, r * 2, r * 2); c.restore();
    // Overlay keeps the paint's colour and deepens it, as light on metal does.
    var was = c.globalCompositeOperation; c.globalCompositeOperation = 'overlay'; c.beginPath(); c.arc(0, 0, r * 0.985, 0, TAU);
    g = c.createLinearGradient(-r * 0.35, -r, r * 0.35, r); g.addColorStop(0, rgba(INK.white, 0.3)); g.addColorStop(0.45, rgba(INK.black, 0.1)); g.addColorStop(1, rgba(INK.black, 0.75)); c.fillStyle = g; c.fill();
    g = c.createRadialGradient(0, -r * 0.38, 0, 0, -r * 0.38, r * 0.55); g.addColorStop(0, rgba(INK.white, 0.85)); g.addColorStop(1, rgba(INK.white, 0)); c.fillStyle = g; c.fill();
    c.globalCompositeOperation = was;
  }
  // The shield swinging round to face the front: 12 angles in rows of 4. The
  // disc fills 0.766 of a cell in the last one.
  function swing(p, x, y, r, t, a) {
    var i = Math.min(11, Math.floor(t * 12)), n = p.naturalWidth / 4, d = r / 0.766;
    c.save(); c.imageSmoothingQuality = 'high'; c.globalAlpha *= a; c.drawImage(p, i % 4 * n, Math.floor(i / 4) * n, n, n, x - d, y - d, d * 2, d * 2); c.restore();
  }
  function shield(x, y, r, turn, lean, a) {
    var p = pic('shield');
    c.save(); c.translate(x, y); c.rotate(lean); c.scale(1, 1 - Math.abs(lean) * 0.55); c.globalAlpha *= a;
    if (p) { metal(p, r, turn); c.restore(); return; }
    var bands = [[1, INK.shieldRed], [0.8, INK.shieldSteel], [0.61, INK.shieldRed], [0.42, INK.shieldBlue]], i, g;
    // A shallow dome: each band darkens towards its outer edge.
    bands.forEach(function (b) { var R = r * b[0]; g = c.createRadialGradient(-R * 0.25, -R * 0.3, R * 0.1, 0, 0, R); g.addColorStop(0, b[1]); g.addColorStop(0.8, b[1]); g.addColorStop(1, INK.shieldLine); c.fillStyle = b[1]; c.beginPath(); c.arc(0, 0, R, 0, TAU); c.fill(); var was = c.globalAlpha; c.globalAlpha = was * 0.6; c.fillStyle = g; c.fill(); c.globalAlpha = was; ring(0, 0, R, Math.max(0.6, r * 0.014), rgba(INK.shieldLine, 0.75)); ring(0, 0, R - r * 0.016, Math.max(0.4, r * 0.007), rgba(INK.white, 0.28)); });
    c.save(); c.rotate(turn); c.beginPath(); for (i = 0; i < 10; i++) { var t = TAU * i / 10 - TAU / 4, d = r * (i % 2 ? 0.153 : 0.4); c[i ? 'lineTo' : 'moveTo'](Math.cos(t) * d, Math.sin(t) * d); } c.closePath(); c.fillStyle = INK.shieldStar; c.fill();
    // Each point of the star is folded along its middle.
    for (i = 0; i < 5; i++) { var m = TAU * i / 5 - TAU / 4; c.beginPath(); c.moveTo(0, 0); c.lineTo(Math.cos(m) * r * 0.4, Math.sin(m) * r * 0.4); c.lineTo(Math.cos(m + TAU / 10) * r * 0.153, Math.sin(m + TAU / 10) * r * 0.153); c.closePath(); c.fillStyle = rgba(INK.shieldLine, 0.24); c.fill(); }
    // Turned metal, and scuffs from use.
    if (r > 60) { for (i = 1; i < 22; i++) ring(0, 0, r * (0.42 + i * 0.026), 0.5, i % 2 ? rgba(INK.white, 0.09) : rgba(INK.shieldLine, 0.16)); for (i = 0; i < 16; i++) { var u = i * 2.4, e = r * (0.3 + (i * 37 % 64) / 100); line([[Math.cos(u) * e, Math.sin(u) * e], [Math.cos(u + 0.09) * (e + r * 0.05), Math.sin(u + 0.09) * (e + r * 0.05)]], 0.8, i % 3 ? rgba(INK.white, 0.32) : rgba(INK.shieldLine, 0.5)); } } c.restore();
    // The shine: wedges that stay put while the disc turns.
    for (i = 0; i < 4; i++) { var wide = i % 2 ? 0.16 : 0.36; c.save(); c.rotate(i * Math.PI / 2 - 0.8); for (var w = 0; w < 6; w++) { c.beginPath(); c.moveTo(0, 0); c.arc(0, 0, r, -wide * (1 - w / 6), wide * (1 - w / 6)); c.closePath(); c.fillStyle = rgba(INK.white, 0.05); c.fill(); } c.restore(); }
    ring(0, 0, r * 0.985, Math.max(1, r * 0.03), rgba(INK.steelEdge, 0.75), -2.6, -0.7); c.restore();
  }
  // A red cape caught by the wind, hanging from (x, y) behind the hammer.
  function cape(x, y, w, h, t, a) {
    c.save(); c.translate(x, y); c.globalAlpha *= a;
    var N = 14, at = function (u, v) { return [w * (u - 0.5) * (0.45 + 0.75 * v) + Math.sin(v * 4 - t * 5 + u * 3) * w * 0.09 * v, h * v + Math.sin(u * 9 + t * 4) * h * 0.035 * v]; }, i, q;
    c.beginPath(); for (i = 0; i <= N; i++) { q = at(0, i / N); c[i ? 'lineTo' : 'moveTo'](q[0], q[1]); } for (i = 0; i <= N; i++) { q = at(i / N, 1); c.lineTo(q[0], q[1]); } for (i = N; i >= 0; i--) { q = at(1, i / N); c.lineTo(q[0], q[1]); } c.closePath();
    var g = c.createLinearGradient(0, 0, 0, h); g.addColorStop(0, INK.capeDark); g.addColorStop(0.35, INK.cape); g.addColorStop(1, INK.capeDark); c.fillStyle = g; c.fill();
    for (var f = 1; f < 8; f++) { var pts = []; for (i = 0; i <= N; i++) pts.push(at(f / 8 + Math.sin(f * 5) * 0.03, i / N)); line(pts, w * 0.05, f % 2 ? rgba(INK.capeDark, 0.55) : rgba(INK.capeLight, 0.3)); }
    c.restore();
  }
  function clang(x, y, delay, size) {
    add(420, function (p) { ring(x, y, 8 + size * out(p), 4 * (1 - p), rgba(col.emphasis, 1 - p)); glow(x, y, size * 0.8 * (1 - p), INK.white, 0.8 * (1 - p)); }, delay); sparks(burst(x, y, 20, 380, 600, 2.4), 480, INK.clang, INK.white, delay);
  }
  // Throws the shield along `pts`; each leg takes `leg` ms and rings on landing.
  function hurl(pts, r, leg, delay) {
    var n = pts.length - 1;
    add(leg * n, function (p) {
      for (var g = 5; g >= 0; g--) { var q = clamp(p - g * 0.011) * n, i = Math.min(n - 1, Math.floor(q)), f = q - i, a = pts[i], b = pts[i + 1]; shield(a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, r, q * 12, 0.5, g ? 0.13 : 1); }
    }, delay);
    pts.slice(1, -1).forEach(function (q, i) { clang(q[0], q[1], delay + leg * (i + 1), 46); });
  }
  // The shock of a blow on the shield: its own rings run outwards as clean lines, with short strokes thrown off.
  function shock(x, y, r, delay) {
    add(620, function (p) {
      var a = clamp((1 - p) / 0.6), i, q, t, d, l;
      [[1, col.primary, 8], [0.8, col.emphasis, 4.5], [0.62, col.primary, 3.5]].forEach(function (b, i) { q = clamp((p - i * 0.05) / (1 - i * 0.05)); if (q > 0) ring(x, y, r * b[0] * (0.3 + 0.7 * out(q)), b[2] * Math.pow(1 - q, 1.3) + 0.2, rgba(b[1], (1 - q) * 1.4)); });
      for (i = 0; i < 10; i++) { t = TAU * (i + 0.5) / 10 - TAU / 4; d = r * (0.55 + 0.72 * out(p)); l = d + (i % 2 ? 9 : 17) * (1 - p); line([[x + Math.cos(t) * d, y + Math.sin(t) * d], [x + Math.cos(t) * l, y + Math.sin(t) * l]], 2, rgba(i % 2 ? col.primary : col.emphasis, a)); }
    }, delay);
    add(150, function (p) { glow(x, y, r * 0.75, INK.white, 0.75 * (1 - p)); }, delay);
  }
  // The shield flying flat, seen from a little above. `tip` is how open the disc looks, 0 to 1.
  function disc(x, y, r, spin, tip, bank) {
    var p = pic('shield'); c.save(); c.translate(x, y); c.rotate(bank);
    c.beginPath(); c.ellipse(0, r * 0.1, r, r * tip, 0, 0, TAU); c.fillStyle = INK.steelDeep; c.fill(); c.lineWidth = Math.max(1, r * 0.03); c.strokeStyle = INK.steelLight; c.stroke();
    c.scale(1, tip); if (p) metal(p, r, spin); else shield(0, 0, r, spin, 0, 1); c.restore();
  }
  // Thrown from the hand into the screen, the shield hits (x, y) and glances off, back towards you.
  function toss(x, y) {
    var side = x < W / 2 ? 1 : -1, hit = 170, r = 31, hand = [Math.min(W * 0.45, 230) * side, H + 60 - y], off = [-side * ((side > 0 ? x : W - x) + 170), -210];
    // Where it is after `ms`, and how large: nearer is larger, and faster across the screen.
    var at = function (ms) {
      var g = (ms - hit) / 330, k, f; if (ms < hit) { k = 1 / (0.36 + 0.64 * ms / hit); f = (k - 1) / (1 / 0.36 - 1); return [x + hand[0] * f, y + hand[1] * f, k]; }
      k = 1 / (1 - 0.5 * g); return [x + off[0] * (k - 1), y + off[1] * (k - 1) + 26 * Math.sin(Math.PI * clamp(g)), k];
    };
    shock(x, y, 104, hit);
    add(500, function (p) {
      var ms = p * 500, n = at(ms), one = [], two = [], i, m, q, to, d, w, end;
      // The path it cut through the air: two bands that narrow and fade behind it.
      for (i = 0; i <= 8; i++) { m = Math.max(ms < hit ? 0 : hit, ms - i * 11); q = at(m); to = at(m + 4); d = Math.hypot(to[0] - q[0], to[1] - q[1]) || 1; w = r * q[2] * 0.8 * (1 - i / 8) / d; end = q; one.push([q[0], q[1], (q[1] - to[1]) * w, (to[0] - q[0]) * w]); two.unshift([q[0], q[1], (to[1] - q[1]) * w, (q[0] - to[0]) * w]); }
      if (Math.hypot(n[0] - end[0], n[1] - end[1]) > 2) [[1, col.primary, 0.6], [0.5, col.emphasis, 0.55]].forEach(function (b) {
        var g = c.createLinearGradient(n[0], n[1], end[0], end[1]); g.addColorStop(0, rgba(b[1], b[2])); g.addColorStop(0.5, rgba(b[1], b[2] * 0.3)); g.addColorStop(1, rgba(b[1], 0));
        c.beginPath(); one.concat(two).forEach(function (q, i) { c[i ? 'lineTo' : 'moveTo'](q[0] + q[2] * b[0], q[1] + q[3] * b[0]); }); c.closePath(); c.fillStyle = g; c.fill();
      });
      disc(n[0], n[1], r * n[2], ms / 38, ms < hit ? 0.42 + 0.3 * ms / hit : 0.72 - 0.34 * clamp((ms - hit) / 150), side * (ms < hit ? -0.35 : 0.4));
    });
    sparks(burst(x, y, 24, 500, 600, 2.6), 480, INK.clang, INK.white, hit);
  }

  // ---- claw ---------------------------------------------------------------
  function rake(x, y, len, angle, n, ms, delay) {
    add(ms, function (p) {
      c.save(); c.translate(x, y); c.rotate(angle); var a = p < 0.4 ? 1 : (1 - p) / 0.6;
      for (var i = 0; i < n; i++) {
        var o = (i - (n - 1) / 2), cut = out((p - i * 0.025) / 0.2), l = len * (1 - Math.abs(o) * 0.13), s = -l / 2, e = s + l * cut, w = len * 0.028 * (1 - p * 0.6), Y = o * len * 0.13, bow = len * 0.07; if (cut <= 0) continue;
        [[2.8, col.primary, 0.3], [1, col.primary, 1], [0.38, INK.white, 1]].forEach(function (k) { c.beginPath(); c.moveTo(s, Y); c.quadraticCurveTo((s + e) / 2, Y - w * k[0] - bow, e, Y); c.quadraticCurveTo((s + e) / 2, Y + w * k[0] - bow, s, Y); c.fillStyle = rgba(k[1], a * k[2]); c.fill(); });
      }
      c.restore();
    }, delay);
  }
  // The panther helmet over broad shoulders. `open` lifts the eyelids; `charge`
  // (0 to 1) runs a band of light up through the lines of the suit.
  // `t` turns the picture of it to the front.
  function panther(x, y, k, open, charge, a, t) {
    c.save(); c.translate(x, y); c.scale(k, k); c.globalAlpha *= a; c.lineJoin = 'round';
    if (pic('panther')) {
      glow(0, 0, 125, col.primary, 0.5); prop('fangs', 0, 92 + 14 * (1 - out((t - 1) / 0.5)), 128, 0, (t - 1) / 0.4);
      arrive('panther', 0, 0, 200, t, 1); if (t > 1.3) { shine('panther', 0, 0, 200, charge, col.primary); shine('panther', 0, 0, 200, charge, col.primary); } c.restore(); return;
    }
    var g = c.createLinearGradient(0, 40, 0, 148); g.addColorStop(0, INK.pantherDark); g.addColorStop(0.45, INK.pantherMid); g.addColorStop(1, rgba(INK.pantherDark, 0)); c.fillStyle = g; c.fill(art(ART.bust));
    var edge = c.createLinearGradient(0, 60, 0, 140); edge.addColorStop(0, rgba(INK.vibranium, 0.75)); edge.addColorStop(1, rgba(INK.vibranium, 0)); etch(ART.bust, 1.1, edge);
    glow(0, -10, 105, col.primary, 0.28);
    g = c.createLinearGradient(-50, -70, 42, 70); g.addColorStop(0, INK.pantherLight); g.addColorStop(0.36, INK.pantherMid); g.addColorStop(1, INK.pantherDark); c.fillStyle = g; c.fill(art(ART.helm));
    // Light from the upper left on the forehead, cheekbones and chin.
    c.save(); c.clip(art(ART.helm)); c.save(); c.scale(1, 0.55); glow(-26, -84, 40, INK.vibranium, 0.3); glow(-38, 32, 26, INK.vibranium, 0.26); glow(38, 32, 22, INK.vibranium, 0.14); glow(-10, 102, 24, INK.vibranium, 0.2); c.restore(); c.restore();
    var run = c.createLinearGradient(0, 150, 0, -80), at = clamp(charge); run.addColorStop(0, rgba(col.primary, 0)); run.addColorStop(clamp(at - 0.22), rgba(col.primary, 0)); run.addColorStop(at, rgba(col.primary, charge > 0 && charge < 1 ? 1 : 0)); run.addColorStop(clamp(at + 0.06), rgba(col.primary, 0));
    for (var s = -1; s < 2; s += 2) {
      c.save(); c.scale(s, 1);
      etch(ART.collar, 1, rgba(INK.vibranium, 0.32)); etch(ART.plates, 2.6, rgba(INK.pantherDark, 0.9)); etch(ART.plates, 0.9, rgba(INK.vibranium, 0.8));
      c.fillStyle = INK.vibranium; c.fill(art(ART.fangs)); c.fillStyle = INK.pantherDark; c.fill(art(ART.brow)); etch(ART.brow, 0.8, rgba(INK.vibranium, 0.55));
      etch(ART.collar, 5, run); etch(ART.plates, 4, run); etch(ART.plates, 1.2, run);
      c.save(); c.translate(0, -5); c.scale(1, Math.max(0.03, open)); c.translate(0, 5); glow(29, -5, 34, col.primary, 0.75 * open); c.fillStyle = INK.eyeWhite; c.fill(art(ART.eye)); etch(ART.eye, 1.2, rgba(col.primary, 0.9)); c.restore(); c.restore();
    }
    c.fillStyle = INK.pantherDark; c.fill(art(ART.nose)); etch(ART.nose, 0.9, rgba(INK.vibranium, 0.8)); etch(ART.helm, 1.5, rgba(INK.vibranium, 0.9)); c.restore();
  }

  // ---- tide ---------------------------------------------------------------
  // A ribbon of water along an arc: dark body, pale threads, curling foam.
  function ribbon(x, y, r, from, len, wide, a, t) {
    var N = Math.max(8, Math.ceil(len * 14)), i, k, at = function (u, o) { var s = from + len * u, d = r + o * wide * Math.sin(Math.PI * Math.min(1, u * 1.08)) + Math.sin(u * 15 + t * 9) * wide * 0.09; return [x + Math.cos(s) * d, y + Math.sin(s) * d]; };
    c.lineCap = c.lineJoin = 'round'; c.beginPath(); for (i = 0; i <= N; i++) { k = at(i / N, 0.5); c[i ? 'lineTo' : 'moveTo'](k[0], k[1]); } for (i = N; i >= 0; i--) { k = at(i / N, -0.5); c.lineTo(k[0], k[1]); } c.closePath();
    var g = c.createRadialGradient(x, y, Math.max(0, r - wide / 2), x, y, r + wide / 2); g.addColorStop(0, rgba(INK.deepWater, a * 0.85)); g.addColorStop(0.6, rgba(col.primary, a * 0.9)); g.addColorStop(1, rgba(INK.foam, a)); c.fillStyle = g; c.fill();
    [-0.32, -0.12, 0.1, 0.28].forEach(function (o, j) { var pts = []; for (i = 0; i <= N; i++) pts.push(at(i / N, o + Math.sin(i / N * 9 + j * 2 + t * 6) * 0.05)); line(pts, j % 2 ? 1.1 : 2, rgba(j % 2 ? INK.white : col.emphasis, a * 0.8)); });
    for (i = 2; i <= N; i += 2) { k = at(i / N, 0.52); var s = from + len * i / N, m = wide * 0.13 * (0.6 + 0.5 * Math.sin(i * 2.3)) * Math.sin(Math.PI * Math.min(1, i / N)); ring(k[0], k[1], m, 1.8, rgba(INK.white, a), s - 1.9, s + 2.1); c.fillStyle = rgba(INK.white, a * 0.9); c.beginPath(); c.arc(k[0] + Math.cos(s) * m * 1.9, k[1] + Math.sin(s) * m * 1.9, Math.max(0.6, m * 0.24), 0, TAU); c.fill(); }
  }
  function scales(x, y, k, a, t) {
    for (var j = 0; j < 5; j++) for (var i = 0; i < 6; i++) { var X = x - i * k * 2 + (j & 1) * k, Y = y + j * k * 0.62, f = a * clamp(1.15 - Math.hypot(i / 5, j / 4)) * (0.75 + 0.25 * Math.sin(t * 1.4 - i * 0.8 - j)); if (f <= 0) continue; for (var q = 0; q < 3; q++) ring(X, Y, k * (0.96 - q * 0.29), 1.2, rgba(q ? col.primary : col.emphasis, f), 0.32, Math.PI - 0.32); }
  }
  function splash(x, y, n, speed, ms, delay) {
    var list = burst(x, y, n, speed, 900, 4.4); add(ms, function (p) { var t = p * ms / 1000; list.forEach(function (s) { var l = clamp(1 - p / s.life); if (!l) return; c.fillStyle = rgba(s.r > 2.6 ? INK.white : col.emphasis, l); c.beginPath(); c.arc(s.x + s.vx * t, s.y + (s.vy - 120) * t + s.g * t * t / 2, s.r * (0.4 + 0.6 * l), 0, TAU); c.fill(); }); }, delay);
  }

  // ---- ink --------------------------------------------------------------
  function rush(x, y, inner, outer, n, ms, delay) {
    var made = -1, set = [];
    add(ms, function (p) {
      var step = Math.floor(p * ms / 80), a = p < 0.6 ? 1 : (1 - p) / 0.4, i;
      if (step !== made) { made = step; set = []; for (i = 0; i < n; i++) set.push([TAU * (i + rnd(0, 0.9)) / n, inner * rnd(0.85, 1.7), rnd(0.003, 0.018)]); }
      c.fillStyle = rgba(col.primary, a * 0.92); c.beginPath();
      set.forEach(function (s) {
        c.moveTo(x + Math.cos(s[0]) * s[1], y + Math.sin(s[0]) * s[1]);
        c.lineTo(x + Math.cos(s[0] - s[2]) * outer, y + Math.sin(s[0] - s[2]) * outer); c.lineTo(x + Math.cos(s[0] + s[2]) * outer, y + Math.sin(s[0] + s[2]) * outer);
      });
      c.fill();
    }, delay);
  }
  function impact(x, y, r, ms) {
    var shape = [], dots = [], i;
    for (i = 0; i < 26; i++) shape.push([TAU * i / 26 + rnd(-0.05, 0.05), i % 2 ? rnd(0.52, 0.62) : rnd(0.86, 1.18)]);
    for (i = 0; i < 40; i++) dots.push([(i % 8 - 3.5) * 6, (Math.floor(i / 8) - 2) * 6]);
    add(ms || 420, function (p) {
      var k = r * back(p * (ms || 420) / 126), a = clamp((1 - p) / 0.35), trace = function (m) {
        c.beginPath(); shape.forEach(function (s, i) { c[i ? 'lineTo' : 'moveTo'](x + Math.cos(s[0]) * s[1] * k * m, y + Math.sin(s[0]) * s[1] * k * m); }); c.closePath();
      };
      trace(1); c.fillStyle = rgba(col.surface, a); c.fill(); c.lineJoin = 'miter'; c.lineWidth = 3.4; c.strokeStyle = rgba(col.primary, a); c.stroke();
      trace(0.66); c.lineWidth = 2.2; c.strokeStyle = rgba(col.emphasis, a); c.stroke();
      c.fillStyle = rgba(col.primary, a * 0.8); dots.forEach(function (d) { c.beginPath(); c.arc(x + d[0] * k / r, y + d[1] * k / r, Math.max(0.2, 1.9 - Math.hypot(d[0], d[1]) / 16), 0, TAU); c.fill(); });
    });
  }

  // ---- petals -----------------------------------------------------------
  function petal(x, y, s, turn, flip, a) {
    c.save(); c.translate(x, y); c.rotate(turn); c.scale(1, 0.35 + 0.65 * Math.abs(flip));
    var g = c.createLinearGradient(-s, 0, s, 0); g.addColorStop(0, rgba(col.primary, a)); g.addColorStop(1, rgba(col.petal, a));
    c.fillStyle = g; c.beginPath(); c.moveTo(-s, 0); c.bezierCurveTo(-s * 0.5, -s * 0.9, s * 0.5, -s * 0.85, s, -s * 0.22);
    c.lineTo(s * 0.72, 0); c.lineTo(s, s * 0.22); c.bezierCurveTo(s * 0.5, s * 0.85, -s * 0.5, s * 0.9, -s, 0); c.fill(); c.restore();
  }
  function scatter(x, y, n, speed, ms, wide) {
    var list = [];
    for (var i = 0; i < n; i++) { var a = rnd(0, TAU), v = rnd(0.25, 1) * speed; list.push({ x: x + (wide ? rnd(-0.2, 1.1) * W : 0), y: y + (wide ? rnd(-0.7, 0) * H : 0), vx: wide ? rnd(-90, -20) : Math.cos(a) * v, vy: wide ? rnd(160, 420) : Math.sin(a) * v - 50, s: rnd(5, wide ? 12 : 10), r: rnd(0, TAU), w: rnd(-4, 4), f: rnd(0, TAU) }); }
    add(ms, function (p) {
      var t = p * ms / 1000, drag = wide ? t : (1 - Math.exp(-2.6 * t)) / 2.6;
      list.forEach(function (l) { petal(l.x + l.vx * drag + Math.sin(t * 3 + l.f) * 14, l.y + l.vy * drag + (wide ? 0 : 55 * t * t), l.s, l.r + l.w * t, Math.cos(t * 5 + l.f), clamp((1 - p) / 0.45) * 0.95); });
    });
  }

  // ---- aura -------------------------------------------------------------
  // `tints` colours the flame from its edge to its middle.
  function flare(x, y, wide, tall, n, ms, tints) {
    var list = []; tints = tints || [col.warm, col.primary, col.emphasis];
    for (var i = 0; i < n; i++) list.push({ o: rnd(-1, 1), at: rnd(0, 0.55), l: rnd(0.3, 0.5), r: rnd(0.07, 0.2), f: rnd(0, TAU) });
    add(ms, function (p) {
      c.globalCompositeOperation = 'lighter';
      list.forEach(function (s) {
        var q = (p - s.at) / s.l; if (q < 0 || q > 1) return;
        var edge = Math.abs(s.o), px = x + s.o * wide * (1 - q * 0.75) + Math.sin(q * 7 + s.f) * wide * 0.09, py = y - out(q) * tall * (1 - edge * 0.55);
        var size = wide * s.r * (1.25 - q) * 1.5, hex = tints[edge > 0.62 ? 0 : edge > 0.3 ? 1 : 2];
        // Stretched upwards, so the glow reads as flame and not as smoke.
        c.save(); c.translate(px, py); c.scale(1, 2.4); glow(0, 0, size, hex, 0.5 * Math.sin(Math.PI * q)); c.restore();
      });
      if (tints[0] === col.warm) ring(x, y, wide * (0.4 + out(p * 1.4) * 1.9), 7 * (1 - p), rgba(col.primary, (1 - clamp(p * 1.4)) * 0.8));
      glow(x, y, wide * 0.8 * (1 - p), tints[1], 0.9 * (1 - p));
    });
  }

  // ---- blade ------------------------------------------------------------
  function slash(x, y, len, angle, ms, delay) {
    add(ms, function (p) {
      var cut = out(p / 0.28), a = p < 0.35 ? 1 : (1 - p) / 0.65, w = len * 0.055 * (1 - p * 0.75), s = -len / 2, e = s + len * cut;
      c.save(); c.translate(x, y); c.rotate(angle); c.shadowColor = col.primary; c.shadowBlur = 16;
      c.beginPath(); c.moveTo(s, 0); c.quadraticCurveTo((s + e) / 2, -w * 2 - len * 0.04, e, 0); c.quadraticCurveTo((s + e) / 2, w * 0.25 - len * 0.04, s, 0);
      c.fillStyle = rgba(col.primary, a); c.fill(); c.shadowBlur = 0;
      c.beginPath(); c.moveTo(s, 0); c.quadraticCurveTo((s + e) / 2, -w * 0.9 - len * 0.04, e, 0); c.quadraticCurveTo((s + e) / 2, -len * 0.042, s, 0);
      c.fillStyle = rgba(INK.moon, a); c.fill(); c.restore();
    }, delay);
  }

  // ---- ink ----------------------------------------------------------------
  // The comic sound "DON!", brushed on as thick strokes.
  function shout(x, y, k, tilt, a) {
    c.save(); c.translate(x, y); c.rotate(tilt); c.transform(1, 0, -0.16, 1, 0, 0); c.scale(k, k); c.lineCap = 'butt'; c.lineJoin = 'miter';
    [[30, col.primary], [22, col.surface], [13, col.emphasis]].forEach(function (s) { etch(ART.don, s[0], rgba(s[1], a)); }); c.restore();
  }
  function halftone(x, y, far, gap, dot, a, t) {
    c.fillStyle = rgba(col.primary, a); c.beginPath();
    for (var j = 0; j * gap < far; j++) for (var i = 0; i * gap < far; i++) { var X = i * gap + (j & 1) * gap / 2, Y = j * gap, d = Math.hypot(X, Y) / far, r = dot * (1 - d) * (1 + 0.12 * Math.sin(t * 2 - d * 7)); if (r > 0.3) { c.moveTo(x - X + r, y + Y); c.arc(x - X, y + Y, r, 0, TAU); } }
    c.fill();
  }

  // ---- blossom --------------------------------------------------------------
  function flower(x, y, s, turn, a) {
    c.save(); c.translate(x, y); c.rotate(turn); var i, g = c.createRadialGradient(0, 0, 0, 0, 0, s); g.addColorStop(0, rgba(col.primary, a)); g.addColorStop(0.45, rgba(col.petal, a)); g.addColorStop(1, rgba(col.primary, a * 0.85)); c.fillStyle = g; c.scale(s / 20, s / 20);
    for (i = 0; i < 5; i++) { c.rotate(TAU / 5); c.fill(art(ART.petal)); etch(ART.petal, 0.7, rgba(col.emphasis, a * 0.5)); }
    for (i = 0; i < 7; i++) { c.rotate(TAU / 7); line([[0, 0], [0, -7]], 0.7, rgba(col.emphasis, a)); c.fillStyle = rgba(INK.pollen, a); c.beginPath(); c.arc(0, -7.6, 1.2, 0, TAU); c.fill(); } c.restore();
  }
  // A branch reaching in from the top right; `grow` 0..1 draws it and opens the flowers.
  function branch(x, y, k, grow, a, t) {
    var limbs = [[0, 10, -60, 6, -112, 34, -178, 30, 7], [-58, 14, -84, 42, -92, 70, -128, 92, 4], [-112, 30, -138, 14, -152, -2, -178, -10, 3.2], [-22, 10, -30, 40, -26, 62, -44, 84, 3.4]], sway = Math.sin(t * 0.8) * 0.02;
    c.save(); c.translate(x, y); c.rotate(sway); c.scale(k, k); c.lineCap = 'round'; c.globalAlpha *= a;
    limbs.forEach(function (l, n) {
      var q = clamp(grow * 1.8 - (n ? 0.35 + n * 0.1 : 0)); if (!q) return; for (var i = 0; i < 16 * q; i++) { var u = i / 16, v = Math.min(q, (i + 1) / 16), f = function (w, o) { var m = 1 - w; return m * m * m * l[o] + 3 * m * m * w * l[o + 2] + 3 * m * w * w * l[o + 4] + w * w * w * l[o + 6]; }; line([[f(u, 0), f(u, 1)], [f(v, 0), f(v, 1)]], l[8] * (1 - u * 0.72), INK.bark); }
    });
    [[-34, 8, 13], [-70, 20, 17], [-104, 32, 13], [-146, 30, 18], [-178, 30, 12], [-90, 62, 14], [-126, 92, 16], [-150, 2, 13], [-178, -8, 10], [-44, 84, 15], [-28, 46, 11], [-108, 84, 9]].forEach(function (f, i) { var q = back((grow - 0.35 - i * 0.03) / 0.3); if (grow > 0.35 + i * 0.03) flower(f[0], f[1], f[2] * q, i * 1.3 + Math.sin(t + i) * 0.08, 1); });
    c.restore();
  }
  function moon(x, y, r, a) { glow(x, y, r * 2.4, INK.moonGlow, a * 0.35); c.fillStyle = rgba(INK.moon, a); c.beginPath(); c.arc(x, y, r, 0, TAU); c.fill(); [[-0.3, -0.2, 0.2], [0.28, 0.1, 0.15], [-0.05, 0.42, 0.12], [0.2, -0.45, 0.09]].forEach(function (m) { c.fillStyle = rgba(INK.crater, a * 0.55); c.beginPath(); c.arc(x + m[0] * r, y + m[1] * r, m[2] * r, 0, TAU); c.fill(); }); }

  // ---- energy ---------------------------------------------------------------
  function orb(x, y, r, a, t) {
    if (r < 1) return; c.save(); c.globalCompositeOperation = 'lighter'; glow(x, y, r * 2.5, col.primary, a * 0.6); glow(x, y, r * 1.35, col.emphasis, a); glow(x, y, r * 0.95, INK.white, a); glow(x, y, r * 0.7, INK.white, a);
    for (var i = 0; i < 4; i++) { c.save(); c.translate(x, y); c.rotate(t * (i % 2 ? 5 : -4) + i * 1.4); c.scale(1, 0.34); ring(0, 0, r * (1.25 + i * 0.13), 1.6, rgba(i % 2 ? INK.white : col.primary, a * 0.8), 0, 4.2); c.restore(); } c.restore();
  }
  // Lines of light rushing into a point.
  function gather(x, y, far, n, ms, delay) {
    var list = []; for (var i = 0; i < n; i++) list.push([rnd(0, TAU), rnd(0, 0.65), rnd(0.2, 0.35), rnd(0.5, 1), rnd(0.8, 2.4)]);
    add(ms, function (p) { c.globalCompositeOperation = 'lighter'; list.forEach(function (s) { var q = (p - s[1]) / s[2]; if (q < 0 || q > 1) return; var d = far * s[3] * (1 - q * q) + 10, e = d + far * 0.16 * (1 - q * 0.6), X = Math.cos(s[0]), Y = Math.sin(s[0]); line([[x + X * d, y + Y * d], [x + X * e, y + Y * e]], s[4], rgba(q > 0.5 ? INK.white : col.primary, Math.sin(Math.PI * q))); }); }, delay);
  }
  // A beam from (x0,y0) to (x1,y1): soft body, white core, rippling edge.
  function beam(x0, y0, x1, y1, wide, ms, delay) {
    var len = Math.hypot(x1 - x0, y1 - y0), turn = Math.atan2(y1 - y0, x1 - x0);
    add(ms, function (p) {
      var l = len * out(p / 0.22), w = wide * (p < 0.6 ? 1 + 0.09 * Math.sin(p * 150) : Math.pow((1 - p) / 0.4, 1.5)); c.translate(x0, y0); c.rotate(turn); c.globalCompositeOperation = 'lighter';
      var g = c.createLinearGradient(0, -w * 1.25, 0, w * 1.25); [[0, 0], [0.3, 0.3], [0.5, 0.75], [0.7, 0.3], [1, 0]].forEach(function (k) { g.addColorStop(k[0], rgba(col.primary, k[1])); }); c.fillStyle = g; c.fillRect(0, -w * 1.25, l + w * 0.4, w * 2.5);
      [[1, col.primary, 0.6], [0.8, col.emphasis, 0.85], [0.52, INK.white, 1]].forEach(function (b, n) {
        var h = w * b[0] / 2; c.beginPath(); c.moveTo(0, -h * 0.5); for (var i = 1; i <= 26; i++) c.lineTo(l * i / 26, -h * (1 + 0.05 * Math.sin(i * 0.9 - p * 90 + n))); c.arc(l, 0, h, -TAU / 4, TAU / 4); for (i = 26; i > 0; i--) c.lineTo(l * i / 26, h * (1 + 0.05 * Math.sin(i * 1.1 - p * 90 + n))); c.lineTo(0, h * 0.5); c.closePath(); c.fillStyle = rgba(b[1], b[2]); c.fill();
      });
    }, delay);
  }

  // ---- blade: sun and sword ------------------------------------------------
  function sun(x, y, r, a, grow) {
    c.save(); c.globalAlpha *= a; var g = c.createLinearGradient(x, y - r, x, y + r); g.addColorStop(0, INK.sunTop); g.addColorStop(0.55, col.primary); g.addColorStop(1, INK.sunLow); c.fillStyle = g; c.beginPath(); c.arc(x, y, r, 0, TAU); c.fill();
    // Mist cuts the lower half into bands, as on an old print.
    c.globalCompositeOperation = 'destination-out'; for (var i = 0; i < 5; i++) { var h = r * (0.035 + i * 0.022), Y = y + r * (0.18 + i * 0.17); c.fillStyle = INK.black; c.beginPath(); c.ellipse(x + Math.sin(i * 2 + grow) * r * 0.2, Y, r * 1.2, h, 0, 0, TAU); c.fill(); } c.restore();
  }
  function katana(x, y, k, turn, a, glint) {
    c.save(); c.translate(x, y); c.rotate(turn); c.scale(k, k); c.globalAlpha *= a; var g = c.createLinearGradient(0, -7, 0, 7); g.addColorStop(0, INK.bladeSpine); g.addColorStop(0.42, INK.bladeMid); g.addColorStop(0.5, INK.white); g.addColorStop(1, INK.bladeEdge); c.fillStyle = g; c.fill(art(ART.edge)); etch(ART.temper, 0.9, rgba(INK.temper, 0.8)); etch(ART.edge, 0.7, rgba(INK.white, 0.7));
    c.fillStyle = INK.hilt; c.fill(art(ART.hilt)); etch(ART.cord, 1.5, col.primary); c.fillStyle = col.emphasis; c.beginPath(); c.ellipse(0, 0, 3.4, 13, 0, 0, TAU); c.fill(); c.fillRect(-78, -6, 5, 12);
    if (glint > 0 && glint < 1) { c.globalCompositeOperation = 'lighter'; var X = 10 + 205 * glint; glow(X, -6, 26, INK.white, 1); line([[X - 26, -6], [X + 26, -6]], 1.2, INK.white); line([[X, -30], [X, 18]], 1.2, INK.white); } c.restore();
  }

  // ---- leaf ---------------------------------------------------------------
  function spiral(x, y, r, turns, turn, width, style) {
    c.beginPath(); for (var i = 0, n = turns * 26; i <= n; i++) { var u = i / n, t = turn + u * turns * TAU; c[i ? 'lineTo' : 'moveTo'](x + Math.cos(t) * r * u, y + Math.sin(t) * r * u); }
    c.lineWidth = width; c.lineCap = 'round'; c.strokeStyle = style; c.stroke();
  }
  // A ball of spinning wind: a pale core inside many tilted, racing threads.
  function whirl(x, y, r, a, t) {
    if (r < 1) return; c.save(); c.globalCompositeOperation = 'lighter'; glow(x, y, r * 2.1, INK.chakra, a * 0.55); glow(x, y, r * 1.12, INK.chakra, a); glow(x, y, r * 0.62, INK.white, a);
    c.translate(x, y); ring(0, 0, r, Math.max(1, r * 0.05), rgba(INK.chakraPale, a * 0.7));
    for (var i = 0; i < 11; i++) { c.save(); c.rotate(i * 0.57 + t * (i % 2 ? 1.1 : -0.8)); c.scale(1, 0.16 + (i % 5) * 0.17); ring(0, 0, r * (0.55 + (i % 4) * 0.14), Math.max(0.8, r * 0.035), rgba(i % 3 ? INK.white : INK.chakraPale, a * 0.75), t * 9 + i, t * 9 + i + 2.6); c.restore(); }
    c.restore();
  }
  // Nine tails of flame fanning out from (x, y).
  function tails(x, y, k, grow, a, t) {
    for (var n = 0; n < 9; n++) {
      var i = [0, 8, 1, 7, 2, 6, 3, 5, 4][n], g = back(clamp(grow * 1.5 - Math.abs(i - 4) * 0.09)), dir = -Math.PI / 2 + (i - 4) * 0.4, len = k * (250 - Math.abs(i - 4) * 12) * g, left = [], right = [], j; if (len < 4) continue;
      for (j = 0; j <= 18; j++) {
        var u = j / 18, bend = Math.sin(u * 4.2 + t * 2.4 + i * 1.7) * 30 * u - (i - 4) * 17 * u * u, w = 21 * Math.pow(Math.sin(Math.PI * Math.min(1, 0.12 + u * 0.88)), 0.75), px = x + Math.cos(dir) * len * u - Math.sin(dir) * bend * k, py = y + Math.sin(dir) * len * u + Math.cos(dir) * bend * k;
        left.push([px - Math.sin(dir) * w * k, py + Math.cos(dir) * w * k]); right.unshift([px + Math.sin(dir) * w * k, py - Math.cos(dir) * w * k]);
      }
      var f = c.createRadialGradient(x, y, 0, x, y, len); f.addColorStop(0, rgba(INK.foxShade, a)); f.addColorStop(0.5, rgba(INK.foxDark, a)); f.addColorStop(0.82, rgba(INK.fox, a)); f.addColorStop(1, rgba(INK.foxTip, a));
      c.beginPath(); left.concat(right).forEach(function (q, m) { c[m ? 'lineTo' : 'moveTo'](q[0], q[1]); }); c.closePath(); c.fillStyle = f; c.fill(); c.lineWidth = 1.5; c.strokeStyle = rgba(INK.foxDark, a * 0.9); c.stroke();
    }
  }
  function fox(x, y, k, open, a) {
    c.save(); c.translate(x, y); c.scale(k, k); c.globalAlpha *= a; c.lineJoin = c.lineCap = 'round';
    glow(0, 0, 130, col.primary, 0.5); var g = c.createLinearGradient(0, -100, 0, 80); g.addColorStop(0, INK.foxTip); g.addColorStop(0.4, INK.fox); g.addColorStop(1, INK.foxDark); etch(ART.fox, 9, rgba(INK.foxShade, 0.75)); c.fillStyle = g; c.fill(art(ART.fox)); etch(ART.fox, 2, INK.foxShade);
    for (var s = -1; s < 2; s += 2) {
      c.save(); c.scale(s, 1); c.fillStyle = INK.foxDark; c.fill(art(ART.foxEar)); c.fillStyle = INK.black; c.fill(art(ART.foxRim)); etch(ART.foxFur, 1.8, rgba(INK.foxDark, 0.9));
      c.save(); c.translate(34, -6); c.scale(1, Math.max(0.04, open)); c.translate(-34, 6); glow(34, -7, 30, INK.foxEye, 0.7 * open); c.fillStyle = INK.foxEye; c.fill(art(ART.foxEye)); c.fillStyle = INK.black; c.beginPath(); c.ellipse(34, -7, 2.3, 9, 0.2, 0, TAU); c.fill(); c.restore();
      etch(ART.foxGrin, 2.4, INK.black); c.fillStyle = INK.tooth; c.fill(art(ART.foxFang)); c.restore();
    }
    c.fillStyle = INK.black; c.fill(art(ART.foxNose)); c.restore();
  }
  function shuriken(x, y, r, turn, a) {
    c.save(); c.translate(x, y); c.rotate(turn); c.globalAlpha *= a;
    for (var i = 0; i < 4; i++) { c.rotate(TAU / 4); c.fillStyle = INK.steelLight; c.beginPath(); c.moveTo(0, 0); c.lineTo(r * 0.24, -r * 0.24); c.lineTo(0, -r); c.closePath(); c.fill(); c.fillStyle = INK.steelDark; c.beginPath(); c.moveTo(0, 0); c.lineTo(-r * 0.24, -r * 0.24); c.lineTo(0, -r); c.closePath(); c.fill(); }
    c.fillStyle = INK.black; c.beginPath(); c.arc(0, 0, r * 0.11, 0, TAU); c.fill(); ring(0, 0, r * 0.15, 1, INK.steelBright); c.restore();
  }
  function leaflet(x, y, s, turn, flip, a) { c.save(); c.translate(x, y); c.rotate(turn); c.scale(s / 12 * (0.3 + 0.7 * Math.abs(flip)), s / 12); c.fillStyle = rgba(flip > 0 ? INK.leaf : INK.leafDark, a); c.fill(art(ART.leaflet)); etch('M0-10V13', 0.9, rgba(INK.leafDark, a)); c.restore(); }
  // Leaves thrown outwards on a spiral wind.
  function gust(x, y, n, far, ms, delay) {
    var list = []; for (var i = 0; i < n; i++) list.push([rnd(0, TAU), rnd(0.3, 1), rnd(6, 12), rnd(-6, 6), rnd(0, TAU)]);
    add(ms, function (p) { list.forEach(function (l) { var d = far * l[1] * out(p), t = l[0] + p * 3.2; leaflet(x + Math.cos(t) * d, y + Math.sin(t) * d * 0.8 + 60 * p * p, l[2], l[4] + l[3] * p, Math.cos(p * 9 + l[4]), clamp((1 - p) / 0.4)); }); }, delay);
  }

  // ---- curse --------------------------------------------------------------
  function sphere(x, y, r, hue, a, t) {
    if (r < 1) return; c.save(); c.globalCompositeOperation = 'lighter'; glow(x, y, r * 2.6, hue, a * 0.55); glow(x, y, r * 1.3, hue, a); glow(x, y, r * 0.75, INK.white, a);
    c.translate(x, y); for (var i = 0; i < 5; i++) { c.save(); c.rotate(i * 1.3 + t * (i % 2 ? 3 : -2)); c.scale(1, 0.3 + i * 0.1); ring(0, 0, r * (1.1 + i * 0.11), 1.5, rgba(i % 2 ? INK.white : hue, a * 0.8), t * 5 + i, t * 5 + i + 3.4); c.restore(); } c.restore();
  }
  // Streaks of starlight flying out of the middle: the inside of the void.
  function starfall(x, y, n, ms) {
    var far = Math.hypot(W, H) * 0.6, list = [], i; for (i = 0; i < n; i++) list.push([rnd(0, TAU), rnd(0, 1), rnd(0.6, 1.5), rnd(0.6, 2)]);
    add(ms, function (p) {
      var a = clamp(p / 0.12) * clamp((1 - p) / 0.14); c.fillStyle = rgba(INK.void, a * 0.93); c.fillRect(0, 0, W, H); c.globalCompositeOperation = 'lighter';
      list.forEach(function (s, k) { var q = (s[1] + p * s[2] * 1.6) % 1, d = far * q * q, e = far * Math.pow(Math.max(0, q - 0.05), 2), X = Math.cos(s[0]), Y = Math.sin(s[0]); line([[x + X * e, y + Y * e], [x + X * d, y + Y * d]], s[3] * (0.3 + q), rgba(k % 4 ? INK.white : col.primary, a * q * 0.85)); });
      for (i = 0; i < 4; i++) { var z = (i / 4 + p * 0.7) % 1; ring(x, y, far * z * z, 1.2, rgba(col.emphasis, a * 0.35 * (1 - z))); }
    });
  }
  // Bright eyes under white lashes.
  function gaze(x, y, k, open, a) {
    c.save(); c.translate(x, y); c.scale(k, k); c.globalAlpha *= a; c.lineCap = 'round';
    for (var s = -1; s < 2; s += 2) {
      c.save(); c.scale(s, 1); etch(ART.gazeBrow, 6, INK.silkBlue);
      c.save(); c.translate(0, 4); c.scale(1, Math.max(0.04, open)); c.translate(0, -4); glow(37, 0, 62, INK.hollowBlue, 0.75 * open); c.fillStyle = INK.silk; c.fill(art(ART.gaze)); c.save(); c.clip(art(ART.gaze));
      var g = c.createRadialGradient(37, -3, 1, 37, -3, 16); g.addColorStop(0, INK.white); g.addColorStop(0.35, INK.plasma); g.addColorStop(0.75, INK.hollowBlue); g.addColorStop(1, INK.void); c.fillStyle = g; c.beginPath(); c.arc(37, -3, 16, 0, TAU); c.fill();
      for (var i = 0; i < 18; i++) { var t = TAU * i / 18; line([[37 + Math.cos(t) * 5, -3 + Math.sin(t) * 5], [37 + Math.cos(t) * (i % 2 ? 14 : 11), -3 + Math.sin(t) * (i % 2 ? 14 : 11)]], 0.8, rgba(i % 3 ? INK.white : INK.hollowBlue, 0.75)); }
      c.fillStyle = INK.void; c.beginPath(); c.arc(37, -3, 4.2, 0, TAU); c.fill(); c.fillStyle = INK.white; c.beginPath(); c.arc(s > 0 ? 32 : 42, -8, 2.6, 0, TAU); c.fill(); c.restore(); etch(ART.gazeLid, 3.4, INK.white); etch(ART.gazeLash, 1.8, INK.white); c.restore(); c.restore();
    }
    c.restore();
  }
  // Black lightning with a red edge.
  function rift(x, y, r, n, ms, delay) {
    var list = [], made = -1;
    add(ms, function (p) {
      var step = Math.floor(p * ms / 90), a = clamp((1 - p) / 0.5), i, t; if (step !== made) { made = step; list = []; for (i = 0; i < n; i++) { t = TAU * i / n + rnd(-0.3, 0.3); list.push(jag(x, y, x + Math.cos(t) * r * rnd(0.55, 1.1), y + Math.sin(t) * r * rnd(0.55, 1.1), 0.24)); } }
      c.lineJoin = 'round'; glow(x, y, r * 0.9 * (1 - p), INK.hollowRed, 0.7 * a); list.forEach(function (l) { line(l, 11, rgba(INK.hollowRed, a * 0.25)); line(l, 5.5, rgba(INK.hollowRed, a)); line(l, 3, rgba(INK.black, a)); }); glow(x, y, 26 * (1 - p), INK.white, a);
    }, delay);
  }

  // A whirlpool seen from above, its hole a little to one side. What does not change is worked out once: which ring of
  // the funnel each pixel lies on. A frame then only turns the rings, the inner ones faster, and lets them slide down.
  // `t` is the time in seconds, `turn` where it starts. Without them it only does a little of the work ahead, and
  // says whether some is left.
  var funnel = null;
  function whirlpool(t, turn) {
    var n = 152, i, j, k;
    if (!funnel) {
      // Threads of light: noise that is rough across the flow and drawn out along it.
      var grain = new Float32Array(32768), tint = new Float32Array(771), wave = new Float32Array(1024);
      [[4, 2, 0.24], [9, 3, 0.3], [16, 4, 0.28], [32, 5, 0.18]].forEach(function (l) {
        // Chance values on a coarse grid, joined up smoothly along the flow first and then across it.
        var rows = l[0], cols = l[1], lines = [], seed, u, v, a, b;
        for (j = 0; j < rows; j++) { lines.push(new Float32Array(256)); for (seed = [], k = 0; k < cols; k++) seed.push(Math.random()); for (i = 0; i < 256; i++) { u = i * cols / 256; k = u | 0; u -= k; u *= u * (3 - 2 * u); lines[j][i] = seed[k] + (seed[(k + 1) % cols] - seed[k]) * u; } }
        for (j = 0; j < 128; j++) { v = j * rows / 128; k = v | 0; v -= k; v *= v * (3 - 2 * v); a = lines[k]; b = lines[(k + 1) % rows]; for (i = 0; i < 256; i++) grain[j * 256 + i] += l[2] * (a[i] + (b[i] - a[i]) * v); }
      });
      // From black through blue-violet to almost white.
      var part = function (hex) { var v = parseInt(hex.slice(1), 16); return [v >> 16, (v >> 8) & 255, v & 255]; }, dark = part(INK.void), blue = part(INK.hollowBlue), violet = part(INK.hollowPurple);
      for (i = 0; i < 257; i++) for (k = 0; k < 3; k++) { var h = i / 256, mid = (blue[k] * 0.62 + violet[k] * 0.38) * (k === 1 ? 0.84 : 1), low = dark[k] + (mid - dark[k]) * 0.17 * clamp(h / 0.05); tint[i * 3 + k] = h < 0.62 ? low + (mid - low) * h / 0.62 : mid + (255 - mid) * (h - 0.62) / 0.38 * 0.85; }
      for (i = 0; i < 1024; i++) wave[i] = Math.cos(TAU * i / 1024);
      var cv = document.createElement('canvas'), z = cv.getContext('2d'); cv.width = cv.height = n;
      funnel = { cv: cv, z: z, img: z.createImageData(n, n), grain: grain, tint: tint, wave: wave, next: 0, of: [[], [], [], [], [], [], [], []] }; if (t === undefined) return true;
    }
    var f = funnel, P = f.of, stop = t === undefined ? Math.min(n, f.next + 8) : n;
    for (j = f.next; j < stop; j++) for (i = 0; i < n; i++) {
      var X = (i + 0.5) / n * 2 - 1, Y = (j + 0.5) / n * 2 - 1, R = Math.sqrt(X * X + Y * Y), cx = 0, cy = 0; if (R >= 1) continue;
      // The rings do not share a centre: the further down, the closer to the hole.
      for (k = 0; k < 5; k++) { cx = 0.2 * (1 - R); cy = 0.17 * (1 - R); R = Math.sqrt((X - cx) * (X - cx) + (Y - cy) * (Y - cy)); }
      var lip = clamp((R - 0.145) / 0.05); lip *= lip * (3 - 2 * lip);
      // Its place in the picture, angle, ring, how far the lanes lag behind there, speed, and how much mist, thread and dark it gets.
      [(j * n + i) * 4, (Math.atan2(Y - cy, X - cx) / TAU + 1) * 1024, 118 * Math.pow(R, 0.8) + 512, 4096 - 420 * Math.log(Math.max(R, 0.05)), 520 + 460 * (1 - R) * (1 - R),
        lip * Math.pow(clamp((1 - R) / 0.62), 1.35), lip * Math.pow(clamp((1 - R) / 0.8), 0.9), 0.93 * Math.pow(clamp((1 - R) / 0.42), 1.5)].forEach(function (v, q) { P[q].push(v); });
    }
    f.next = j; if (t === undefined) return j < n;
    if (P[0].push) P = f.of = P.map(function (list) { return new Float32Array(list); });
    var d = f.img.data, G = f.grain, T = f.tint, V = f.wave, N = P[0].length;
    for (i = 0; i < N; i++) {
      var U = P[1][i] + t * P[4][i] + turn, deep = (P[2][i] + t * 9 - U / 32) * 4, w = deep | 0, x = (U >> 2) & 255, g = G[((w & 127) << 8) | x]; g += (G[((w + 1 & 127) << 8) | x] - g) * (deep - w);
      // A broad lane of mist and one of bright threads wind down side by side.
      var lane = 0.5 + 0.5 * V[(U + P[3][i]) & 1023], other = 0.5 + 0.5 * V[(U + P[3][i] + 430) & 1023], s = g * 2.6 - 0.9, m = P[5][i] * lane * lane * (0.42 + 0.36 * g); s = s < 0 ? 0 : s > 1.2 ? 1.2 : s;
      var light = m + P[6][i] * (s * s * (0.2 + 0.8 * other) + 0.08), e = P[0][i], c3 = (light > 1 ? 256 : light * 256 | 0) * 3, all = P[7][i] + light * 0.6; m *= 60;
      d[e] = T[c3] + m; d[e + 1] = T[c3 + 1] + m; d[e + 2] = T[c3 + 2]; d[e + 3] = all > 1 ? 255 : all * 255;
    }
    f.z.putImageData(f.img, 0, 0); return f.cv;
  }
  // The whirlpool opens at (x, y), turns, and drains into its own hole.
  function drain(x, y, wide, ms) {
    var from = rnd(0, 1024), r = wide / 2;
    add(ms, function (p) {
      var shut = Math.pow(clamp((p - 0.74) / 0.26), 2), s = r * (0.3 + 0.7 * out(p / 0.24)) * (1 - 0.95 * shut), off = r * (1 - shut);
      c.translate(x - 0.2 * off, y - 0.143 * off); c.rotate(-0.3); c.scale(1, 0.84); c.globalAlpha = clamp(p * 14) * clamp((1 - p) / 0.05); c.imageSmoothingQuality = 'high';
      c.drawImage(whirlpool(p * ms / 1000 + 0.7 * shut, from), -s, -s, s * 2, s * 2);
    });
  }

  // ---- shadow -------------------------------------------------------------
  function pool(x, y, wide, a, t) {
    c.save(); c.translate(x, y); c.scale(1, 0.26); glow(0, 0, wide * 1.25, col.primary, a * 0.7); c.fillStyle = rgba(INK.shade, a * 0.96); c.beginPath(); for (var i = 0; i <= 40; i++) { var u = TAU * i / 40, d = wide * (1 + 0.05 * Math.sin(u * 5 + t * 3) + 0.03 * Math.sin(u * 9 - t * 4)); c[i ? 'lineTo' : 'moveTo'](Math.cos(u) * d, Math.sin(u) * d); } c.closePath(); c.fill(); c.lineWidth = 3; c.strokeStyle = rgba(col.primary, a); c.stroke(); c.restore();
  }
  // A soldier made of shadow. `up` 0 to 1 lifts it out of the floor at y.
  function knight(x, y, k, up, a, lit, plume) {
    if (up <= 0) return; c.save(); c.beginPath(); c.rect(0, 0, W, y + 5 * k); c.clip(); c.translate(x, y + 235 * k * (1 - up) - 112 * k); c.scale(k, k); c.globalAlpha *= a; c.lineJoin = 'round';
    glow(0, -30, 110, col.primary, 0.42); var g = c.createLinearGradient(0, -100, 0, 118); g.addColorStop(0, INK.shadeLight); g.addColorStop(0.35, INK.shade); g.addColorStop(1, INK.shade);
    [ART.knightCape, ART.knightBody, ART.knightHelm].concat(plume ? [ART.knightPlume] : []).forEach(function (d) { c.fillStyle = g; c.fill(art(d)); etch(d, 4, rgba(col.primary, 0.25)); etch(d, 1.4, rgba(col.primary, 0.95)); });
    for (var s = -1; s < 2; s += 2) { c.save(); c.scale(s, 1); etch(ART.knightPlates, 1.2, rgba(col.emphasis, 0.5)); if (lit) { glow(10, -67, 20, col.emphasis, lit); c.fillStyle = rgba(INK.white, lit); c.fill(art(ART.knightEye)); } c.restore(); }
    c.fillStyle = INK.shadeLight; c.fill(art(ART.knightSword)); etch(ART.knightSword, 1.2, col.emphasis); c.restore();
  }
  // A game-like message window that unfolds, fills its bar and folds away.
  function notice(x, y, w, h, label, ms, delay) {
    add(ms, function (p) {
      var o = out(p / 0.12) * clamp((1 - p) / 0.1), tall = h * clamp(o * 1.6 - 0.6) + 3, wide = w * clamp(o * 1.6), i; c.translate(x, y); if (wide < 2) return;
      c.fillStyle = rgba(INK.shade, 0.92); c.fillRect(-wide / 2, -tall / 2, wide, tall); var g = c.createLinearGradient(0, -tall / 2, 0, tall / 2); g.addColorStop(0, rgba(col.emphasis, 0.28)); g.addColorStop(1, rgba(col.primary, 0.1)); c.fillStyle = g; c.fillRect(-wide / 2, -tall / 2, wide, tall);
      c.lineWidth = 6; c.strokeStyle = rgba(col.emphasis, 0.18); c.strokeRect(-wide / 2, -tall / 2, wide, tall); c.lineWidth = 1.4; c.strokeStyle = col.emphasis; c.strokeRect(-wide / 2, -tall / 2, wide, tall);
      [-1, 1].forEach(function (s) { line([[s * (wide / 2 + 7), -tall / 2 + 12], [s * (wide / 2 + 7), tall / 2 - 12]], 2, col.emphasis); }); if (o < 0.98) return;
      c.textAlign = 'center'; c.textBaseline = 'middle'; c.font = '700 ' + Math.round(h * 0.3) + 'px ' + col.font; c.fillStyle = INK.white; c.fillText(label, 0, -h * 0.14);
      var fill = out((p - 0.2) / 0.4), b = w * 0.72; c.fillStyle = rgba(col.emphasis, 0.2); c.fillRect(-b / 2, h * 0.18, b, 6); c.fillStyle = col.emphasis; c.fillRect(-b / 2, h * 0.18, b * fill, 6); glow(-b / 2 + b * fill, h * 0.18 + 3, 16, INK.white, 0.9 * (1 - clamp((p - 0.6) / 0.1))); for (i = 1; i < 10; i++) { c.fillStyle = INK.shade; c.fillRect(-b / 2 + b * i / 10 - 1, h * 0.18, 2, 6); }
    }, delay);
  }

  // ---- voyage -------------------------------------------------------------
  function sea(level, t, a) {
    [[INK.seaPale, 0, 15, 0.016], [INK.sea, 24, 18, 0.013], [INK.seaDeep, 58, 20, 0.011]].forEach(function (l, n) {
      var y = function (x) { return level + l[1] + Math.sin(x * l[3] + t * (1.5 + n * 0.5) + n * 2) * l[2] + Math.sin(x * l[3] * 2.7 - t * 2) * l[2] * 0.3; }, x;
      c.beginPath(); c.moveTo(0, H); for (x = 0; x <= W + 12; x += 12) c.lineTo(x, y(x)); c.lineTo(W, H); c.closePath(); c.fillStyle = rgba(l[0], a); c.fill(); c.beginPath(); for (x = 0; x <= W + 12; x += 12) c[x ? 'lineTo' : 'moveTo'](x, y(x)); c.lineWidth = 3.4; c.lineJoin = 'round'; c.strokeStyle = rgba(INK.foam, a * 0.9); c.stroke();
      c.beginPath(); for (x = 0; x <= W; x += 58) { var f = x + ((t * 26 * (n + 1)) % 58); c.moveTo(f, y(f) + 14); c.quadraticCurveTo(f + 13, y(f) + 8, f + 27, y(f) + 14); } c.lineWidth = 1.6; c.strokeStyle = rgba(INK.foam, a * 0.5); c.stroke();
    });
  }
  function hat(x, y, k, tilt, a) {
    c.save(); c.translate(x, y); c.rotate(tilt); c.scale(k, k); c.globalAlpha *= a; c.lineJoin = 'round'; var g = c.createLinearGradient(-60, 0, 60, 0); g.addColorStop(0, INK.straw); g.addColorStop(0.35, INK.strawPale); g.addColorStop(1, INK.strawDark);
    c.fillStyle = g; c.beginPath(); c.ellipse(0, 8, 66, 15, 0, 0, TAU); c.fill(); c.lineWidth = 1.8; c.strokeStyle = INK.strawLine; c.stroke();
    for (var i = 1; i < 4; i++) { c.beginPath(); c.ellipse(0, 8, 66 - i * 6, 15 - i * 2.2, 0, 0, TAU); c.lineWidth = 0.7; c.strokeStyle = rgba(INK.strawLine, 0.5); c.stroke(); }
    c.fillStyle = g; c.fill(art(ART.crown)); etch(ART.weave, 0.7, rgba(INK.strawLine, 0.55)); c.fillStyle = INK.band; c.fill(art(ART.band)); etch(ART.crown, 1.8, INK.strawLine); c.restore();
  }
  function ship(x, y, k, t, a) {
    c.save(); c.translate(x, y + Math.sin(t * 2.2) * 5); c.rotate(Math.sin(t * 1.7) * 0.05); c.scale(k, k); c.globalAlpha *= a; c.lineJoin = c.lineCap = 'round';
    [[-46, -112], [22, -150]].forEach(function (m) { line([[m[0], 0], [m[0], m[1]]], 6, INK.barkDark); line([[m[0], 0], [m[0], m[1]]], 3, INK.bark); });
    c.beginPath(); c.moveTo(22, -150); c.quadraticCurveTo(36, -158 + Math.sin(t * 7) * 4, 50, -148); c.lineTo(50, -134); c.quadraticCurveTo(36, -142 + Math.sin(t * 7) * 4, 22, -134); c.closePath(); c.fillStyle = INK.band; c.fill();
    [[-46, -56, 0.72], [22, -78, 1.05]].forEach(function (s) { c.save(); c.translate(s[0], s[1]); c.scale(s[2], s[2]); var g = c.createLinearGradient(-44, 0, 44, 0); g.addColorStop(0, INK.sailShade); g.addColorStop(0.4, INK.sail); g.addColorStop(1, INK.sailShade); c.fillStyle = g; c.fill(art(ART.sail)); etch(ART.sail, 1.8, INK.strawLine); etch(ART.seams, 0.8, rgba(INK.strawLine, 0.35)); c.restore(); });
    hat(24, -78, 0.4, 0, 1); var h = c.createLinearGradient(0, -18, 0, 44); h.addColorStop(0, INK.leather); h.addColorStop(1, INK.barkDark); c.fillStyle = h; c.fill(art(ART.hull)); etch(ART.planks, 1.2, rgba(INK.barkDark, 0.8)); etch(ART.hull, 2, INK.barkDark); c.fillStyle = INK.pollen; [-50, -20, 10, 40].forEach(function (o) { c.beginPath(); c.arc(o, 16, 4, 0, TAU); c.fill(); }); etch('M-104-14L-86 0H84L112-18', 4, INK.pollen); c.restore();
  }
  function coins(x, y, n, speed, ms, delay) {
    var list = []; for (var i = 0; i < n; i++) { var t = -Math.PI / 2 + rnd(-0.9, 0.9), v = rnd(0.45, 1) * speed; list.push([Math.cos(t) * v, Math.sin(t) * v, rnd(6, 11), rnd(7, 15), rnd(0, TAU)]); }
    add(ms, function (p) { var t = p * ms / 1000, a = clamp((1 - p) / 0.25); list.forEach(function (l) { var f = Math.cos(t * l[3] + l[4]); c.save(); c.translate(x + l[0] * t, y + l[1] * t + 560 * t * t); c.scale(Math.max(0.12, Math.abs(f)), 1); c.fillStyle = rgba(INK.goldDark, a); c.beginPath(); c.arc(1.5, 0, l[2], 0, TAU); c.fill(); c.fillStyle = rgba(INK.pollen, a); c.beginPath(); c.arc(0, 0, l[2], 0, TAU); c.fill(); ring(0, 0, l[2] * 0.68, 1.2, rgba(INK.goldDark, a)); c.restore(); }); }, delay);
  }
  // An arm that stretches from (x0, y0) to the tap and snaps back.
  function stretch(x0, y0, x, y, ms) {
    var len = Math.hypot(x - x0, y - y0), dir = Math.atan2(y - y0, x - x0);
    add(ms, function (p) {
      var r = p < 0.28 ? Math.pow(p / 0.28, 1.6) : p < 0.5 ? 1 : 1 - Math.pow((p - 0.5) / 0.5, 0.7), l = len * r, w = p < 0.28 ? 0 : Math.sin(p * 46) * 15 * (1 - p), i, pts = []; c.translate(x0, y0); c.rotate(dir); c.lineCap = 'round'; c.lineJoin = 'round';
      for (i = 0; i <= 24; i++) pts.push([l * i / 24, Math.sin(Math.PI * i / 24) * w]); line(pts, 25, INK.tanLine); line(pts, 20, INK.tan); line(pts.map(function (q) { return [q[0], q[1] - 4]; }), 5, INK.tanPale);
      c.translate(l, 0); c.scale(1.25, 1.25); c.fillStyle = INK.tan; c.fill(art(ART.punch)); etch(ART.punch, 2, INK.tanLine); etch(ART.knuckles, 1.5, INK.tanLine);
    });
  }
  // A wall of water crossing the screen in direction d.
  function swell(d, ms) {
    add(ms, function (p) {
      var a = clamp((1 - p) / 0.25), front = W * (-0.1 + 1.6 * p), long = W * 0.95, top = function (u) { return H - H * 0.62 * Math.pow(Math.sin(Math.PI * Math.min(1, u * 0.62)), 1.4) ; }, i; if (d < 0) { c.translate(W, 0); c.scale(-1, 1); }
      [[1, INK.seaPale], [0.9, INK.sea], [0.74, INK.seaDeep]].forEach(function (l, n) { c.beginPath(); c.moveTo(front - long, H); for (i = 0; i <= 30; i++) { var u = i / 30; c.lineTo(front - long + long * u, H - (H - top(u)) * l[0] + Math.sin(u * 16 + p * 14 + n) * 7); } c.bezierCurveTo(front + 40, H - H * 0.62 * l[0], front + 74, H - H * 0.46 * l[0], front + 34, H - H * 0.38 * l[0]); c.bezierCurveTo(front + 26, H - H * 0.46 * l[0], front - 34, H - H * 0.44 * l[0], front - 38, H - H * 0.26 * l[0]); c.quadraticCurveTo(front - 30, H * 0.94, front + 50, H); c.closePath(); c.fillStyle = rgba(l[1], a * 0.92); c.fill(); if (!n) { c.lineWidth = 6; c.lineJoin = 'round'; c.strokeStyle = rgba(INK.foam, a); c.stroke(); } });
    });
  }

  // ---- wall ---------------------------------------------------------------
  function rampart(y, a) {
    c.save(); c.globalAlpha *= a; var g = c.createLinearGradient(0, y, 0, H), i, j; g.addColorStop(0, INK.stone); g.addColorStop(1, INK.stoneDark); c.fillStyle = g; c.fillRect(0, y, W, H - y + 60);
    c.beginPath(); for (j = 0; y + j * 30 < H; j++) { c.moveTo(0, y + 16 + j * 30); c.lineTo(W, y + 16 + j * 30); for (i = 0; i * 62 < W + 62; i++) { c.moveTo(i * 62 - (j & 1) * 31, y + 16 + j * 30); c.lineTo(i * 62 - (j & 1) * 31, y + 46 + j * 30); } } c.lineWidth = 1.6; c.strokeStyle = rgba(INK.stoneLine, 0.7); c.stroke();
    c.fillStyle = INK.stoneLight; c.fillRect(0, y - 8, W, 16); c.fillStyle = rgba(INK.stoneLine, 0.8); c.fillRect(0, y + 8, W, 4); c.restore();
  }
  // A skinless giant looking over the wall. (x, y) is its chin.
  function giant(x, y, k, a, lit) {
    c.save(); c.translate(x, y); c.scale(k, k); c.globalAlpha *= a; c.lineJoin = c.lineCap = 'round'; var g = c.createRadialGradient(-22, -84, 8, 0, -50, 100), i; g.addColorStop(0, INK.fleshPale); g.addColorStop(0.45, INK.flesh); g.addColorStop(1, INK.fleshDark);
    c.fillStyle = INK.fleshDark; c.fill(art(ART.giantNeck)); c.fillStyle = g; c.fill(art(ART.giant)); etch(ART.giant, 2.4, INK.fleshLine); c.fillStyle = INK.fleshLine; c.fill(art(ART.giantMouth));
    for (i = -5; i <= 5; i++) { var t = 6.4 * i, e = Math.abs(i) * 0.7; c.fillStyle = i % 2 ? INK.tooth : INK.toothShade; c.fillRect(t - 2.8, -7 + e * 0.4, 5.6, 15 - e); c.fillRect(t - 2.8, 10, 5.6, 14 - e); }
    for (var s = -1; s < 2; s += 2) { c.save(); c.scale(s, 1); etch(ART.giantMuscle, 5, rgba(INK.fleshPale, 0.35)); etch(ART.giantMuscle, 1.8, rgba(INK.fleshLine, 0.85)); c.fillStyle = INK.black; c.fill(art(ART.giantSocket)); glow(28, -54, 17, INK.sparkGold, lit); c.fillStyle = rgba(INK.white, lit); c.beginPath(); c.arc(28, -54, 3.2, 0, TAU); c.fill(); c.restore(); }
    c.fillStyle = INK.black; c.fill(art(ART.giantNose)); c.restore();
  }
  function grip(x, y, k, up, a) {
    c.save(); c.translate(x, y + 46 * k * (1 - up)); c.scale(k, k); c.globalAlpha *= a * clamp(up * 3); for (var i = 0; i < 4; i++) { var h = [30, 36, 34, 26][i]; c.beginPath(); c.arc(i * 17 - 25, h - 8, 7.6, 0, Math.PI); c.lineTo(i * 17 - 32.6, -8); c.arc(i * 17 - 25, -8, 7.6, Math.PI, TAU); c.closePath(); c.fillStyle = i % 2 ? INK.flesh : INK.fleshDark; c.fill(); c.lineWidth = 2; c.strokeStyle = INK.fleshLine; c.stroke(); line([[i * 17 - 28, 4], [i * 17 - 22, 4]], 1.6, INK.fleshPale); line([[i * 17 - 26, -9], [i * 17 - 26, h - 9]], 2, rgba(INK.fleshPale, 0.45)); } c.restore();
  }
  function steam(x, y, wide, tall, n, ms, delay, thick) {
    var list = []; for (var i = 0; i < n; i++) list.push([rnd(-1, 1), rnd(0, 0.5), rnd(0.35, 0.5), rnd(0.5, 1), rnd(0, TAU)]);
    add(ms, function (p) { list.forEach(function (s) { var q = (p - s[1]) / s[2]; if (q <= 0 || q >= 1) return; glow(x + s[0] * wide * (0.6 + q * 0.7) + Math.sin(q * 4 + s[4]) * 18, y - tall * s[3] * out(q), 34 + 70 * q, INK.steam, (thick || 0.5) * Math.sin(Math.PI * q)); }); }, delay);
  }
  // A steel cable: fires, bites, holds and reels in.
  function cable(x0, y0, x, y, ms, delay) {
    var len = Math.hypot(x - x0, y - y0), dir = Math.atan2(y - y0, x - x0);
    add(ms, function (p) {
      var head = out(p / 0.16), tail = Math.pow(clamp((p - 0.5) / 0.4), 2), a = clamp((1 - p) / 0.15), shake = p > 0.16 ? Math.sin(p * 90) * 7 * Math.pow(1 - p, 4) : 0, pts = [], i; c.translate(x0, y0); c.rotate(dir);
      for (i = 0; i <= 20; i++) { var u = tail + (head - tail) * i / 20; pts.push([len * u, Math.sin(Math.PI * u) * shake]); } line(pts, 4, rgba(INK.stoneLine, a * 0.7)); line(pts, 1.8, rgba(INK.steelBright, a)); c.translate(len * head, 0); c.fillStyle = rgba(INK.steelLight, a); c.fill(art(ART.hook)); etch(ART.hook, 1, rgba(INK.steelDeep, a));
    }, delay);
    steam(x0, y0 - 6, 34, 60, 5, 700, delay, 0.4); sparks(burst(x, y, 12, 260, 500, 2), 420, INK.sparkGold, INK.white, (delay || 0) + ms * 0.16);
  }
  function bird(x, y, s, flap, a) { c.beginPath(); c.moveTo(x - s, y - s * 0.5 * flap); c.quadraticCurveTo(x - s * 0.4, y - s * 0.35, x, y); c.quadraticCurveTo(x + s * 0.4, y - s * 0.35, x + s, y - s * 0.5 * flap); c.lineWidth = 1.8; c.lineCap = 'round'; c.strokeStyle = rgba(col.text, a); c.stroke(); }

  // ---- shared by the masked figures ----------------------------------------
  // Draws the right half, then its mirror image.
  function both(draw) { for (var s = -1; s < 2; s += 2) { c.save(); c.scale(s, 1); draw(s); c.restore(); } }
  function fade(y0, y1, a, b) { var g = c.createLinearGradient(0, y0, 0, y1); g.addColorStop(0, a); g.addColorStop(1, b); return g; }
  // Metal or cloth lit from the upper left.
  function sheen(light, mid, dark) { var g = c.createLinearGradient(-60, -90, 60, 90); g.addColorStop(0, light); g.addColorStop(0.42, mid); g.addColorStop(1, dark); return g; }
  function fill(d, style) { c.fillStyle = style; c.fill(art(d)); }
  // Shoulders that melt into the dark below them.
  function torso(top, low, trim) { var g = c.createLinearGradient(0, 40, 0, 150); g.addColorStop(0, top); g.addColorStop(0.55, low); g.addColorStop(1, rgba(low, 0)); fill(ART.bust, g); both(function () { etch(ART.collar, 3, fade(70, 142, trim, rgba(trim, 0))); }); }
  // One half of a part and its mirror image, outlined but not along the middle.
  function half(d, style, width, edge) { both(function () { fill(d, style); if (width) etch(d, width, edge); }); }
  function lines(d, width, style) { both(function () { etch(d, width, style); }); }
  // A lit face, shaded at the sides and under the brow.
  function face(pale, mid, dark) { fill('M-20 48H20V88L0 106L-20 88Z', dark); fill(ART.oval, fade(-46, 74, dark, mid)); c.save(); c.clip(art(ART.oval)); glow(-20, 24, 32, pale, 0.65); glow(20, 24, 26, pale, 0.35); glow(0, 8, 20, pale, 0.4); both(function () { glow(50, 26, 40, dark, 0.8); }); glow(0, 80, 30, dark, 0.7); c.restore(); }
  function pose(x, y, k, a, draw) { c.save(); c.translate(x, y); c.scale(k, k); c.globalAlpha *= a; c.lineJoin = c.lineCap = 'round'; draw(); c.restore(); }
  // Darkens the page behind a figure, so it reads on any background.
  function veil(hex, ms, delay) { add(ms, function (p) { var g = c.createRadialGradient(W / 2, H * 0.4, 20, W / 2, H * 0.4, H * 0.7); g.addColorStop(0, rgba(hex, 0.93)); g.addColorStop(1, rgba(hex, 0.62)); c.globalAlpha = clamp(p / 0.1) * clamp((1 - p) / 0.14); c.fillStyle = g; c.fillRect(0, 0, W, H); }, delay); }
  // Threads of energy winding round (x, y); `size(p)` is how far out they are.
  function wisps(x, y, size, n, ms, hue, hot, delay) {
    var list = []; for (var i = 0; i < n; i++) list.push([rnd(0, TAU), rnd(0.55, 1.15), rnd(1.1, 2.4), rnd(0, TAU), rnd(0.35, 0.9)]);
    add(ms, function (p) {
      var a = clamp(p / 0.12) * clamp((1 - p) / 0.3), r = size(p), t = p * ms / 1000; if (r < 1) return; c.globalCompositeOperation = 'lighter'; c.lineCap = 'round';
      list.forEach(function (l, i) { var pts = [], j; for (j = 0; j <= 22; j++) { var u = j / 22, th = l[0] + t * (i % 2 ? 2.6 : -2.1) + u * l[2], d = r * l[1] * (0.72 + 0.28 * Math.sin(u * 5 + l[3] + t * 5)); pts.push([x + Math.cos(th) * d, y + Math.sin(th) * d * l[4] + Math.sin(u * 8 + t * 6 + i) * r * 0.05]); } line(pts, 11, rgba(hue, a * 0.12)); line(pts, 4.5, rgba(hue, a * 0.4)); line(pts, 1.4, rgba(i % 3 ? hot : INK.white, a * 0.9)); });
    }, delay);
  }

  // ---- trick ----------------------------------------------------------------
  // `t` turns the picture of the helmet to the front.
  function trickster(x, y, k, open, a, t) {
    pose(x, y, k, a, function () {
      if (pic('helm')) { glow(0, -20, 165, col.emphasis, 0.4); glow(0, 38, 44, col.emphasis, 0.85 * open); arrive('helm', 0, -10, 226, t, 1); shine('helm', 0, -10, 226, (t - 1.4) / 0.9, INK.gold); return; }
      var metal = sheen(INK.goldPale, INK.gold, INK.bronze), edge = INK.bronzeDark; glow(0, -30, 160, col.emphasis, 0.32); half(ART.sideHair, sheen(INK.steelDeep, INK.shade, INK.black));
      torso(INK.shade, INK.night, INK.bronze); half(ART.lapel, fade(84, 150, INK.trickLight, rgba(INK.trickMid, 0)), 1.4, fade(84, 146, INK.trickDeep, rgba(INK.trickDeep, 0))); half(ART.pauldron, fade(88, 150, INK.gold, rgba(INK.bronze, 0)), 1.6, fade(88, 146, edge, rgba(edge, 0))); lines(ART.pauldronLine, 1.6, fade(92, 136, INK.goldPale, rgba(INK.goldPale, 0)));
      face(INK.tanPale, INK.tan, INK.tanLine); fill(ART.gorget, metal); etch(ART.gorget, 1.4, edge); etch('M-27 104C-14 117 14 117 27 104', 1.2, INK.goldPale);
      both(function () { fill(ART.calmBrow, INK.black); c.save(); c.scale(1, Math.max(0.08, open)); glow(26, -2, 24, col.emphasis, 0.95 * open); fill(ART.calmEye, INK.white); c.fillStyle = INK.trickLight; c.beginPath(); c.arc(26, -3, 4.6, 0, TAU); c.fill(); c.fillStyle = INK.black; c.beginPath(); c.arc(26, -3, 2, 0, TAU); c.fill(); c.restore(); etch('M12-1C19-9 31-10 39-3', 1.8, INK.black); });
      etch(ART.faceNose, 1.6, rgba(INK.tanLine, 0.8)); fill(ART.thinLips, INK.flesh); etch('M-16 44C-4 46 8 45 19 38', 1.5, INK.fleshLine);
      half(ART.hook2, metal, 1.8, edge); both(function () { etch(ART.hookLine, 1.8, rgba(INK.goldPale, 0.75)); }); half(ART.helmet, metal, 2, edge); lines(ART.guardLine, 1.5, rgba(INK.goldPale, 0.85));
      half(ART.crest, sheen(INK.white, INK.goldPale, INK.gold), 1.8, edge); lines(ART.crestLine, 1.4, rgba(edge, 0.75)); glow(-8, -80, 16, INK.white, 0.6); half(ART.browWing, sheen(INK.goldPale, INK.gold, INK.bronze), 1.6, edge); fill(ART.browGem, metal); etch(ART.browGem, 1.5, edge); etch('M0-40V-12', 1, INK.goldPale);
    });
  }
  function knife(x, y, k, turn, a) { c.save(); c.translate(x, y); c.rotate(turn); c.scale(k, k); c.globalAlpha *= a; glow(0, -20, 46, col.emphasis, 0.55); if (prop('dagger', 0, -4, 118, 0, 1)) { c.restore(); return; } fill(ART.knife, sheen(INK.white, INK.steelLight, INK.steelDark)); line([[0, -56], [0, 6]], 1, rgba(INK.steelDeep, 0.7)); fill(ART.knifeGuard, sheen(INK.goldPale, INK.gold, INK.goldDark)); etch(ART.knifeGuard, 1, INK.strawLine); c.restore(); }
  // Splinters of green light, as when a double breaks up.
  function shards(x, y, n, speed, ms, delay) {
    var list = []; for (var i = 0; i < n; i++) list.push([rnd(0, TAU), rnd(0.25, 1) * speed, rnd(5, 15), rnd(-7, 7), rnd(0, TAU)]);
    add(ms, function (p) { var a = 1 - p; c.globalCompositeOperation = 'lighter'; list.forEach(function (l, i) { var d = l[1] * out(p); c.save(); c.translate(x + Math.cos(l[0]) * d, y + Math.sin(l[0]) * d - 50 * p * p); c.rotate(l[4] + l[3] * p); c.beginPath(); c.moveTo(0, -l[2]); c.lineTo(l[2] * 0.42, 0); c.lineTo(0, l[2]); c.lineTo(-l[2] * 0.42, 0); c.closePath(); c.fillStyle = rgba(i % 3 ? col.emphasis : INK.goldPale, a * 0.55); c.fill(); c.lineWidth = 1; c.strokeStyle = rgba(INK.white, a * 0.8); c.stroke(); c.restore(); }); }, delay);
  }
  // A doorway of amber light that opens at x and closes again.
  function door(x, y, w, h, ms) {
    add(ms, function (p) {
      var o = out(p / 0.25) * clamp((1 - p) / 0.25), tall = h * o, i; if (tall < 2) return; c.translate(x, y); c.globalCompositeOperation = 'lighter'; c.save(); c.scale(1, h / w); glow(0, 0, w * 1.5, INK.sparkGold, 0.55 * o); c.restore();
      c.fillStyle = rgba(INK.ember, 0.5); c.fillRect(-w / 2, -tall / 2, w, tall); for (i = 0; i < 9; i++) { var q = (i / 9 + p * 1.4) % 1; c.fillStyle = rgba(INK.sparkGold, 0.3 * (1 - q)); c.fillRect(-w / 2, -tall / 2 + tall * q, w, 3); }
      c.lineWidth = 9; c.strokeStyle = rgba(INK.sparkGold, 0.35); c.strokeRect(-w / 2, -tall / 2, w, tall); c.lineWidth = 2.6; c.strokeStyle = INK.spark; c.strokeRect(-w / 2, -tall / 2, w, tall);
    });
  }
  // Threads of time along the top edge, now and then growing a branch.
  function threads(t, a) {
    var i, x, y = function (n, X) { return 26 + n * 11 + Math.sin(X * 0.021 + t * 0.8 + n) * 9 + Math.sin(X * 0.05 - t * 1.1 + n * 2) * 4; }; c.globalCompositeOperation = 'lighter'; c.lineCap = 'round';
    for (i = 0; i < 5; i++) { var pts = []; for (x = W * 0.3; x <= W + 10; x += 9) pts.push([x, y(i, x)]); var g = c.createLinearGradient(W * 0.3, 0, W * 0.75, 0), hue = i % 2 ? col.emphasis : col.primary; g.addColorStop(0, rgba(hue, 0)); g.addColorStop(1, rgba(hue, a)); line(pts, 5, g); line(pts, 1.3, g); }
    for (i = 0; i < 3; i++) { var q = (t * 0.16 + i / 3) % 1, bx = W * (0.55 + i * 0.15), by = y(i, bx), l = 74 * out(q * 1.6), f = a * 1.3 * clamp((1 - q) / 0.4), tw = []; for (x = 0; x <= 12; x++) { var u = x / 12; tw.push([bx + l * u, by + l * 0.75 * u * u + Math.sin(u * 7 + t * 2) * 3]); } line(tw, 4, rgba(col.emphasis, f * 0.3)); line(tw, 1.2, rgba(col.emphasis, f)); }
  }

  // ---- merc -----------------------------------------------------------------
  // `wink` (0 to 1) shuts the eye on the right.
  function merc(x, y, k, open, wink, a) {
    pose(x, y, k, a, function () {
      glow(0, 0, 135, col.primary, 0.45); torso(INK.mercDark, INK.merc, INK.mercDark); both(function () { etch(ART.strap2, 11, fade(80, 142, INK.pantherDark, rgba(INK.pantherDark, 0))); etch(ART.strap2, 1.2, fade(80, 142, INK.pantherLight, rgba(INK.pantherLight, 0))); });
      fill(ART.hood, sheen(INK.mercLight, INK.merc, INK.mercDark)); c.save(); c.clip(art(ART.hood)); for (var i = -9; i < 10; i++) line([[-66, i * 9 - 4], [66, i * 9 - 4]], 0.6, rgba(INK.black, 0.13)); glow(-24, -60, 42, INK.white, 0.22); glow(40, 62, 46, INK.black, 0.4); c.restore();
      both(function (s) { var o = s > 0 ? open * (1 - 0.88 * wink) : open * (1 + 0.12 * wink); fill(ART.patch, INK.pantherDark); etch(ART.patch, 1.4, rgba(INK.mercLight, 0.7)); etch(ART.hoodSeams, 2.4, rgba(INK.mercDark, 0.9)); etch(ART.hoodSeams, 0.7, rgba(INK.mercLight, 0.7)); c.save(); c.translate(0, -14); c.scale(1, Math.max(0.07, o)); c.translate(0, 14); fill(ART.slit, INK.eyeWhite); etch(ART.slit, 1.2, INK.steelLight); c.restore(); });
      etch(ART.hood, 1.8, INK.mercDark);
    });
  }
  // A comic speech box. Its tail points down and left, at the speaker.
  function bubble(x, y, text, ms, delay) {
    add(ms, function (p) {
      var k = back(p / 0.14) * clamp((1 - p) / 0.08), size = Math.min(24, W * 0.058), w, h = size * 2.1; if (k < 0.02) return; c.font = '700 ' + size + 'px ' + col.font; w = c.measureText(text).width + size * 1.5; c.translate(x, y); c.rotate(-0.05); c.scale(k, k);
      c.beginPath(); c.moveTo(-w / 2, -h / 2); c.lineTo(w / 2, -h / 2); c.lineTo(w / 2, h / 2); c.lineTo(-w * 0.12, h / 2); c.lineTo(-w * 0.3, h / 2 + 24); c.lineTo(-w * 0.28, h / 2); c.lineTo(-w / 2, h / 2); c.closePath(); c.save(); c.translate(4, 5); c.fillStyle = rgba(INK.black, 0.6); c.fill(); c.restore(); c.fillStyle = INK.note; c.fill(); c.lineWidth = 3; c.lineJoin = 'miter'; c.strokeStyle = INK.black; c.stroke(); c.fillStyle = INK.black; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText(text, 0, 1);
    }, delay);
  }
  // A hole punched in glass, with its muzzle light and a spent case.
  function hole(x, y, r, delay) {
    var rays = [], i, vx = rnd(90, 170) * (Math.random() < 0.5 ? -1 : 1), turn = rnd(8, 16); for (i = 0; i < 12; i++) { var t = TAU * i / 12 + rnd(-0.2, 0.2), l = r * rnd(2, 4.6); rays.push(jag(x + Math.cos(t) * r * 0.8, y + Math.sin(t) * r * 0.8, x + Math.cos(t) * l, y + Math.sin(t) * l, 0.12)); }
    add(1150, function (p) {
      var a = clamp((1 - p) / 0.4), q = p * 1.15, n; c.lineJoin = 'round'; rays.forEach(function (l) { line(l, 1.2, rgba(INK.silkBlue, a * 0.85)); }); [2.1, 3.2].forEach(function (m, i) { for (n = 0; n < 5; n++) ring(x, y, r * m, 0.8, rgba(INK.silkBlue, a * 0.55), n * 1.3 + i, n * 1.3 + i + 0.7); });
      c.fillStyle = rgba(INK.steelLight, a); c.beginPath(); c.arc(x, y, r * 1.18, 0, TAU); c.fill(); c.fillStyle = rgba(INK.black, a); c.beginPath(); c.arc(x, y, r * 0.86, 0, TAU); c.fill(); ring(x, y, r * 1.02, r * 0.2, rgba(INK.steelDark, a), 0.4, 3); if (p < 0.14) { glow(x, y, r * 7 * (1 - p / 0.14), INK.sparkGold, 0.95); glow(x, y, r * 3, INK.white, 1 - p / 0.14); }
      c.save(); c.translate(x + vx * q, y - 240 * q + 620 * q * q); c.rotate(turn * q); c.fillStyle = rgba(INK.goldDark, a); c.fillRect(-3, -8, 6, 16); c.fillStyle = rgba(INK.pollen, a); c.fillRect(-3, -8, 2.5, 16); c.restore();
    }, delay); sparks(burst(x, y, 9, 280, 500, 1.8), 380, INK.sparkGold, INK.white, delay);
  }

  // ---- heist ----------------------------------------------------------------
  // `t` turns the picture of the mask to the front.
  function robber(x, y, k, open, a, t) {
    pose(x, y, k, a, function () {
      if (pic('robber')) { glow(0, 0, 120, INK.black, 0.6); arrive('robber', 0, 2, 216, t, 1); return; }
      torso(INK.suitDark, INK.suit, INK.suitDark); half(ART.harness, fade(98, 148, INK.porcelainDark, rgba(INK.porcelainDark, 0)), 1.2, rgba(INK.black, 0.5)); half(ART.cloak, sheen(INK.mercLight, INK.suit, INK.suitDark), 2, INK.suitDark); half(ART.cloakIn, INK.black); lines(ART.cloakFold, 2.6, rgba(INK.suitDark, 0.75)); lines('M10-116C44-100 68-66 74-20', 1.4, rgba(INK.fleshPale, 0.6)); line([[0, 114], [0, 146]], 3, fade(112, 146, INK.steelLight, rgba(INK.steelLight, 0)));
      half(ART.mask, sheen(INK.white, INK.porcelain, INK.porcelainDark)); c.save(); c.beginPath(); c.clip(art('M0-94C34-94 51-72 52-37C53-6 49 22 39 47C31 67 17 79 0 79C-17 79-31 67-39 47C-49 22-53-6-52-37C-51-72-34-94 0-94Z')); both(function () { glow(56, 18, 34, INK.barkDark, 0.6); glow(24, 64, 24, INK.barkDark, 0.28); }); glow(0, -70, 34, INK.white, 0.5); c.restore();
      both(function () { fill(ART.socket, rgba(INK.barkDark, 0.42)); c.fillStyle = INK.white; c.beginPath(); c.ellipse(26, -24, 14.5, 15 * Math.max(0.1, open), 0, 0, TAU); c.fill(); c.lineWidth = 1.8; c.strokeStyle = INK.barkDark; c.stroke(); if (open > 0.3) { c.fillStyle = INK.black; c.beginPath(); c.arc(25, -24, 5.6, 0, TAU); c.fill(); c.fillStyle = INK.white; c.beginPath(); c.arc(23, -26.4, 1.6, 0, TAU); c.fill(); } etch(ART.maskLids, 1.6, rgba(INK.barkDark, 0.75)); etch(ART.maskCrease, 1.5, rgba(INK.barkDark, 0.45)); });
      half(ART.maskNose, sheen(INK.white, INK.porcelain, INK.porcelainDark), 1.5, rgba(INK.barkDark, 0.6)); lines('M3-40C2-16 3 2 4 14', 1.4, rgba(INK.white, 0.7)); half(ART.nostril, INK.barkDark); fill(ART.maskMouth, INK.porcelainDark); etch(ART.maskMouth, 1.2, rgba(INK.barkDark, 0.6)); etch('M-19 49C-8 53 8 53 19 49', 1.8, INK.barkDark);
      half(ART.maskBrow, INK.black); lines(ART.maskBrowHair, 1, rgba(INK.steelLight, 0.6)); half(ART.stache, INK.black); lines('M4 31C14 32 22 35 30 32C38 29 42 20 42 8', 1, rgba(INK.steelLight, 0.55)); both(function () { etch(ART.mask, 1.8, INK.barkDark); });
    });
  }
  // The round door of a strongroom. `swing` 0 to 1 opens it to the left.
  function vault(x, y, r, wheel, swing, a) {
    c.save(); c.translate(x, y); c.globalAlpha *= a; var i, s;
    if (swing > 0) { c.beginPath(); c.arc(0, 0, r, 0, TAU); s = c.createRadialGradient(0, 0, 0, 0, 0, r); s.addColorStop(0, INK.spark); s.addColorStop(0.45, INK.sparkGold); s.addColorStop(1, INK.goldDark); c.fillStyle = s; c.fill(); }
    ring(0, 0, r * 1.06, r * 0.13, INK.steelDeep); ring(0, 0, r * 1.06, r * 0.09, INK.steelDark); ring(0, 0, r * 1.1, Math.max(1, r * 0.014), rgba(INK.steelBright, 0.6), 2.6, 5.4); for (i = 0; i < 16; i++) { s = TAU * i / 16; c.fillStyle = INK.steelLight; c.beginPath(); c.arc(Math.cos(s) * r * 1.06, Math.sin(s) * r * 1.06, r * 0.022, 0, TAU); c.fill(); }
    var turn = Math.cos(swing * 1.45); c.translate(-r * (1 - turn), 0); c.scale(turn, 1); if (swing < 0.98 && !prop('door', 0, 0, r * 2, wheel * 0.5, 1)) {
      s = c.createLinearGradient(-r, -r, r, r); s.addColorStop(0, INK.steelLight); s.addColorStop(0.35, INK.steel); s.addColorStop(0.6, INK.steelMid); s.addColorStop(1, INK.steelDeep); c.fillStyle = s; c.beginPath(); c.arc(0, 0, r, 0, TAU); c.fill(); for (i = 1; i < 9; i++) ring(0, 0, r * (0.62 + i * 0.04), 0.7, i % 2 ? rgba(INK.white, 0.13) : rgba(INK.black, 0.2)); ring(0, 0, r * 0.6, r * 0.03, INK.steelDeep); ring(0, 0, r * 0.6, r * 0.01, rgba(INK.steelBright, 0.7), 2.4, 5);
      for (i = 0; i < 8; i++) { c.save(); c.rotate(TAU * i / 8); c.fillStyle = INK.steelDark; c.fillRect(r * 0.64, -r * 0.05, r * (0.3 - 0.2 * clamp(wheel / 5)), r * 0.1); c.fillStyle = rgba(INK.steelBright, 0.5); c.fillRect(r * 0.64, -r * 0.05, r * (0.3 - 0.2 * clamp(wheel / 5)), r * 0.02); c.restore(); }
      for (i = 0; i < 40; i++) { s = TAU * i / 40 - wheel * 0.4; line([[Math.cos(s) * r * (i % 5 ? 0.5 : 0.46), Math.sin(s) * r * (i % 5 ? 0.5 : 0.46)], [Math.cos(s) * r * 0.55, Math.sin(s) * r * 0.55]], Math.max(0.7, r * 0.01), INK.steelBright); }
      c.rotate(wheel); for (i = 0; i < 5; i++) { s = TAU * i / 5; line([[0, 0], [Math.cos(s) * r * 0.4, Math.sin(s) * r * 0.4]], r * 0.055, INK.steelDeep); line([[0, 0], [Math.cos(s) * r * 0.4, Math.sin(s) * r * 0.4]], r * 0.03, INK.steelBright); c.fillStyle = INK.gold; c.beginPath(); c.arc(Math.cos(s) * r * 0.4, Math.sin(s) * r * 0.4, r * 0.05, 0, TAU); c.fill(); } ring(0, 0, r * 0.3, r * 0.05, INK.steelDeep); ring(0, 0, r * 0.3, r * 0.025, INK.steelBright); c.fillStyle = INK.gold; c.beginPath(); c.arc(0, 0, r * 0.1, 0, TAU); c.fill();
    } c.restore();
  }
  function note(x, y, s, turn, flip, a) {
    var f = Math.max(0.08, Math.abs(flip)); c.save(); c.translate(x, y); c.rotate(turn); c.scale(s / 20, s / 20 * f); c.globalAlpha *= a; c.fillStyle = flip > 0 ? INK.bill : INK.billDark; c.fillRect(-20, -10, 40, 20); c.lineWidth = 1.2; c.strokeStyle = INK.billLine; c.strokeRect(-18, -8, 36, 16); c.beginPath(); c.arc(0, 0, 5.6, 0, TAU); c.fillStyle = INK.billLine; c.fill(); c.fillStyle = INK.bill; c.fillRect(-0.9, -3.4, 1.8, 6.8); c.fillStyle = INK.billLine; [-13, 11].forEach(function (o) { c.fillRect(o, -5, 2.4, 3); c.fillRect(o, 2, 2.4, 3); }); c.restore();
  }
  // Notes thrown from (x, y); with `rain` they fall over the whole screen,
  // and `wind` carries them sideways.
  function notes(x, y, n, speed, ms, delay, rain, wind) {
    var list = []; for (var i = 0; i < n; i++) { var t = rnd(0, TAU), v = rnd(0.3, 1) * speed; list.push({ x: rain ? rnd(-0.1, 1.1) * W : x, y: rain ? rnd(-0.9, -0.05) * H : y + (wind ? rnd(-0.3, 0.3) * H : 0), vx: wind ? wind * rnd(0.6, 1.2) : Math.cos(t) * v, vy: rain ? rnd(260, 520) : wind ? rnd(-70, 70) : Math.sin(t) * v - 90, s: rnd(13, 22), r: rnd(0, TAU), w: rnd(-3, 3), f: rnd(0, TAU), q: rnd(5, 10) }); }
    add(ms, function (p) { var t = p * ms / 1000, d = rain || wind ? t : (1 - Math.exp(-2.8 * t)) / 2.8, a = clamp((1 - p) / 0.3); list.forEach(function (l) { note(l.x + (rain ? 0 : l.vx * d) + Math.sin(t * 2.4 + l.f) * 16, l.y + l.vy * d + (rain || wind ? 0 : 120 * t * t), l.s, l.r + l.w * t, Math.cos(t * l.q + l.f), a); }); }, delay);
  }

  // ---- feral ----------------------------------------------------------------
  // `t` turns the picture of it to the front.
  function cowl(x, y, k, open, a, t) {
    pose(x, y, k, a, function () {
      if (pic('cowl')) { glow(0, -10, 150, col.primary, 0.4); arrive('cowl', 0, -12, 226, t, 1); shine('cowl', 0, -12, 226, (t - 1.35) / 0.9, INK.steelLight); return; }
      var i, u, v; glow(0, -10, 150, col.primary, 0.26); torso(INK.cowl, INK.cowl, INK.cowlDeep); half(ART.suitPad, fade(90, 150, INK.steelDark, rgba(INK.cowlNavy, 0)), 1.2, fade(90, 146, INK.steelLight, rgba(INK.steelLight, 0))); half(ART.suitBand, fade(86, 150, INK.cowlNavy, rgba(INK.cowlNavy, 0)));
      half(ART.chin, sheen(INK.tanPale, INK.tan, INK.tanLine)); half(ART.ruff, sheen(INK.goldPale, INK.cowl, INK.cowlDeep), 1.6, INK.cowlDeep); half(ART.beard, sheen(INK.bark, INK.barkDark, INK.black)); c.save(); both(function () { c.clip(art(ART.beard)); for (i = 0; i < 34; i++) { u = 18 + (i * 17 % 30); v = 34 + (i * 29 % 54); line([[u, v], [u * 0.93, v + 8]], 1, rgba(i % 3 ? INK.leather : INK.black, 0.5)); } }); c.restore();
      fill(ART.bite, INK.black); c.save(); c.clip(art(ART.bite)); for (i = -4; i < 5; i++) { c.fillStyle = INK.tooth; c.fillRect(i * 3.700 - 1.6, 47, 3.200, 5); } c.restore(); etch(ART.bite, 1.6, INK.fleshDark);
      half(ART.wings, sheen(INK.steelDark, INK.cowlNavy, INK.black), 1.8, INK.steelMid); lines(ART.wingLine, 1.3, rgba(INK.steelLight, 0.45)); half('M-0.6 2L5 6L9 24L-0.6 30', rgba(INK.steelMid, 0.35));
      both(function () { glow(29, -5, 24, INK.black, 0.8); c.save(); c.translate(0, -5); c.scale(1, Math.max(0.05, open)); c.translate(0, 5); glow(31, -6, 24, INK.white, 0.55 * open); fill(ART.wildEye, INK.white); c.restore(); });
      half(ART.dome, sheen(INK.white, INK.cowl, INK.cowlDeep), 2, INK.cowlNavy); lines(ART.domeLine, 1.6, rgba(INK.cowlDeep, 0.7)); glow(-12, -82, 22, INK.white, 0.55);
    });
  }
  // A gloved fist; `out3` 0 to 1 slides its three blades out.
  function talons(x, y, k, turn, out3, gleam, a) {
    c.save(); c.translate(x, y); c.rotate(turn); c.scale(k, k); c.globalAlpha *= a; c.lineJoin = c.lineCap = 'round';
    if (out3 > 0) for (var i = -1; i < 2; i++) { c.save(); c.beginPath(); c.rect(-90, -260, 180, 246); c.clip(); c.translate(i * 25, -14 + 152 * (1 - out3)); c.rotate(i * 0.05); fill(ART.spike, sheen(INK.steelBright, INK.steelLight, INK.steelDark)); line([[0.6, -6], [4, -140]], 1, rgba(INK.steelDeep, 0.7)); etch(ART.spike, 1, INK.steelDeep); if (gleam > 0 && gleam < 1) glow(2, -150 * gleam, 13, INK.white, 0.95); c.restore(); }
    fill(ART.cuff, sheen(INK.goldPale, INK.cowl, INK.cowlDeep)); etch(ART.cuff, 2, INK.cowlNavy); etch(ART.cuffLine, 4, INK.cowlNavy); fill(ART.hand, sheen(INK.steelMid, INK.steelDeep, INK.cowlNavy)); etch(ART.hand, 1.8, INK.steelMid); [-25, 0, 25].forEach(function (o) { c.fillStyle = INK.cowl; c.beginPath(); c.ellipse(o, -14, 9.5, 6.5, 0, 0, TAU); c.fill(); c.lineWidth = 1.4; c.strokeStyle = INK.cowlNavy; c.stroke(); }); etch(ART.handLine, 2, INK.cowlNavy); c.restore();
  }

  // ---- chaos ----------------------------------------------------------------
  function witch(x, y, k, open, t, a) {
    pose(x, y, k, a, function () {
      var i, sway = Math.sin(t * 2) * 2; glow(0, -20, 165, INK.chaos, 0.42); c.save(); c.translate(sway, 0); half(ART.locks, fade(84, 150, INK.hairLight, rgba(INK.hair, 0))); lines(ART.lockLine, 2.4, fade(70, 134, rgba(INK.hairDark, 0.5), rgba(INK.hairDark, 0))); c.save(); c.translate(3, 2); lines(ART.lockLine, 1.2, fade(70, 134, rgba(INK.hairPale, 0.75), rgba(INK.hairPale, 0))); c.restore(); c.restore();
      torso(INK.suit, INK.chaosDeep, INK.hairDark); lines(ART.corsetLine, 2, fade(90, 142, INK.hairDark, rgba(INK.hairDark, 0))); face(INK.tanPale, INK.tan, INK.fleshDark); fill(ART.corset, fade(90, 146, INK.steelDeep, rgba(INK.steelDeep, 0))); both(function () { for (i = 0; i < 4; i++) glow(5 + i * 8, 108 - i * i * 1.2, 5, INK.chaos, 0.8); });
      both(function () { fill(ART.calmBrow, INK.hair); fill(ART.warpaint, rgba(INK.chaosDeep, 0.6)); c.save(); c.scale(1, Math.max(0.08, open)); glow(26, -2, 34, INK.chaos, open); fill(ART.calmEye, INK.chaosHot); glow(26, -3, 9, INK.white, 0.95); c.restore(); etch('M11-1C18-10 31-11 41-5', 2.2, INK.black); });
      etch(ART.faceNose, 1.5, rgba(INK.fleshDark, 0.65)); fill(ART.lips, INK.flesh); etch('M-12 44C-4 46 4 46 12 44', 1.1, INK.fleshLine);
      c.save(); c.translate(sway * 0.4, 0); half('M-0.6-76C10-66 26-60 34-50C42-40 47-26 47-10C40-26 28-38 14-44C8-47 3-54 -0.6-60', sheen(INK.hairLight, INK.hairLight, INK.hair)); lines('M1-72C16-62 32-54 41-34', 1, rgba(INK.hairPale, 0.7)); c.restore(); glow(0, -40, 62, INK.chaos, 0.4); half(ART.crownBand, sheen(INK.mercLight, INK.suit, INK.chaosDeep), 1.8, INK.hairDark); lines(ART.weave2, 3, rgba(INK.hairDark, 0.9)); lines(ART.weave2, 1.1, INK.mercLight); fill(ART.crownDrop, INK.suit); etch(ART.crownDrop, 1.4, INK.hairDark); glow(0, -22, 12, INK.chaosHot, 0.9);
    });
  }

  // A soft red puff, drawn once and stamped many times.
  var puff = null;
  function smoke() {
    if (puff) return puff;
    puff = document.createElement('canvas'); puff.width = puff.height = 64;
    var z = puff.getContext('2d'), g = z.createRadialGradient(32, 32, 0, 32, 32, 32); g.addColorStop(0, rgba(INK.chaos, 0.62)); g.addColorStop(0.45, rgba(INK.chaos, 0.24)); g.addColorStop(1, rgba(INK.chaos, 0));
    z.fillStyle = g; z.fillRect(0, 0, 64, 64); return puff;
  }
  // Strands of smoke that shoot out of (x, y) in a tenth of a second, curl back in, come loose from the middle and
  // thin away. `far` is how long most of them are.
  function tendrils(x, y, far, n, ms) {
    var list = [], N = 26, i, turn = rnd(0, TAU), stamp = smoke();
    for (i = 0; i < n; i++) list.push({ angle: turn + TAU * (i + rnd(-0.42, 0.42)) / n, curl: (Math.random() < 0.5 ? 1 : -1) * rnd(3.4, 7), long: far * (i % 3 ? rnd(0.7, 1.2) : rnd(1.2, 1.7)), seed: rnd(0, 99), wide: rnd(4, 12), drift: rnd(0, 12) });
    add(ms, function (p) {
      var T = p * ms, late = clamp((T - 100) / (ms - 100)), grow = T < 100 ? 0.78 * out(T / 100) : 0.78 + 0.22 * out(late), from = Math.floor(N * 0.55 * Math.pow(late, 1.2)), hot = clamp(1 - T / 260), g, j, k, m, u, w; if (grow < 0.02) return;
      // The strands die out in two groups, and each group is drawn as one path: one by one is slower.
      var alive = [1, 0.84].map(function (life) { return Math.pow(clamp(1 - late / life), 1.1); });
      c.globalCompositeOperation = 'lighter'; c.lineCap = 'round'; c.lineJoin = 'bevel'; g = c.createRadialGradient(x, y, 0, x, y, far * 0.9);
      g.addColorStop(0, rgba(hot > 0.05 ? INK.chaosHot : INK.chaos, 0.95)); g.addColorStop(0.12 + 0.2 * hot, rgba(INK.chaosHot, 0.35 + 0.6 * hot)); g.addColorStop(0.5, rgba(INK.chaos, 0.85)); g.addColorStop(1, rgba(INK.chaos, 0.25));
      list.forEach(function (l, i) {
        var a = Math.pow(alive[i % 2], 0.7), s = l.seed, side = l.angle + 0.3 * Math.sin(s), X = x + Math.cos(side) * l.drift * late, Y = y + Math.sin(side) * l.drift * late, step = l.long * grow / N; l.mid = [];
        // Walks along the strand; the heading turns faster towards the tip, which is what curls it.
        for (j = 0; j <= N; j++) {
          u = j / N; w = l.angle + l.curl * Math.pow(u, 2.1) * (0.35 + 0.95 * late) + 0.75 * u * Math.sin(u * 6 + s + T * 0.006) + 0.28 * u * Math.sin(u * 15 - s * 2 + T * 0.013);
          l.mid.push([X + 7 * late * Math.sin(u * 4 + s * 3 + T * 0.004), Y - 22 * late * late * u, -Math.sin(w), Math.cos(w)]); X += Math.cos(w) * step; Y += Math.sin(w) * step;
        }
        if (a) for (j = 1; j <= N; j += 2) { if (j < from) continue; u = j / N; w = (8 + 15 * u) * (0.9 + 1.9 * late) * (0.8 + 0.35 * Math.sin(j * 2.3 + s)); c.globalAlpha = a * (0.62 + 0.34 * Math.sin(j * 1.7 + s)) * (1 - 0.35 * u); c.drawImage(stamp, l.mid[j][0] - w, l.mid[j][1] - w, w * 2, w * 2); }
      });
      // Fine threads that wind round each other, each fainter than the last. The first also glows.
      c.strokeStyle = g;
      for (k = 0; k < 2; k++) for (m = 0; m < 3 && alive[k]; m++) {
        c.beginPath();
        for (i = k; i < n; i += 2) for (j = from; j <= N; j++) { var l = list[i], q = l.mid[j]; u = j / N; w = l.wide * (0.25 + 1.25 * late) * (0.15 + u) * Math.cos(m * 1.05 + u * (3 + m * 0.5) + l.seed + T * 0.004); c[j === from ? 'moveTo' : 'lineTo'](q[0] + q[2] * w, q[1] + q[3] * w); }
        c.globalAlpha = alive[k] * [1, 0.6, 0.45][m]; c.lineWidth = (m ? 1 : 2.2 - 1.3 * late) * (1 - 0.55 * late); c.stroke();
        if (!m) { c.globalAlpha = alive[k] * 0.22; c.lineWidth = 7 * (1 - 0.3 * late); c.stroke(); }
      }
    });
  }

  // ---- what each theme does ----------------------------------------------
  // tap(x, y): where a finger lands. enter(): when the theme takes over.
  // swap(d): a tab to the right (1) or left (-1) was chosen; `tap` if missing.
  // calm: slow background motion near the top edge; it stops when idle.
  var THEMES = {
    web: {
      tap: function (x, y) { strand(x < W / 2 ? W : 0, 0, x, y); },
      enter: function () {
        var a = spin(8, Math.PI / 2, Math.PI / 2), b = spin(8, -Math.PI / 2, Math.PI / 2), r = Math.min(W, H);
        add(2500, function (p) { var f = clamp((1 - p) / 0.25), g = back(p / 0.22); web(W, 0, r * 0.95, a, g, f, p * 6, 1); web(0, H, r * 0.75, b, back((p - 0.07) / 0.22), f, p * 6, 1); });
        add(2300, function (p) {
          // Drops on a thread, bounces, looks around and climbs away.
          var x = W * 0.46, d = p < 0.3 ? out(p / 0.3) : 1, y = H * 0.46 * d + Math.sin(p * 30) * 26 * Math.pow(clamp(1 - p * 1.4), 2) * (p > 0.2 ? 1 : 0), up = clamp((p - 0.72) / 0.28); y -= up * up * (H * 0.46 + 110);
          var s = Math.sin(p * 9) * 9; c.beginPath(); c.moveTo(x, 0); c.quadraticCurveTo(x + s * 0.3, y / 2, x + s, y); c.lineWidth = 5; c.strokeStyle = rgba(col.primary, 0.2); c.stroke(); c.lineWidth = 1.4; c.strokeStyle = INK.silk; c.stroke();
          spider(x + s, y + 30, 2.1, Math.PI + s * 0.012, p * (up ? 70 : 12), 1);
        }, 250);
      },
      calm: function (t, s) {
        s.net = s.net || spin(7, Math.PI / 2, Math.PI / 2); web(W + 2, -2, 165, s.net, 1, 0.42, t * 0.9, 1);
        var q = (t % 15) / 15, d = q < 0.12 ? out(q / 0.12) : q < 0.6 ? 1 : 1 - out((q - 0.6) / 0.14); if (d < 0.01) return;
        var x = W - 74 + Math.sin(t * 1.3) * 5 * d, y = 104 * d; line([[W - 74, 0], [x, y]], 1, rgba(INK.silk, 0.6)); spider(x, y + 8, 0.6, Math.PI + Math.sin(t * 1.3) * 0.08, q < 0.12 || q > 0.6 ? t * 16 : t * 1.5, 0.9);
      },
      swap: function (d) { var y = H * 0.42, a = d > 0 ? 0 : W, b = W - a; strand(a, y + 30, b, y, 1); var net = spin(11, 0, TAU); add(620, function (p) { web(b, y, 96, net, back(p / 0.25), clamp((1 - p) / 0.4), p * 8); }, 80); }
    },
    storm: {
      tap: function (x, y) {
        bolt(x + rnd(-110, 110), -10, x, y, 3, 420); bolt(x + rnd(-150, 150), -10, x + rnd(-4, 4), y, 1.3, 240, 90); flash(col.primary, 0.2, 300);
        add(460, function (p) { glow(x, y, 110 * (1 - p), col.emphasis, 1 - p); c.save(); c.translate(x, y); c.scale(1, 0.55); ring(0, 0, 14 + 100 * out(p), 5 * (1 - p), rgba(col.emphasis, 1 - p)); ring(0, 0, 8 + 66 * out(p), 2 * (1 - p), rgba(INK.white, 1 - p)); c.restore(); });
        cracks(x, y, 84, 900, 40); sparks(burst(x, y, 34, 420, 820, 2.6), 680, col.primary, INK.white);
      },
      enter: function () {
        // The hammer falls head first and cracks the ground. Lightning then
        // lifts it, turns it upright and spins it, and the cape opens behind.
        var x = W / 2, y = H * 0.4, k = Math.min(W, 460) / 250, ground = H * 0.66, ms = 3300, hit = 420, struck = 1050; veil(INK.night, ms);
        add(ms, function (p) { clouds(p * 8, 0.42 * Math.sin(Math.PI * clamp(p * 1.1))); });
        add(ms, function (p) { var t = p * ms, q = out((t - 1500) / 520); if (q > 0) cape(x, y - 30 * k, 150 * k * (0.4 + 0.6 * q), 190 * k * q, p * 3.2, 0.92 * q * clamp((2850 - t) / 250)); });
        add(ms, function (p) {
          var t = p * ms, low = ground - 23 * k, fall = Math.pow(clamp(t / hit), 2.4), lift = clamp((t - struck) / 520), e = lift * lift * (3 - 2 * lift), up = clamp((t - 2850) / 450), since = (t - hit) / 1000, i;
          if (t < hit) for (i = 1; i < 5; i++) hammer(x, low - (1 - Math.pow(clamp((t - i * 22) / hit), 2.4)) * H * 0.9, k, Math.PI + 0.1, 0, 0.2 / i);
          var shake = since > 0 ? Math.exp(-since * 9) : 0, charge = t < struck ? 0 : 0.75 + 0.2 * Math.sin(t / 40);
          hammer(x + Math.sin(since * 90) * 7 * shake, low - (1 - fall) * H * 0.9 + (y - low) * e - Math.sin(Math.PI * lift) * 24 * k - up * up * H, k, (Math.PI + 0.1) * (1 - e) + Math.sin(since * 70) * 0.05 * shake, charge, 1, (t - 1600) / 850);
        });
        later(hit, function () { quake(x, ground, W * 0.62); }); rubble(x, ground, 22, 620, 1200, hit); sparks(burst(x, ground, 40, 520, 900, 3), 800, col.primary, INK.white, hit); flash(col.emphasis, 0.26, 420, hit);
        // Small arcs crawl over it while it lies there.
        [560, 700, 830, 940].forEach(function (at, i) { var s = i % 2 ? 1 : -1; bolt(x + s * 30 * k, ground - 8, x + s * rnd(70, 130) * k, ground + rnd(-26, 14) * k, 1, 170, at); });
        [[0.5, 5.5, 520, 0], [0.16, 2.2, 360, 60], [0.86, 2.2, 360, 110]].forEach(function (b) { bolt(W * b[0], -10, x + rnd(-10, 10), ground - 40 * k, b[1], b[2], struck + b[3]); }); flash(col.primary, 0.42, 560, struck);
        [[0.3, 1.9, 1640], [0.74, 1.9, 1960], [0.44, 1.6, 2340]].forEach(function (b) { bolt(W * b[0], -10, x + rnd(-14, 14), y - 26 * k, b[1], 340, b[2]); });
        add(620, function (p) { ring(x, y, 40 + W * 0.75 * out(p), 9 * (1 - p), rgba(col.emphasis, (1 - p) * 0.8)); ring(x, y, 30 + W * 0.5 * out(p), 3 * (1 - p), rgba(INK.white, 1 - p)); }, 1580); sparks(burst(x, y, 60, 620, 700, 3), 900, col.primary, INK.white, 1580);
      },
      calm: function (t, s) {
        clouds(t, 0.13); if (!s.next) s.next = t + 3; if (t < s.next) return; s.next = t + rnd(4, 9);
        var x = rnd(0.4, 1) * W; bolt(x, -8, x + rnd(-80, 40), rnd(70, 130), 1.1, 300); add(300, function (p) { c.globalCompositeOperation = 'lighter'; glow(x, 0, 150, col.emphasis, 0.35 * (1 - p)); });
      },
      swap: function (d) { var y = H * 0.42; bolt(d > 0 ? -10 : W + 10, y - 40, d > 0 ? W + 10 : -10, y + 40, 3, 420); bolt(d > 0 ? -10 : W + 10, y + 50, d > 0 ? W + 10 : -10, y - 20, 1.4, 340, 60); flash(col.primary, 0.12, 300);
        // The axe is thrown across after the lightning.
        var size = Math.min(W, 460) * 0.5; add(620, function (p) { var X = d > 0 ? -size / 2 + (W + size) * p : W + size / 2 - (W + size) * p, Y = y - Math.sin(Math.PI * p) * 50; if (prop('axe', X, Y, size, d * p * 9, 1)) glow(X, Y, size * 0.5, col.emphasis, 0.3); });
      }
    },
    reactor: {
      // The rings open while the power climbs, and flash as the blast lands (190 ms in the sound).
      tap: function (x, y) {
        add(950, function (p) { var ms = p * 950, hit = ms < 190 ? 0 : 1 - out((ms - 190) / 260); glow(x, y, 80, col.info, 0.2 * clamp(ms / 190) * (1 - p)); rings(x, y, 66 + 5 * hit, clamp(ms / 190), p * 1.5, clamp((1 - p) / 0.45), hit); });
        add(420, function (p) { ring(x, y, 20 + 92 * out(p), 4 * (1 - p), rgba(col.info, (1 - p) * 0.75)); glow(x, y, 62 * (1 - p), INK.white, 0.6 * (1 - p)); }, 190);
      },
      enter: function () {
        var x = W / 2, y = H * 0.41, r = Math.min(W, H) * 0.27;
        hud(0, 2700); hexes(x, y, Math.hypot(W, H) * 0.55, 20, 1300, 0.42, 1000);
        add(2700, function (p) { var fit = clamp(p / 0.36), lit = p < 0.37 ? 0 : clamp((p - 0.37) / 0.07), a = clamp((1 - p) / 0.16), z = 1 + 1.6 * Math.pow(clamp((p - 0.84) / 0.16), 2); dial(x, y, r * z, p * 4.5, a, fit, lit); });
        add(720, function (p) { ring(x, y, r + W * 0.9 * out(p), 14 * (1 - p), rgba(col.info, (1 - p) * 0.7)); ring(x, y, r + W * 0.55 * out(p), 4 * (1 - p), rgba(INK.plasma, 1 - p)); }, 1200); flash(col.info, 0.24, 700, 1200);
      },
      calm: function (t) { c.globalAlpha = 0.42; dial(W - 10, 4, 72, t * 0.4, 1, 1, 0.75 + 0.2 * Math.sin(t * 1.7)); },
      swap: function (d) { add(460, function (p) { var x = d > 0 ? W * out(p) : W * (1 - out(p)), g = c.createLinearGradient(x - d * 130, 0, x, 0), a = 1 - p; g.addColorStop(0, rgba(col.info, 0)); g.addColorStop(1, rgba(col.info, 0.34 * a)); c.fillStyle = g; c.fillRect(Math.min(x, x - d * 130), 0, 130, H); line([[x, 0], [x, H]], 2.4, rgba(INK.plasma, a)); brackets(x, H * 0.42, 26, 10, p * 2, 2, rgba(col.emphasis, a)); }); }
    },
    spell: {
      tap: function (x, y) {
        // Three shields swing in from different angles and lock into one.
        add(1250, function (p) { var a = clamp((1 - p) / 0.3), q = out(p / 0.38), t = p * 3; circle(x, y, 74 * back(p / 0.3), t, a, out(p / 0.32), (1 - q) * 1.25 + 0.001, 0.5); if (q < 1) { circle(x, y, 74 * q, -t, a * (1 - q) * 0.8, 1, 1.2 * (1 - q), 2.3); circle(x, y, 60 * q, t, a * (1 - q) * 0.8, 1, 1.3 * (1 - q), 1.4); } });
        portal(x, y, function (p) { return 78 * back(p / 0.3); }, 1100, 210, 62);
        add(380, function (p) { glow(x, y, 120 * (1 - p), col.primary, 0.7 * (1 - p)); });
      },
      enter: function () {
        var x = W / 2, y = H * 0.42, r = Math.min(W, H) * 0.43, open = function (p) { return r * (p < 0.86 ? back(p / 0.3) : Math.max(0, 1 - Math.pow((p - 0.86) / 0.12, 2))); };
        add(2900, function (p) { var s = open(p); if (s < 2) return; var g = c.createRadialGradient(x, y, s * 0.2, x, y, s); g.addColorStop(0, rgba(INK.timeGreen, 0.55)); g.addColorStop(1, rgba(INK.night, 0.72)); c.fillStyle = g; c.beginPath(); c.arc(x, y, s, 0, TAU); c.fill(); if (p > 0.24 && p < 0.86) { var q = (p - 0.24) / 0.62; circle(x, y, s * 0.86, q * 2.6, clamp(q * 5) * clamp((1 - q) / 0.12), out(q / 0.35), 1.1 * (1 - out(q / 0.4)), 0.6); } });
        portal(x, y, open, 2900, 900, 150); flash(INK.ember, 0.14, 700, 250);
      },
      calm: function (t) { c.save(); c.globalAlpha = 0.42; circle(W - 6, 6, 104, t * 0.2, 1, 1); c.restore(); embers(t, 0.6); },
      swap: function (d) { var a = d > 0 ? 0 : W; portal(a, H * 0.42, function (p) { return W * 1.15 * out(p); }, 620, 380, 120); }
    },
    smash: {
      tap: function (x, y) { split(x, y, 118); dust(x, y, 74, 700, 0.11); chips(x, y, 14, 420, 850); },
      enter: function () {
        var x = W / 2, y = H * 0.52, k = Math.min(W, 460) / 175;
        add(2100, function (p) { var f = clamp(p / 0.2), d = f * f * f, up = clamp((p - 0.72) / 0.28); fist(x, y - (1 - d) * H * 0.95 - up * up * H + (p > 0.2 ? Math.sin((p - 0.2) * 90) * 9 * Math.pow(clamp(1 - (p - 0.2) * 4), 2) : 0), k, 1); });
        [0, 260].forEach(function (d, i) { later(420 + d, function () { quake(x, y + 34 * k, W * (0.75 - i * 0.2)); }); }); rubble(x, y + 34 * k, 34, 880, 1500, 420); flash(col.primary, 0.4, 520, 420);
      },
      calm: function (t) { embers(t, 1); c.globalCompositeOperation = 'lighter'; c.save(); c.translate(W * 0.75, 0); c.scale(2.2, 0.8); glow(0, 0, 95 + 12 * Math.sin(t * 1.5), col.primary, 0.2); c.restore(); },
      swap: function (d) { var x = d > 0 ? W * 0.82 : W * 0.18; quake(x, H * 0.5, 170); rubble(x, H * 0.5, 14, 560, 900); }
    },
    shield: {
      tap: toss,
      enter: function () {
        var x = W / 2, y = H * 0.41, r = Math.min(W, H) * 0.3, m = 34;
        hurl([[-60, H * 0.8], [W - m, H * 0.56], [m, H * 0.3], [W * 0.72, m + 30], [x, y]], 40, 215, 0);
        add(1800, function (p) {
          var q = back(p / 0.16), up = clamp((p - 0.86) / 0.14), size = 40 + (r - 40) * q + up * up * W, turn = pic('shield') && pic('shieldTurn'), t = p * 1800 / 500, over = clamp((t - 1) / 0.3);
          // Swings round, then the still picture fades in over the last angle.
          if (turn && over < 1) swing(turn, x, y, size, t, 1);
          if (!turn || over > 0) shield(x, y, size, turn ? 0 : 12 * Math.exp(-p * 7), 0, turn ? over * (1 - up) : 1 - up);
          var g = clamp((p - 0.3) / 0.3); if (g > 0 && g < 1) { c.save(); c.beginPath(); c.arc(x, y, r, 0, TAU); c.clip(); c.translate(x - r * 1.6 + g * r * 3.2, y); c.rotate(0.45); c.fillStyle = rgba(INK.white, 0.34); c.fillRect(-16, -r * 2, 32, r * 4); c.fillRect(26, -r * 2, 7, r * 4); c.restore(); } }, 860);
        clang(x, y, 890, W * 0.8); flash(col.emphasis, 0.2, 480, 890);
      },
      calm: function (t) { c.globalAlpha = 0.42; shield(W - 4, 2, 88, t * 0.25, 0, 1); },
      swap: function (d) { hurl([[d > 0 ? -50 : W + 50, H * 0.52], [d > 0 ? W - 20 : 20, H * 0.4], [d > 0 ? W * 0.3 : W * 0.7, -60]], 34, 250, 0); }
    },
    claw: {
      tap: function (x, y) { rake(x, y, 165, -0.75 + rnd(-0.15, 0.15), 3, 620, 0); hexes(x, y, 96, 11, 720, 0.8, 70, col.primary); add(460, function (p) { ring(x, y, 12 + 84 * out(p), 4 * (1 - p), rgba(col.primary, 1 - p)); }, 60); sparks(burst(x, y, 16, 280, 300, 2.2), 520, col.primary, INK.white, 60); },
      enter: function () {
        var x = W / 2, y = H * 0.38, k = Math.min(W, 460) / 215;
        add(2900, function (p) { var a = clamp(p / 0.1) * clamp((1 - p) / 0.14), g = c.createRadialGradient(x, y, 20, x, y, H * 0.6); g.addColorStop(0, rgba(INK.nightViolet, 0.92)); g.addColorStop(1, rgba(INK.nightViolet, 0.5)); c.globalAlpha = a; c.fillStyle = g; c.fillRect(0, 0, W, H); });
        add(1850, function (p) { var blink = p > 0.5 && p < 0.57 ? Math.abs(p - 0.535) / 0.035 : 1; panther(x, y + 14 * (1 - out(p / 0.4)), k * (1 + 0.05 * p), out((p - 0.2) / 0.12) * blink, (p - 0.36) / 0.5, clamp(p / 0.16) * clamp((1 - p) / 0.12), p * 2.6); }, 100);
        rake(x, H * 0.44, Math.hypot(W, H) * 0.92, -0.95, 4, 1000, 1700); hexes(x, H * 0.44, Math.hypot(W, H) * 0.6, 22, 1150, 0.65, 1760, col.primary); flash(col.primary, 0.3, 500, 1740);
      },
      calm: function (t) { c.globalAlpha = 0.5; for (var j = 0; j < 5; j++) for (var i = 0; i < 7; i++) { var X = W - i * 24 + (j & 1) * 12, Y = 6 + j * 21, a = clamp(1.05 - Math.hypot(i / 6, j / 4.4)) * (0.35 + 0.65 * Math.pow(0.5 + 0.5 * Math.sin(t * 1.6 - i * 0.7 - j * 0.9), 3)); if (a > 0.02) hex(X, Y, 12.5, rgba(col.primary, a), i * j % 3 === 1 ? rgba(col.primary, a * 0.3) : 0); } },
      swap: function (d) { rake(W / 2, H * 0.42, W * 1.25, d > 0 ? -0.35 : Math.PI + 0.35, 4, 620, 0); }
    },
    tide: {
      tap: function (x, y) { var f = rnd(0, TAU); add(880, function (p) { var g = out(p / 0.5), a = clamp((1 - p) / 0.4); ribbon(x, y, 26 + 34 * g, f + p * 3.4, 4.9 * g + 0.2, 24 * (1 - p * 0.5), a, p * 2); }); splash(x, y, 26, 300, 760, 60); },
      enter: function () {
        var x = W / 2, y = H * 0.42, r = Math.min(W, H) * 0.34;
        add(2500, function (p) { var g = out(p / 0.5), a = clamp((1 - p) / 0.2), z = 1 + 0.9 * Math.pow(clamp((p - 0.78) / 0.22), 2); ribbon(x, y, r * z * (0.55 + 0.45 * g), -2.6 + p * 5, 5.5 * g + 0.2, 74 * Math.sin(Math.PI * clamp(p * 0.8 + 0.2)), a, p * 5); if (p > 0.12) { g = out((p - 0.12) / 0.5); ribbon(x, y, r * z * 0.56 * (0.55 + 0.45 * g), 0.8 - p * 6, 5 * g + 0.2, 40, a * 0.95, p * 6); } });
        splash(x, y, 80, 620, 1300, 300); flash(col.primary, 0.14, 700, 200);
      },
      calm: function (t) { c.globalAlpha = 0.6; scales(W - 6, -6, 24, 0.75, t); },
      swap: function (d) { add(640, function (p) { var a = clamp((1 - p) / 0.4), g = out(p / 0.75); ribbon(d > 0 ? -W * 0.1 : W * 1.1, H * 0.9, H * 0.52, d > 0 ? -1.75 : -Math.PI + 1.75, (d > 0 ? 1 : -1) * 1.5 * g, 64, a, p * 3); }); splash(d > 0 ? W * 0.8 : W * 0.2, H * 0.5, 24, 340, 700, 220); }
    },
    ink: {
      tap: function (x, y) { rush(x, y, 58, 112, 40, 340); impact(x, y, 48); },
      enter: function () {
        var x = W / 2, y = H * 0.44, k = Math.min(W, 460) / 220;
        rush(x, y, W * 0.36, Math.hypot(W, H) / 1.6, 110, 1500); impact(x, y, W * 0.44, 1500);
        add(1500, function (p) { var a = clamp((1 - p) / 0.14), hit = back((p - 0.1) / 0.16); if (p < 0.1) return; shout(x + Math.sin(p * 95) * 3 * (1 - p), y, k * (2.4 - 1.4 * hit), -0.12, a); });
      },
      calm: function (t) { halftone(W, 0, 190, 11, 4.4, 0.3, t); },
      swap: function (d) { var ys = [], i; for (i = 0; i < 46; i++) ys.push([rnd(0, 1), rnd(1, 7), rnd(0, 0.35), rnd(0.4, 1)]); add(460, function (p) { c.fillStyle = rgba(col.primary, 1 - p * p); ys.forEach(function (l) { var q = clamp((p - l[2]) / 0.6), x = d > 0 ? -W * 0.6 + q * W * 1.8 : W * 1.6 - q * W * 1.8, w = W * l[3] * d; c.beginPath(); c.moveTo(x, l[0] * H); c.lineTo(x - w, l[0] * H - l[1] / 2); c.lineTo(x - w, l[0] * H + l[1] / 2); c.fill(); }); }); }
    },
    petals: {
      tap: function (x, y) { add(1000, function (p) { flower(x, y, 34 * back(p / 0.3), p * 1.4, clamp((1 - p) / 0.4)); }); scatter(x, y, 20, 420, 1400); add(520, function (p) { ring(x, y, 12 + 62 * out(p), 3 * (1 - p), rgba(col.primary, 1 - p)); }); },
      enter: function () {
        var night = isDark(), k = Math.min(W, 460) / 200;
        add(3000, function (p) { var a = clamp((1 - p) / 0.18), g = clamp(p / 0.5); if (night) moon(W * 0.36, H * 0.3 + 60 * (1 - out(p / 0.35)), W * 0.2, a * clamp(p * 6)); branch(W + 6, H * 0.1, k, g, a, p * 5); });
        scatter(0, 0, 90, 0, 3200, true);
      },
      calm: function (t) { c.save(); c.globalAlpha = 0.5; branch(W + 4, -4, 0.62, 1, 1, t); c.restore(); ambient.forEach(function (b, i) { var k = (t * b.v + b.o) % 1; petal(W * b.x - 60 * k + Math.sin(t + i) * 16, -12 + 300 * k, 4 + b.s * 5, t * b.w + i, Math.cos(t * 1.7 + i), 0.6 * Math.sin(Math.PI * k)); }); },
      swap: function (d) { var l = [], i; for (i = 0; i < 46; i++) l.push([rnd(-0.5, 0), rnd(0.05, 0.95), rnd(5, 13), rnd(0, TAU), rnd(1.3, 2)]); add(820, function (p) { l.forEach(function (s, i) { var u = s[0] + p * s[4]; petal(d > 0 ? u * W : W - u * W, s[1] * H + Math.sin(p * 7 + s[3]) * 34, s[2], s[3] + p * 9 * d, Math.cos(p * 12 + i), clamp((1 - p) / 0.3)); }); }); }
    },
    aura: {
      tap: function (x, y) { gather(x, y, 95, 26, 300); add(620, function (p) { orb(x, y, p < 0.45 ? 24 * out(p / 0.45) : 24 + 40 * out((p - 0.45) / 0.3), p < 0.45 ? 1 : clamp((1 - p) / 0.55), p * 3); }); add(460, function (p) { ring(x, y, 20 + 100 * out(p), 7 * (1 - p), rgba(col.primary, 1 - p)); }, 270); sparks(burst(x, y, 28, 420, 0, 2.8), 520, col.primary, INK.white, 270); },
      enter: function () {
        var x = W / 2, y = H * 0.6, r = W * 0.17;
        flare(x, H * 0.94, W * 0.46, H * 0.95, 220, 1700); gather(x, y, W * 0.85, 90, 1150);
        add(1950, function (p) { var g = p < 0.58 ? out(p / 0.58) : 1; orb(x + Math.sin(p * 110) * 2 * g, y, r * g * (1 + 0.05 * Math.sin(p * 70)), clamp((1 - p) / 0.2), p * 4); });
        [[0.12, 0.2, 350], [0.88, 0.3, 560], [0.2, 0.85, 760], [0.84, 0.8, 900]].forEach(function (b) { bolt(x, y, W * b[0], H * b[1], 1.5, 260, b[2]); });
        beam(x, y, x, -80, W * 0.4, 900, 1130); flash(col.primary, 0.42, 620, 1130); add(620, function (p) { ring(x, y, r + W * 0.8 * out(p), 10 * (1 - p), rgba(col.emphasis, 1 - p)); }, 1130); sparks(burst(x, y, 60, 700, 300, 3), 900, col.primary, INK.white, 1130);
      },
      calm: function (t) { embers(t, 1); },
      swap: function (d) { var y = H * 0.44, a = d > 0 ? 0 : W; beam(a, y, W - a + 40 * d, y, 70, 560); sparks(burst(W - a, y, 26, 460, 200, 2.6), 520, col.primary, INK.white, 120); }
    },
    leaf: {
      tap: function (x, y) {
        add(780, function (p) { var g = p < 0.42 ? back(p / 0.42) : 1 + 1.1 * out((p - 0.42) / 0.35); whirl(x, y, 34 * g, p < 0.42 ? 1 : clamp((1 - p) / 0.5), p * 5); });
        gather(x, y, 90, 18, 330); add(460, function (p) { ring(x, y, 24 + 96 * out(p), 6 * (1 - p), rgba(INK.chakra, 1 - p)); spiral(x, y, 30 + 80 * out(p), 2.4, p * 6, 3 * (1 - p), rgba(INK.chakraPale, 0.8 * (1 - p))); }, 330); gust(x, y, 7, 110, 1000, 330); sparks(burst(x, y, 20, 380, 0, 2.4), 460, INK.chakra, INK.white, 330);
      },
      enter: function () {
        var x = W / 2, y = H * 0.4, k = Math.min(W, 460) / 390, r = W * 0.16;
        add(2050, function (p) { var a = clamp(p / 0.12) * clamp((1 - p) / 0.14), g = c.createRadialGradient(x, y, 20, x, y, H * 0.6); g.addColorStop(0, rgba(INK.foxDark, 0.75 * a)); g.addColorStop(1, rgba(INK.black, 0.78 * a)); c.fillStyle = g; c.fillRect(0, 0, W, H); tails(x, y + 74 * k, k * 1.12, clamp(p / 0.42), a, p * 3); fox(x, y + 26 * k + 8 * (1 - out(p / 0.3)), k * 0.95, out((p - 0.3) / 0.12), a * clamp((p - 0.08) / 0.16)); });
        gather(x, H * 0.66, W * 0.7, 70, 1050, 1100); add(1250, function (p) { whirl(x, H * 0.66, r * (p < 0.78 ? back(p / 0.4) * (1 + 0.04 * Math.sin(p * 80)) : 1 + 3.4 * out((p - 0.78) / 0.22)), p < 0.78 ? 1 : 1 - (p - 0.78) / 0.22, p * 9); }, 1150);
        add(620, function (p) { ring(x, H * 0.66, r + W * 0.85 * out(p), 12 * (1 - p), rgba(INK.chakra, 1 - p)); spiral(x, H * 0.66, r + W * 0.6 * out(p), 3, p * 5, 5 * (1 - p), rgba(INK.chakraPale, 1 - p)); }, 2125); flash(INK.chakra, 0.3, 520, 2125); gust(x, H * 0.62, 26, W * 0.75, 1500, 2100);
      },
      calm: function (t) {
        c.save(); c.globalAlpha = 0.45; spiral(W - 12, 8, 92, 3.2, t * 0.35, 9, rgba(col.primary, 0.35)); spiral(W - 12, 8, 92, 3.2, t * 0.35, 3, col.primary); c.restore();
        ambient.forEach(function (b, i) { var q = (t * b.v * 0.55 + b.o) % 1; leaflet(W * b.x - 120 * q + Math.sin(t * 1.2 + i) * 16, 230 * q - 12, 6 + b.s * 4, t * b.w + i, Math.cos(t * 1.4 + i), 0.7 * Math.sin(Math.PI * q)); });
      },
      swap: function (d) { [[0.36, 0, 24], [0.44, 80, 30], [0.52, 160, 22]].forEach(function (s) { add(480, function (p) { var x = d > 0 ? -40 + (W + 80) * p : W + 40 - (W + 80) * p, y = H * s[0] - 30 * Math.sin(Math.PI * p); line([[x - d * 150, y + 6], [x, y]], 2, rgba(INK.steelBright, 0.35)); line([[x - d * 80, y - 7], [x, y - 7]], 1.2, rgba(col.primary, 0.6)); shuriken(x, y, s[2], p * 26 * d, 1); }, s[1]); }); gust(d > 0 ? W * 0.75 : W * 0.25, H * 0.44, 12, 150, 1000, 240); }
    },
    curse: {
      tap: function (x, y) { drain(x, y, 108, 740); },
      enter: function () {
        var x = W / 2, y = H * 0.56, k = Math.min(W, 460) / 205, far = Math.hypot(W, H); starfall(x, H * 0.45, 90, 2900);
        add(1500, function (p) { gaze(x, H * 0.27, k, out((p - 0.14) / 0.14) * (p > 0.5 && p < 0.58 ? Math.abs(p - 0.54) / 0.04 : 1), clamp(p / 0.12) * clamp((1 - p) / 0.16)); }, 250);
        add(1250, function (p) { var q = clamp((p - 0.36) / 0.64), d = W * 0.32 * (1 - q * q), t = q * q * 7, r = W * 0.075 * back(p / 0.25); sphere(x - Math.cos(t) * d, y - Math.sin(t) * d * 0.7, r, INK.hollowBlue, 1, p * 4); sphere(x + Math.cos(t) * d, y + Math.sin(t) * d * 0.7, r, INK.hollowRed, 1, p * 4 + 2); }, 600);
        gather(x, y, W * 0.8, 60, 520, 1420); add(1050, function (p) { var b = p < 0.3 ? 0.6 + 0.5 * out(p / 0.3) - 0.35 * clamp((p - 0.2) / 0.1) : 0.75 + 9 * Math.pow((p - 0.3) / 0.7, 1.7); sphere(x, y, W * 0.1 * b, INK.hollowPurple, p < 0.6 ? 1 : (1 - p) / 0.4, p * 7); }, 1840);
        add(700, function (p) { ring(x, y, far * 0.7 * out(p), 16 * (1 - p), rgba(INK.hollowPurple, 1 - p)); ring(x, y, far * 0.5 * out(p), 4 * (1 - p), rgba(INK.white, 1 - p)); }, 2170); flash(INK.hollowPurple, 0.4, 600, 2170); rift(x, y, W * 0.6, 8, 520, 2170);
        // Gets the whirlpool of the tap ready, a little at a time.
        later(3000, function work() { if (whirlpool()) later(30, work); });
      },
      calm: function (t) { c.save(); c.translate(W - 14, 12); c.rotate(-0.5); c.scale(1, 0.46); c.globalAlpha = 0.6; glow(0, 0, 130, INK.hollowPurple, 0.5); for (var i = 0; i < 7; i++) ring(0, 0, 46 + i * 9, 2.2 - i * 0.2, rgba([col.primary, col.emphasis, INK.hollowRed][i % 3], 0.8 - i * 0.09), t * (1.5 - i * 0.15) + i, t * (1.5 - i * 0.15) + i + 4.4); c.restore(); c.fillStyle = INK.void; c.beginPath(); c.arc(W - 14, 12, 24, 0, TAU); c.fill(); ring(W - 14, 12, 25, 1.4, rgba(INK.white, 0.55 + 0.2 * Math.sin(t * 1.4))); },
      swap: function (d) { for (var i = 0; i < 6; i++) (function (n) { var y = H * (0.2 + n * 0.11), a = (n % 2 ? 0.2 : -0.24) * d; add(430, function (p) { var q = out(p / 0.25), f = p < 0.4 ? 1 : (1 - p) / 0.6, l = W * 1.3; c.translate(W / 2, y); c.rotate(a); if (d < 0) c.scale(-1, 1); line([[-l / 2, 0], [-l / 2 + l * q, 0]], 9 * f, rgba(INK.hollowRed, 0.3 * f)); line([[-l / 2, 0], [-l / 2 + l * q, 0]], 4 * f, rgba(INK.black, f)); line([[-l / 2, -1], [-l / 2 + l * q, -1]], 1.3, rgba(INK.white, f)); }, n * 45); })(i); }
    },
    shadow: {
      tap: function (x, y) { add(1250, function (p) { var o = back(p / 0.16) * clamp((1 - p) / 0.14); pool(x, y, 62 * o, clamp(o), p * 6); knight(x, y, 0.62, out((p - 0.1) / 0.24) * (1 - Math.pow(clamp((p - 0.74) / 0.22), 2)), 1, clamp((p - 0.3) / 0.08), true); }); flare(x, y, 58, 120, 26, 900, [col.primary, col.primary, col.emphasis]); },
      enter: function () {
        var x = W / 2, y = H * 0.66, k = Math.min(W, 460) / 270;
        add(2900, function (p) { var a = clamp(p / 0.1) * clamp((1 - p) / 0.14), g = c.createLinearGradient(0, 0, 0, H); g.addColorStop(0, rgba(INK.shade, 0.8 * a)); g.addColorStop(1, rgba(INK.shade, 0.95 * a)); c.fillStyle = g; c.fillRect(0, 0, W, H); });
        flare(x, y + 14, W * 0.55, H * 0.55, 130, 2700, [col.primary, col.primary, col.emphasis]);
        add(2700, function (p) {
          var o = out(p / 0.16), end = clamp((1 - p) / 0.12), lit = clamp((p - 0.42) / 0.05); pool(x, y, W * 0.62 * o, end, p * 8);
          [[-0.36, 0.62, 0.14, -14], [0.36, 0.62, 0.18, -14], [-0.2, 0.8, 0.1, -4], [0.2, 0.8, 0.12, -4]].forEach(function (s) { knight(x + W * s[0], y + s[3], k * s[1], out((p - s[2]) / 0.26), end, lit, false); }); knight(x, y + 10, k * 1.16, out((p - 0.16) / 0.28), end, lit, true);
        });
        add(500, function (p) { ring(x, y - 100 * k, 20 + W * 0.7 * out(p), 6 * (1 - p), rgba(col.emphasis, 1 - p)); }, 1150); flash(col.primary, 0.26, 520, 1150); notice(x, H * 0.13, Math.min(W * 0.78, 330), 92, 'LEVEL UP', 1450, 1400);
      },
      calm: function (t) { embers(t, 1); c.save(); c.globalAlpha = 0.5; c.translate(W - 34, 34); c.rotate(t * 0.25); [30, 40].forEach(function (r, i) { c.rotate(TAU / 8 * i - t * 0.5 * i); c.lineWidth = 1.6; c.strokeStyle = i ? col.primary : col.emphasis; c.strokeRect(-r / 1.4, -r / 1.4, r * 1.43, r * 1.43); }); c.restore(); glow(W - 34, 34, 26 + 5 * Math.sin(t * 2), col.primary, 0.7); },
      swap: function (d) { var y = H * 0.43; slash(W / 2, y, W * 1.6, d > 0 ? -0.3 : Math.PI + 0.3, 520); slash(W / 2, y, W * 1.5, d > 0 ? 0.34 : Math.PI - 0.34, 480, 110); flare(d > 0 ? W * 0.8 : W * 0.2, H * 0.62, 90, 260, 34, 900, [col.primary, col.primary, col.emphasis]); }
    },
    voyage: {
      tap: function (x, y) { var s = x < W / 2 ? 1 : -1; stretch(s > 0 ? W + 40 : -40, Math.min(H - 40, y + 190), x + s * 26, y + 12, 620); later(170, function () { impact(x, y, 74, 420); }); coins(x, y, 7, 330, 900, 180); },
      enter: function () {
        var x = W / 2, k = Math.min(W, 460) / 300, level = H * 0.6;
        add(3000, function (p) {
          var a = clamp(p / 0.1) * clamp((1 - p) / 0.12), t = p * 3, i; c.save(); c.globalAlpha = a; var g = c.createLinearGradient(0, 0, 0, level); g.addColorStop(0, INK.sky); g.addColorStop(1, INK.skyLow); c.fillStyle = g; c.fillRect(0, 0, W, H);
          c.save(); c.translate(x, level - 60); c.rotate(t * 0.12); for (i = 0; i < 18; i++) { c.rotate(TAU / 18); c.beginPath(); c.moveTo(0, 0); c.lineTo(H, -H * 0.075); c.lineTo(H, H * 0.075); c.closePath(); c.fillStyle = rgba(INK.pollen, 0.22); c.fill(); } c.restore();
          c.fillStyle = INK.pollen; c.beginPath(); c.arc(x, level - 60, W * 0.24 * back(p / 0.2), 0, TAU); c.fill(); c.restore();
          var go = p < 0.8 ? -W * 0.75 * (1 - out(p / 0.42)) : W * 1.1 * Math.pow((p - 0.8) / 0.2, 2); ship(x + go, level + 4, k, t, a); sea(level + 34 * k, t * 1.6, a);
        });
        coins(x, level + 10, 34, 700, 1500, 1250); add(480, function (p) { ring(x, level, 20 + W * 0.6 * out(p), 8 * (1 - p), rgba(INK.pollen, 1 - p)); }, 1250);
      },
      calm: function (t) { hat(W - 30, 20, 0.58, 0.3 + Math.sin(t * 1.1) * 0.07, 0.5); ambient.slice(0, 4).forEach(function (b, i) { var q = (t * b.v * 0.35 + b.o) % 1; bird(W * (1.1 - q * 1.2), 26 + i * 19 + Math.sin(t + i) * 5, 7 + b.s * 5, Math.sin(t * 5 + i), 0.35 * Math.sin(Math.PI * q)); }); },
      swap: function (d) { swell(d, 760); }
    },
    wall: {
      tap: function (x, y) { cable(-10, H + 10, x, y, 620, 0); cable(W + 10, H + 10, x, y, 620, 60); slash(x, y, 230, -0.62, 520, 230); slash(x, y, 230, 0.62 + Math.PI, 480, 310); steam(x, y + 20, 60, 90, 9, 900, 300, 0.45); },
      enter: function () {
        var x = W / 2, k = Math.min(W, 460) / 185, y = H * 0.6;
        add(3000, function (p) {
          var a = clamp(p / 0.08) * clamp((1 - p) / 0.12), up = out((p - 0.17) / 0.24), shut = clamp((p - 0.8) / 0.1), g = c.createLinearGradient(0, 0, 0, H); g.addColorStop(0, rgba(INK.dusk, 0.95 * a)); g.addColorStop(0.6, rgba(INK.duskLow, 0.92 * a)); g.addColorStop(1, rgba(INK.dusk, 0.95 * a)); c.fillStyle = g; c.fillRect(0, 0, W, H);
          if (up > 0) { glow(x, y - 70 * k, W * 0.75, INK.sparkGold, 0.3 * a * (1 - shut)); giant(x + Math.sin(p * 5) * 3, y - 27 * k + 190 * k * (1 - up), k, a * (1 - shut), clamp((p - 0.4) / 0.06) * (0.8 + 0.2 * Math.sin(p * 40))); }
          rampart(y + H * 0.5 * (1 - out(p / 0.12)), a); [-1, 1].forEach(function (s) { grip(x + s * 66 * k, y, k * 0.72, back((p - (s > 0 ? 0.3 : 0.26)) / 0.1) * (1 - shut), a); });
        });
        // After the sky, so the strike shows in front of it.
        [[0.5, 5, 700], [0.2, 2.2, 420], [0.82, 2.2, 460]].forEach(function (b, i) { bolt(W * b[0], -10, x + (i - 1) * 40, y, b[1], b[2], 420 + i * 70); }); flash(INK.sparkGold, 0.42, 560, 430);
        steam(x, y + 10, W * 0.55, H * 0.55, 26, 1900, 1050, 0.42); cable(-10, H, W * 0.74, H * 0.2, 800, 1950); cable(W + 10, H, W * 0.26, H * 0.2, 800, 2010); slash(x, H * 0.4, Math.hypot(W, H), -0.7, 640, 2330); slash(x, H * 0.4, Math.hypot(W, H), 0.7, 600, 2470); steam(x, H * 0.55, W * 0.6, H * 0.5, 18, 1300, 2450, 0.6);
      },
      calm: function (t) { ambient.forEach(function (b, i) { var q = (t * b.v * 0.5 + b.o) % 1; if (i < 5) bird(W * (1.1 - q * 1.2) + i * 7, 22 + i * 15 + Math.sin(t * 0.8 + i) * 8, 7 + b.s * 6, Math.sin(t * 6 + i * 2), 0.5 * Math.sin(Math.PI * q)); else glow(W * b.x, 130 - 150 * q, 40 + 40 * q, INK.steam, 0.12 * Math.sin(Math.PI * q)); }); },
      swap: function (d) { var a = d > 0 ? -10 : W + 10, b = W - a; cable(a, H * 0.5, b, H * 0.3, 560, 0); cable(a, H * 0.56, b, H * 0.44, 560, 70); slash(W / 2, H * 0.42, W * 1.5, d > 0 ? -0.14 : Math.PI + 0.14, 480, 170); }
    },
    blade: {
      tap: function (x, y) { var a = -0.62 + rnd(-0.12, 0.12) + (Math.random() < 0.3 ? 1.24 : 0); slash(x, y, 215, a, 560); slash(x, y, 150, a + 1.35, 460, 110); add(420, function (p) { ring(x, y, 10 + 66 * out(p), 2.4 * (1 - p), rgba(col.emphasis, 1 - p)); }, 60); sparks(burst(x, y, 24, 330, 520, 2.6), 620, col.primary, col.emphasis); },
      enter: function () {
        var x = W / 2, y = H * 0.4, k = Math.min(W, 460) / 315, d = Math.hypot(W, H) * 1.15;
        add(2500, function (p) { sun(x, y + 90 * (1 - out(p / 0.3)), W * 0.33, clamp(p * 7) * clamp((1 - p) / 0.14), p * 4); });
        add(1450, function (p) { var q = out(p / 0.24), go = clamp((p - 0.86) / 0.14); katana(x - 66 * k - (1 - q) * W + go * W * 1.3, y + 32 * k + (1 - q) * 130 - go * 260, k, -0.42, 1, (p - 0.38) / 0.36); }, 350);
        slash(x, y, d, -0.42, 700, 1640); slash(x, y, d, 0.78, 640, 1830); sparks(burst(x, y, 44, 560, 500, 2.8), 800, col.primary, col.emphasis, 1700);
      },
      calm: function (t) { sun(W - 34, 30, 56, 0.32, t * 0.3); embers(t, 0.7); },
      swap: function (d) { slash(W / 2, H * 0.42, W * 1.7, d > 0 ? -0.2 : Math.PI + 0.2, 560); sparks(burst(d > 0 ? W * 0.85 : W * 0.15, H * 0.36, 18, 340, 520, 2.4), 520, col.primary, col.emphasis, 90); }
    },
    trick: {
      tap: function (x, y) {
        add(620, function (p) { var q = clamp((p - 0.35) / 0.3), r = 78 * (1 - q * q), i; for (i = 0; i < 6; i++) { var t = TAU * i / 6 + p * 1.6; knife(x + Math.cos(t) * r, y + Math.sin(t) * r, 0.5, t - TAU / 4, clamp(p / 0.12) * clamp((0.75 - p) / 0.1)); } });
        add(620, function (p) { ring(x, y, 20 + 74 * out(p), 4 * (1 - p), rgba(col.emphasis, 1 - p)); glow(x, y, 90 * (1 - p), col.emphasis, 0.9 * (1 - p)); }, 400); shards(x, y, 20, 130, 720, 400);
      },
      enter: function () {
        var x = W / 2, k = Math.min(W, 460, H * 0.62) / 235, y = Math.max(H * 0.44, 192 * k); veil(INK.night, 3000); flare(x, H * 0.95, W * 0.7, H * 0.62, 34, 2700, [INK.trickMid, INK.trickMid, col.emphasis]);
        // The scepter rises behind the helmet, its stone alight.
        add(2650, function (p) { var a = clamp((p - 0.14) / 0.1) * clamp((1 - p) / 0.05), d = 235 * k, u = -(1 - out((p - 0.14) / 0.24)) * 120, X = x + 62 * k, Y = y - 6 * k - u; if (a && prop('scepter', X, Y, d, 0.42, a)) glow(X + 0.36 * d * Math.sin(0.42), Y - 0.36 * d * Math.cos(0.42), 34 * k, col.info, a * (0.65 + 0.2 * Math.sin(p * 40))); }, 120);
        add(2650, function (p) {
          // One figure becomes three; the doubles flicker, then only light is left.
          var s = out((p - 0.4) / 0.14) * W * 0.36, on = clamp((p - 0.4) / 0.06) * clamp((1 - p) / 0.08), i; for (i = -1; i < 2; i += 2) if (on) trickster(x + i * s, y + 46, k * 0.62, 1, on * (0.5 + 0.14 * Math.sin(p * 30 + i)), 9);
          trickster(x, y + 60 * (1 - out(p / 0.25)), k, out((p - 0.2) / 0.1), clamp(p / 0.14) * clamp((1 - p) / 0.05), p * 2.9);
        }, 120);
        [[-0.32, 46, 26], [0.32, 46, 26], [0, 0, 60]].forEach(function (s) { shards(x + s[0] * W, y + s[1], s[2], W * 0.8, 900, 2640); }); flash(col.emphasis, 0.28, 600, 2640);
      },
      calm: function (t) { threads(t, 0.5); },
      swap: function (d) { var x = d > 0 ? W * 0.82 : W * 0.18; door(x, H * 0.42, W * 0.3, H * 0.5, 640);
        // The cube is carried off through the doorway.
        var from = d > 0 ? -40 : W + 40, size = Math.min(W, 460) * 0.24; add(560, function (p) { var q = p * p * (3 - 2 * p), X = from + (x - from) * q, Y = H * 0.42 - Math.sin(Math.PI * q) * 34, z = size * (1 - 0.75 * clamp((p - 0.7) / 0.3)), a = clamp((1 - p) / 0.12); if (!pic('cube')) return; glow(X, Y, z * 1.5, col.info, 0.8 * a); prop('cube', X, Y, z, d * p * 1.2, a); glow(X, Y, z * 0.6, INK.white, 0.35 * a); });
        sparks(burst(x, H * 0.42, 26, 320, 120, 2.4), 620, INK.sparkGold, INK.spark, 90); }
    },
    merc: {
      tap: function (x, y) { hole(x, y, 9, 0); hole(x + rnd(24, 46), y - rnd(20, 44), 8, 95); hole(x - rnd(24, 46), y + rnd(14, 40), 8, 190); },
      enter: function () {
        var x = W / 2, y = H * 0.42, k = Math.min(W, 460, H * 0.62) / 205, l = k * 0.86; veil(INK.dusk, 3000); slash(x, y, W * 1.5, -0.78, 520); slash(x, y, W * 1.5, 0.78, 520, 130);
        add(2700, function (p) {
          var q = back((p - 0.05) / 0.16), a = clamp(p / 0.06) * clamp((1 - p) / 0.07), wink = clamp((p - 0.56) / 0.04) * clamp((0.7 - p) / 0.04), drop = 90 * (1 - q); c.globalAlpha = a;
          for (var s = -1; s < 2; s += 2) { c.save(); c.beginPath(); c.rect(0, 0, W, y + drop + 84 * k); c.clip(); c.translate(x, y + drop); c.scale(s, 1); if (!prop('katana', 26 * k, -34 * k, 330 * k, -0.86, 1)) katana(62 * k, 50 * k, l, 2.2, 1, 0); c.restore(); } merc(x, y + drop, k, 1, wink, 1);
        }, 200);
        bubble(x + W * 0.1, Math.max(44, y - 128 * k), 'Ooh. Good choice!', 1450, 1150); hole(W * 0.16, H * 0.66, 11, 2380); hole(W * 0.84, H * 0.6, 12, 2480); hole(W * 0.7, H * 0.76, 10, 2580);
      },
      calm: function (t) { var b = t % 7, w = b > 5 && b < 5.5 ? 1 : 0, o = b > 2 && b < 2.15 ? 0.1 : 1; c.beginPath(); c.rect(0, 0, W, 76); c.clip(); merc(W - 38, 38 + Math.sin(t * 0.9) * 2, 0.4, o, w, 0.55); },
      swap: function (d) { slash(W / 2, H * 0.36, W * 1.6, d > 0 ? -0.3 : Math.PI + 0.3, 520); slash(W / 2, H * 0.48, W * 1.6, d > 0 ? 0.24 : Math.PI - 0.24, 520, 110); sparks(burst(d > 0 ? W * 0.8 : W * 0.2, H * 0.42, 20, 340, 500, 2.4), 520, col.primary, INK.white, 90); }
    },
    heist: {
      tap: function (x, y) { add(520, function (p) { var a = 1 - p, r = 34 + 44 * out(p), i; for (i = 0; i < 36; i++) { var t = TAU * i / 36 + Math.floor(p * 9) * 0.17; line([[x + Math.cos(t) * r, y + Math.sin(t) * r], [x + Math.cos(t) * (r + (i % 3 ? 5 : 10)), y + Math.sin(t) * (r + (i % 3 ? 5 : 10))]], 1.6, rgba(col.primary, a)); } glow(x, y, 80 * a, col.emphasis, 0.7 * a); }); notes(x, y, 13, 330, 1150, 60); sparks(burst(x, y, 12, 260, 480, 2), 460, col.emphasis, INK.white); },
      enter: function () {
        var x = W / 2, y = H * 0.42, r = Math.min(W, 460, H * 0.62) * 0.42, k = r / 108; veil(INK.suitVeil, 3100);
        add(2950, function (p) {
          var turn = clamp(p / 0.28), wheel = Math.floor(turn * 6) + out((turn * 6 % 1) * 2.4), swing = out((p - 0.31) / 0.2), a = clamp(p / 0.07) * clamp((1 - p) / 0.1); vault(x, y, r, wheel, swing, a); if (swing <= 0) return;
          c.save(); c.globalAlpha = a; c.beginPath(); c.arc(x, y, r * 0.99, 0, TAU); c.rect(0, 0, W, y); c.clip(); c.beginPath(); c.rect(x - r * (2 * Math.cos(swing * 1.45) - 1) * -1, 0, W, H); c.clip(); robber(x, y + r * 0.9 * (1 - out((p - 0.36) / 0.2)) - 4, k * 0.86, clamp((p - 0.55) / 0.06), 1, (p - 0.36) * 3.6); c.restore();
          var g = back((p - 0.46) / 0.14); prop('gold', x, y + r * (1.7 - 0.6 * g), r * 1.3, 0, a * clamp((p - 0.46) / 0.05));
        });
        notes(0, 0, 46, 0, 2100, 1000, 1); flash(INK.sparkGold, 0.22, 700, 960); sparks(burst(x, y, 34, 460, 260, 2.6), 900, INK.sparkGold, INK.white, 960);
      },
      calm: function (t) { var s = t % 6, w = Math.floor(t / 6) * 1.6 + (s < 1 ? out(s) * 1.6 : 1.6); vault(W - 4, 2, 64, w, 0, 0.45); ambient.forEach(function (b, i) { if (i > 4) return; var q = (t * b.v * 0.9 + b.o) % 1; note(W * (0.2 + b.x * 0.6) + Math.sin(t + i * 2) * 18, -14 + 78 * q, 9, t * b.w * 0.5 + i, Math.cos(t * 2 + i), 0.5 * Math.sin(Math.PI * q)); }); },
      swap: function (d) { notes(d > 0 ? -30 : W + 30, H * 0.45, 26, 0, 900, 0, 0, d * W * 1.7); }
    },
    feral: {
      tap: function (x, y) { rake(x, y, 175, -0.95, 3, 600, 0); rake(x, y, 175, Math.PI + 0.95, 3, 600, 110); sparks(burst(x, y, 24, 360, 520, 2.6), 560, INK.sparkGold, INK.white, 60); add(380, function (p) { glow(x, y, 90 * (1 - p), INK.white, 0.6 * (1 - p)); }); },
      enter: function () {
        var x = W / 2, y = H * 0.38, k = Math.min(W, 460, H * 0.62) / 215, d = Math.hypot(W, H); veil(INK.cowlVeil, 3000);
        add(2850, function (p) { var a = clamp(p / 0.08) * clamp((1 - p) / 0.06); cowl(x, y + 20 * (1 - out(p / 0.3)), k * (1 + 0.05 * p), out((p - 0.14) / 0.08), a, p * 3.4); });
        add(2300, function (p) {
          // Fists rise and cross, the blades snap out, then both arms rip apart.
          var up = out(p / 0.24), snap = out((p - 0.32) / 0.05), go = Math.pow(clamp((p - 0.8) / 0.2), 2), jolt = p > 0.32 ? Math.sin(p * 160) * 5 * Math.pow(clamp(1 - (p - 0.32) * 6), 2) : 0;
          for (var s = -1; s < 2; s += 2) { c.save(); c.translate(x, y + H * 0.36 + (1 - up) * H * 0.5 + jolt); c.scale(s, 1); talons(k * (62 + go * 150), -go * H * 0.1, k * 0.9, -0.5 + go * 1.3, snap, (p - 0.4) / 0.2, clamp((1 - p) / 0.06)); c.restore(); }
        }, 500);
        rake(x, H * 0.44, d * 0.95, -0.95, 3, 900, 2360); rake(x, H * 0.44, d * 0.95, Math.PI + 0.95, 3, 900, 2470); sparks(burst(x, H * 0.44, 50, 620, 420, 3), 850, INK.sparkGold, INK.white, 2400); flash(INK.white, 0.26, 420, 2380);
      },
      calm: function (t) { talons(W + 2, -10 + Math.sin(t * 0.9) * 2, 0.56, Math.PI + 0.72, 0.85 + 0.15 * Math.sin(t * 0.7), (t % 5) / 1.2, 0.6); },
      swap: function (d) { rake(W / 2, H * 0.42, W * 1.4, d > 0 ? -0.22 : Math.PI + 0.22, 3, 600, 0); sparks(burst(d > 0 ? W * 0.85 : W * 0.15, H * 0.38, 24, 380, 520, 2.6), 560, INK.sparkGold, INK.white, 80); }
    },
    chaos: {
      tap: function (x, y) {
        tendrils(x, y, 100, 10, 720);
        // The white-hot point under the finger.
        add(240, function (p) { var a = Math.pow(1 - p, 1.6); c.globalCompositeOperation = 'lighter'; glow(x, y, 60 * (0.7 + 0.5 * out(p)), INK.chaos, 0.9 * a); glow(x, y, 25 * (1 - 0.4 * p), INK.white, a); });
        sparks(burst(x, y, 10, 150, -90, 1.8), 620, INK.chaos, INK.chaosHot, 60);
      },
      enter: function () {
        var x = W / 2, y = H * 0.41, k = Math.min(W, 460, H * 0.62) / 225, far = Math.hypot(W, H) * 0.62; veil(INK.chaosVeil, 3000); wisps(x, y, function (p) { return W * (0.62 - 0.2 * out(p)); }, 12, 2700, INK.chaos, INK.chaosHot);
        add(2500, function (p) { witch(x, y - 12 * out(p), k * (1 + 0.06 * p), out((p - 0.34) / 0.08), p * 2.5, clamp(p / 0.2) * clamp((1 - p) / 0.06)); }, 200);
        // The spell book opens between the hands.
        add(1900, function (p) { var a = clamp(p / 0.12) * clamp((1 - p) / 0.1), d = Math.min(W * 0.6, 300), Y = H * 0.73 + 26 * (1 - out(p / 0.3)) + Math.sin(p * 9) * 4; if (!pic('book')) return; glow(x, Y, d * 0.7, INK.chaos, a * 0.8); arrive('book', x, Y, d, p * 1.9, a); shine('book', x, Y, d, (p - 0.66) / 0.3, INK.chaosHot); }, 700);
        for (var i = 0; i < 2; i++) (function (s) { var hx = x + s * W * 0.34, hy = H * 0.72; add(1900, function (p) { var a = clamp(p / 0.2) * clamp((1 - p) / 0.1), r = 24 + 12 * out(p) + Math.sin(p * 40) * 2; c.globalCompositeOperation = 'lighter'; glow(hx, hy, r * 2.4, INK.chaos, a * 0.8); glow(hx, hy, r * 0.8, INK.white, a); }, 700); wisps(hx, hy, function (p) { return 58 * out(p * 2); }, 6, 1900, INK.chaos, INK.chaosHot, 700); })(i ? 1 : -1);
        hexes(x, y, far, 24, 1250, 0.85, 2300, INK.chaos); add(900, function (p) { ring(x, y, far * out(p), 14 * (1 - p), rgba(INK.chaosHot, 1 - p)); glow(x, y, far * 0.8 * (1 - p), INK.chaos, 0.8 * (1 - p)); }, 2300); flash(INK.chaos, 0.3, 600, 2300);
      },
      calm: function (t, s) { c.globalCompositeOperation = 'lighter'; glow(W - 10, 4, 90 + 8 * Math.sin(t), INK.chaos, 0.4); for (var i = 0; i < 6; i++) { var pts = [], j; for (j = 0; j <= 24; j++) { var u = j / 24, th = 1.5 + u * 1.9 + Math.sin(t * 0.5 + i) * 0.25, d = 24 + i * 9 + Math.sin(u * 6 + t * 1.2 + i * 1.7) * 6; pts.push([W + 4 + Math.cos(th) * d, Math.sin(th) * d]); } line(pts, 7, rgba(INK.chaos, 0.1)); line(pts, 1.3, rgba(i % 2 ? INK.chaosHot : INK.chaos, 0.5)); } embers(t, 0.6); },
      swap: function (d) { var a = d > 0 ? 0 : W; wisps(a, H * 0.42, function (p) { return W * 1.25 * out(p); }, 16, 720, INK.chaos, INK.chaosHot); add(620, function (p) { ring(a, H * 0.42, W * 1.2 * out(p), 10 * (1 - p), rgba(INK.chaosHot, 0.8 * (1 - p))); glow(a, H * 0.42, W * 0.9 * (1 - p), INK.chaos, 0.6 * (1 - p)); }); }
    }
  };
  function isDark() { return getComputedStyle(root).colorScheme === 'dark'; }
  function embers(t, k) {
    c.globalCompositeOperation = 'lighter';
    ambient.forEach(function (b, i) { var q = (t * b.v * 1.3 + b.o) % 1; glow(W * b.x + Math.sin(t * 1.3 + i * 2) * 12, 210 - 230 * q, 3 + b.s * 5, i % 3 ? col.primary : col.emphasis, 0.8 * k * Math.sin(Math.PI * q)); });
  }

  // ---- sound ------------------------------------------------------------
  var audio = null, desk = null, mix = null, sleep = 0;
  function noise(at, dur, type, f0, f1, vol, q) {
    var n = Math.ceil(audio.sampleRate * dur), b = audio.createBuffer(1, n, audio.sampleRate), d = b.getChannelData(0);
    for (var i = 0; i < n; i++) d[i] = Math.random() * 2 - 1;
    var s = audio.createBufferSource(), f = audio.createBiquadFilter(); s.buffer = b; f.type = type; f.Q.value = q || 0.8;
    f.frequency.setValueAtTime(f0, at); f.frequency.exponentialRampToValueAtTime(f1, at + dur);
    s.connect(f); f.connect(shape(at, dur, vol)); s.start(at); s.stop(at + dur);
  }
  function tone(at, dur, type, f0, f1, vol) {
    var o = audio.createOscillator(); o.type = type; o.frequency.setValueAtTime(f0, at); o.frequency.exponentialRampToValueAtTime(f1, at + dur);
    o.connect(shape(at, dur, vol)); o.start(at); o.stop(at + dur);
  }
  // Quick start, long fade. `rise` is how much of the time goes to the start.
  function shape(at, dur, vol, rise) {
    var g = audio.createGain(); g.gain.value = 0.0001; g.gain.setValueAtTime(0.0001, at); g.gain.exponentialRampToValueAtTime(vol, at + (rise ? dur * rise : Math.min(0.012, dur / 4)));
    g.gain.exponentialRampToValueAtTime(0.0001, at + dur); g.connect(mix); return g;
  }
  // Struck metal: overtones that do not line up, the high ones dying first.
  function strike(at, f, dur, vol) {
    [1, 1.506, 2.76, 3.91, 5.4, 6.83].forEach(function (m, i) { tone(at, dur / (1 + i * 0.55), 'sine', f * m, f * m * 0.997, vol / (1 + i * 0.7)); tone(at, dur / (1 + i * 0.6), 'sine', f * m * 1.004, f * m, vol / (2.4 + i)); });
    noise(at, 0.035, 'highpass', 3600, 2600, vol * 2.2);
  }
  // A struck plate of hard metal: many overtones, evenly spread but never in tune, which is what makes a clang and
  // not a bell. The low ones come in pairs a few beats apart, so it shimmers; the high ones die first.
  function plate(at, f, dur, vol) {
    var rate = audio.sampleRate, len = Math.ceil(rate * dur), b = audio.createBuffer(1, len, rate), d = b.getChannelData(0), s = audio.createBufferSource(), g = audio.createGain(), i, j, w, k, r, m, y, y1, y2, a;
    for (i = 0; i < 26; i++) {
      j = i < 20 ? i : i - 20; w = TAU * (f * (1 + 0.52 * j + 0.2 * Math.sin(j * 2.4)) * rnd(0.996, 1.004) + (i < 20 ? 0 : rnd(4, 8))) / rate; if (w > 2) continue;
      r = Math.exp(-6 * (1 + j * 0.3) / len); m = Math.min(len, Math.ceil(len / (1 + j * 0.3))); a = rnd(0.6, 1) / (1 + j * 0.13); k = 2 * r * Math.cos(w); y1 = 0; y2 = -a * Math.sin(w) / r;
      for (var n = 0; n < m; n++) { y = k * y1 - r * r * y2; y2 = y1; y1 = y; d[n] += y; }
    }
    for (i = 0; i < 40; i++) d[i] *= i / 40;
    for (i = 0; i < 480; i++) d[len - 1 - i] *= i / 480;
    s.buffer = b; g.gain.value = vol; s.connect(g); g.connect(mix); s.start(at);
  }
  // The knock of the blow itself, under the ring.
  function knock(at, f, vol) { tone(at, 0.15, 'sine', f, f * 0.45, vol); noise(at, 0.06, 'bandpass', f * 7, f * 3, vol * 1.1, 0.9); noise(at, 0.018, 'highpass', 4200, 2600, vol * 0.8); }
  // An animal throat: a rough low note, shaken fast and muffled.
  function growl(at, dur, f, vol, shake) {
    var o = audio.createOscillator(), low = audio.createBiquadFilter(), g = audio.createGain(), by = audio.createOscillator(), deep = audio.createGain();
    o.type = 'sawtooth'; o.frequency.setValueAtTime(f, at); o.frequency.linearRampToValueAtTime(f * 1.35, at + dur * 0.35); o.frequency.linearRampToValueAtTime(f * 0.7, at + dur);
    low.type = 'lowpass'; low.Q.value = 3; low.frequency.setValueAtTime(260, at); low.frequency.linearRampToValueAtTime(900, at + dur * 0.35); low.frequency.linearRampToValueAtTime(200, at + dur);
    g.gain.value = 0.55; deep.gain.value = 0.45; by.frequency.setValueAtTime(shake, at); by.frequency.linearRampToValueAtTime(shake * 0.7, at + dur);
    by.connect(deep); deep.connect(g.gain); o.connect(low); low.connect(g); g.connect(shape(at, dur, vol, 0.3));
    [o, by].forEach(function (n) { n.start(at); n.stop(at + dur); }); noise(at + dur * 0.1, dur * 0.8, 'bandpass', 420, 240, vol * 0.4, 1.4);
  }
  function thunder(at, vol) { noise(at, 0.1, 'highpass', 2600, 1100, vol); noise(at + 0.02, 0.35, 'bandpass', 1500, 180, vol * 0.9); noise(at + 0.05, 1.9, 'lowpass', 700, 45, vol * 1.3); noise(at + 0.4, 1.5, 'lowpass', 240, 50, vol); tone(at + 0.01, 0.9, 'sine', 84, 30, vol); }
  // Air torn by lightning: `n` bursts at chance moments, crowded and loudest at the start, each dying within
  // `fade` seconds. Many short ones make a crack, a few long ones a roll; no two sound the same.
  function tear(at, dur, n, fade, f0, f1, vol) {
    var rate = audio.sampleRate, len = Math.ceil(rate * dur), b = audio.createBuffer(1, len, rate), d = b.getChannelData(0), hits = [[0, 1]], i, u, e = 0, k = Math.exp(-1 / (rate * fade));
    for (i = 1; i < n; i++) { u = Math.pow(Math.random(), 1.6) * 0.85; hits.push([Math.floor(len * u), rnd(0.4, 1) * Math.pow(1 - u, 1.7)]); }
    hits.sort(function (p, q) { return p[0] - q[0]; });
    for (i = 0; i < len; i++) { while (hits.length && hits[0][0] <= i) e = Math.max(e, hits.shift()[1]); d[i] = (Math.random() * 2 - 1) * e * Math.min(1, (len - i) / (len * 0.15)); e *= k; }
    var s = audio.createBufferSource(), low = audio.createBiquadFilter(), g = audio.createGain(); s.buffer = b; g.gain.value = vol; low.type = 'lowpass'; low.Q.value = 0.7;
    low.frequency.setValueAtTime(f0, at); low.frequency.exponentialRampToValueAtTime(f1, at + dur); s.connect(low); low.connect(g); g.connect(mix); s.start(at); s.stop(at + dur);
  }
  function thwip(at, vol) { noise(at, 0.045, 'highpass', 5200, 2600, vol); noise(at + 0.03, 0.15, 'bandpass', 1100, 6200, vol, 2.6); tone(at + 0.02, 0.07, 'triangle', 1900, 420, vol * 0.3); noise(at + 0.17, 0.05, 'lowpass', 1400, 500, vol * 0.7); }
  // A soft airy swish that settles: falling band of air, then a low, quiet landing.
  function flick(at, vol) { noise(at, 0.11, 'bandpass', 3000, 850, vol, 1.1); noise(at + 0.07, 0.08, 'lowpass', 650, 220, vol * 0.45); }
  // Plays a list of samples made here, brought to the same loudness first.
  function clip(at, d, rate, vol) {
    var top = 0, i, n = d.length, b = audio.createBuffer(1, n, rate), s = audio.createBufferSource(), g = audio.createGain(), e = Math.min(n, Math.ceil(rate * 0.01));
    for (i = 0; i < n; i++) if (d[i] > top) top = d[i]; else if (-d[i] > top) top = -d[i];
    for (i = 0; i < e; i++) d[n - 1 - i] *= i / e;
    b.getChannelData(0).set(d); s.buffer = b; g.gain.value = vol / (top || 1); s.connect(g); g.connect(mix); s.start(at);
  }
  // Air that goes round: a soft hiss through a narrow opening that passes by again and again, `from` times a second at
  // the start and `to` at the end. `rise` is how much of the time it grows louder.
  function eddy(at, dur, f0, f1, from, to, vol, rise) {
    var rate = 16000, n = Math.ceil(rate * dur), d = new Float32Array(n), turn = -0.25, low = 0, band = 0, k = 0, near = 0, i;
    for (i = 0; i < n; i++) {
      var u = i / n; turn += (from + (to - from) * u * u) / rate;
      if (!(i & 15)) { near = 0.5 + 0.5 * Math.sin(TAU * turn); k = 2 * Math.sin(Math.PI * Math.min(3000, f0 * Math.pow(f1 / f0, u) * (0.72 + 0.56 * near)) / rate); }
      var a = Math.min(1, u / rise) * Math.min(1, (1 - u) / (1 - rise) * 1.4) * (0.22 + 0.78 * near * near);
      low += k * band; band += k * ((Math.random() * 2 - 1) * a - low - 0.42 * band); d[i] = band;
    }
    clip(at, d, rate, vol);
  }
  // A hard point dragged over metal. It does not slide, it skips: tiny knocks, closer together the faster it moves,
  // each one ringing the metal for a moment. `f` is the metal's lowest note, `grit` the knocks a second at full speed.
  function scrape(at, dur, f, grit, vol) {
    var rate = 24000, n = Math.ceil(rate * (dur + 0.06)), hit = new Float32Array(n), d = new Float32Array(n), i = 0, u, v, y1, y2, y, w, r, k;
    while (i < rate * dur) { u = i / rate / dur; v = Math.min(1, u / 0.12) * Math.pow(1 - u, 0.7) + 0.06; hit[i] += v * rnd(0.25, 1) * (Math.random() < 0.5 ? -1 : 1); i += Math.max(1, Math.round(rate / (grit * v) * rnd(0.45, 1.6))); }
    [[1, 0.007, 1], [1.41, 0.006, 0.9], [1.93, 0.012, 0.6], [2.57, 0.005, 0.7], [3.3, 0.004, 0.45]].forEach(function (m) {
      w = TAU * f * m[0] * rnd(0.97, 1.03) / rate; if (w > 2.6) return; r = Math.exp(-1 / (m[1] * rate)); k = 2 * r * Math.cos(w); y1 = y2 = 0;
      for (var j = 0; j < n; j++) { y = hit[j] * m[2] + k * y1 - r * r * y2; y2 = y1; y1 = y; d[j] += y; }
    });
    clip(at, d, rate, vol);
  }
  // `n` claws side by side, each a little higher and softer than the one before.
  function rip(t, n, step, dur, f, grit, vol) { for (var i = 0; i < n; i++) scrape(t + i * step, dur * rnd(0.9, 1.1), f * (1 + i * 0.13), grit * rnd(0.85, 1.15), vol * (1 - i * 0.1)); }
  // The thin ring left in the metal once the claws are gone.
  function shimmer(at, f, dur, vol) { [1, 1.34, 1.79, 2.31, 2.83].forEach(function (m, i) { tone(at, dur / (1 + i * 0.35), 'sine', f * m, f * m * 0.996, vol / (1 + i * 0.5)); tone(at, dur / (1 + i * 0.4), 'sine', f * m + 5 + i * 2, f * m * 0.997 + 4, vol / (1.5 + i * 0.5)); }); }
  // A big cat's throat: uneven puffs of air, `f` a second, through a mouth that opens and closes again.
  function snarl(at, dur, f, vol, open) {
    var rate = 16000, n = Math.ceil(rate * dur), x = new Float32Array(n), d = new Float32Array(n), wide = new Float32Array(n), i, q, next = 0, puff = 0, odd = 0, a = 0, m = 0;
    for (i = 0; i < n; i++) {
      if (!(i & 15)) { m = Math.sin(Math.PI * i / n); a = Math.pow(Math.sin(Math.PI * Math.pow(i / n, 0.75)), 1.3); }
      if (i >= next) { odd = 1 - odd; puff = rnd(0.7, 1) * (odd ? 1 : 0.7); for (q = 0; q < 9 && i + q < n; q++) x[i + q] += puff * a * 2.2 * Math.sin(Math.PI * (q + 1) / 10); next = i + rate / (f * (0.85 + 0.35 * m) * rnd(0.94, 1.07)); }
      x[i] += (Math.random() * 2 - 1) * a * (0.05 + puff * 0.8); puff *= 0.9895; wide[i] = open * m;
    }
    [[230, 0.006, 1, 0], [520, 0.0045, 0.75, 0.3], [980, 0.003, 0.4, 0.8], [1750, 0.002, 0.2, 1], [2900, 0.0014, 0.12, 1]].forEach(function (m) {
      var w = TAU * m[0] * (0.9 + 0.2 * open) / rate, r = Math.exp(-1 / (m[1] * rate)), k = 2 * r * Math.cos(w), rr = r * r, g = m[2] * (1 - r), still = g * (1 - m[3]), more = g * m[3], y1 = 0, y2 = 0, y, j;
      for (j = 0; j < n; j++) { y = x[j] + k * y1 - rr * y2; y2 = y1; y1 = y; d[j] += y * (still + more * wide[j]); }
    });
    clip(at, d, rate, vol);
  }
  // Stored force let go all at once: a push of air over a deep, falling note.
  function release(at, vol) { noise(at, 0.42, 'lowpass', 950, 90, vol, 1.2); tone(at, 0.4, 'sine', 132, 38, vol * 0.9); noise(at + 0.01, 0.3, 'bandpass', 700, 3000, vol * 0.7, 1); }
  // A bright, unsteady hum, the sound of the violet light.
  function glint(at, dur, f, to, vol) { [1, 1.503, 2.01, 2.99].forEach(function (m, i) { tone(at, dur * (1 - i * 0.14), 'sine', f * m, to * m, vol / (1 + i)); tone(at, dur * (1 - i * 0.16), 'sine', f * m * 1.013, to * m * 1.009, vol / (1.4 + i)); }); }
  function claws(at, vol) { [0, 0.04, 0.08, 0.12].forEach(function (d, i) { noise(at + d, 0.13, 'bandpass', 2300 + i * 350, 7200, vol, 1.8); tone(at + d, 0.16, 'sine', 3100 + i * 420, 2500 + i * 380, vol * 0.16); }); }
  function boom(at, vol) { tone(at, 0.75, 'sine', 110, 25, vol); noise(at, 0.3, 'lowpass', 1500, 80, vol * 0.8); [0.1, 0.19, 0.31, 0.46].forEach(function (d) { noise(at + d, 0.1, 'bandpass', rnd(350, 900), 180, vol * 0.3, 1.2); }); }
  // Breaking stone: `n` small knocks at chance moments, crowded and hardest at the start. Each rings at its own
  // pitch between f0 and f1 for a few cycles, as a stone does. Many at once make the crack, a few apart the bits falling.
  function crush(at, dur, n, f0, f1, vol) {
    var rate = audio.sampleRate, len = Math.ceil(rate * dur), b = audio.createBuffer(1, len, rate), d = b.getChannelData(0), g = audio.createGain(), s = audio.createBufferSource(), i, j, u, f, m, a, from, w, k;
    for (i = 0; i < n; i++) {
      u = i ? Math.pow(Math.random(), 1.8) * 0.92 : 0; f = f0 * Math.pow(f1 / f0, Math.random()); from = Math.floor(len * u); m = Math.min(len - from, Math.ceil(rate * 20 / f)); a = (i ? Math.pow(rnd(0.3, 1), 2) : 1) * (1 - 0.8 * u); w = TAU * f / rate; k = f / rate / 4.5;
      for (j = 0; j < m; j++) d[from + j] += a * Math.exp(-j * k) * Math.min(1, j / 12) * (Math.sin(w * j) + 0.6 * Math.sin(w * 1.58 * j) + 0.5 * (Math.random() * 2 - 1)) * (1 - j / m);
    }
    s.buffer = b; g.gain.value = vol; s.connect(g); g.connect(mix); s.start(at);
  }
  // A thick slab taking the blow: dull, short, with nothing ringing on.
  function slab(at, f, vol) { [1, 1.72, 2.9].forEach(function (m, i) { tone(at, 0.2 / (1 + i * 0.5), 'sine', f * m, f * m * 0.72, vol / (1 + i * 0.7)); }); noise(at, 0.14, 'lowpass', 1400, 160, vol * 1.5); }
  // Air beaten by something spinning, `beat` times a second.
  function whirr(at, dur, f0, f1, vol, beat) {
    var n = Math.ceil(audio.sampleRate * dur), b = audio.createBuffer(1, n, audio.sampleRate), d = b.getChannelData(0), s = audio.createBufferSource(), f = audio.createBiquadFilter();
    for (var i = 0; i < n; i++) d[i] = (Math.random() * 2 - 1) * (0.55 + 0.45 * Math.sin(TAU * beat * i / audio.sampleRate * (1 + i / n)));
    s.buffer = b; f.type = 'bandpass'; f.Q.value = 2.2; f.frequency.setValueAtTime(f0, at); f.frequency.exponentialRampToValueAtTime(f1, at + dur); s.connect(f); f.connect(shape(at, dur, vol, 0.6)); s.start(at); s.stop(at + dur);
  }
  // Power building up: close notes climbing together behind an opening filter, loudest at the end.
  function coil(at, dur, f0, f1, vol) {
    var low = audio.createBiquadFilter(); low.type = 'lowpass'; low.Q.value = 1.5;
    low.frequency.setValueAtTime(f0 * 3, at); low.frequency.exponentialRampToValueAtTime(f1 * 2.4, at + dur); low.connect(shape(at, dur, vol, 0.82));
    [[1, 0.42], [1.011, 0.42], [2.004, 0.2], [2.98, 0.1]].forEach(function (n) {
      var o = audio.createOscillator(), g = audio.createGain(); o.type = 'sawtooth'; g.gain.value = n[1];
      o.frequency.setValueAtTime(f0 * n[0], at); o.frequency.exponentialRampToValueAtTime(f1 * n[0], at + dur); o.connect(g); g.connect(low); o.start(at); o.stop(at + dur);
    });
    noise(at, dur, 'bandpass', f0 * 2, f1 * 3, vol * 0.5, 1.6);
  }
  // A blast of energy: rough air and a dropping low note, driven through one distortion so they crackle as one.
  function blast(at, dur, f, vol) {
    var n = Math.ceil(audio.sampleRate * dur), b = audio.createBuffer(1, n, audio.sampleRate), d = b.getChannelData(0), hold = 1;
    for (var i = 0; i < n; i++) { if (Math.random() < 0.006) hold = 0.35 + Math.random() * 0.65; d[i] = (Math.random() * 2 - 1) * hold; }
    var s = audio.createBufferSource(), low = audio.createBiquadFilter(), o = audio.createOscillator(), g = audio.createGain(), air = audio.createGain(), hot = audio.createWaveShaper(), curve = new Float32Array(257);
    for (i = 0; i < 257; i++) curve[i] = Math.tanh((i - 128) / 128 * 2.6); hot.curve = curve;
    s.buffer = b; low.type = 'lowpass'; low.Q.value = 1.1; low.frequency.setValueAtTime(3400, at); low.frequency.exponentialRampToValueAtTime(420, at + dur * 0.85);
    o.frequency.setValueAtTime(f, at); o.frequency.exponentialRampToValueAtTime(f * 0.27, at + dur * 0.7); g.gain.value = 0.3; air.gain.value = 2.4;
    s.connect(low); low.connect(air); air.connect(hot); o.connect(g); g.connect(hot); hot.connect(shape(at, dur, vol)); [s, o].forEach(function (x) { x.start(at); x.stop(at + dur); });
  }
  function hiss(at) { noise(at, 0.05, 'highpass', 4200, 2600, 0.25); noise(at + 0.02, 0.42, 'highpass', 5200, 2200, 0.13); }
  // Air that curls: hiss through two narrow openings that wander up and down, each on its own, in uneven gusts.
  function curl(at, dur, low, high, vol) {
    var rate = 16000, n = Math.ceil(rate * dur), b = audio.createBuffer(1, n, rate), d = b.getChannelData(0), s = audio.createBufferSource(), g = audio.createGain(), gust = 1, next = 1, a = 0, top = 0, i, u, x;
    var ways = [{ f: low, by: 6.5, at: rnd(0, 6), v: 1 }, { f: high, by: 9, at: rnd(0, 6), v: 0.75 }]; ways.forEach(function (o) { o.lo = o.band = 0; });
    for (i = 0; i < n; i++) {
      if (!(i & 31)) { u = i / n; a = Math.min(1, u / 0.06) * Math.pow(1 - u, 1.5); if (Math.random() < 0.05) next = rnd(0.35, 1.25); gust += (next - gust) * 0.12; ways.forEach(function (o) { o.k = 2 * Math.sin(Math.PI * Math.min(o.f * (1 + 0.5 * Math.sin(u * o.by + o.at) * (1 - 0.4 * u)), 2600) / rate); }); }
      x = (Math.random() * 2 - 1) * a * gust; for (var w = 0; w < 2; w++) { var o = ways[w]; o.lo += o.k * o.band; o.band += o.k * (x - o.lo - 0.16 * o.band); d[i] += o.band * o.v; }
      top = Math.max(top, Math.abs(d[i]));
    }
    s.buffer = b; g.gain.value = vol / (top || 1); s.connect(g); g.connect(mix); s.start(at);
  }
  // One sound per theme in three lengths: `enter` follows the opening scene
  // beat by beat, `swap` is a tab change and anything else is a tap.
  var SOUNDS = {
    web: function (t, how) {
      if (how === 'enter') { thwip(t, 0.6); thwip(t + 0.16, 0.5); noise(t + 0.25, 0.7, 'bandpass', 2600, 700, 0.14, 6); tone(t + 1, 0.3, 'triangle', 180, 120, 0.2); noise(t + 2.05, 0.45, 'bandpass', 700, 3000, 0.2, 6); }
      else { flick(t, 0.3); if (how === 'swap') flick(t + 0.09, 0.2); }
    },
    storm: function (t, how) {
      if (how === 'enter') {
        // The hammer falls and rings on the ground, small arcs crawl over it, lightning strikes, and two more bolts follow.
        noise(t, 0.42, 'bandpass', 1100, 220, 0.18, 1.6);
        tone(t + 0.42, 0.3, 'sine', 130, 40, 0.24); strike(t + 0.42, 310, 1.1, 0.06); tear(t + 0.42, 0.6, 14, 0.02, 2600, 300, 0.24);
        [0.56, 0.7, 0.83, 0.94].forEach(function (d) { tear(t + d, 0.08, 7, 0.004, 4600, 2000, 0.07); });
        tear(t + 1.05, 0.34, 50, 0.007, 7000, 1200, 0.3); tone(t + 1.05, 0.7, 'sine', 90, 32, 0.26); tear(t + 1.07, 2.1, 13, 0.14, 1100, 130, 0.42);
        noise(t + 1.6, 0.8, 'bandpass', 300, 1300, 0.1, 1.6); tear(t + 1.96, 0.9, 7, 0.09, 1600, 200, 0.15); tear(t + 2.34, 0.7, 5, 0.09, 1300, 200, 0.1);
      }
      else if (how === 'swap') { tear(t, 0.24, 26, 0.005, 4800, 1400, 0.24); whirr(t + 0.05, 0.56, 420, 900, 0.34, 5); tear(t + 0.04, 0.6, 4, 0.08, 700, 200, 0.2); }
      // The bolt cracks, the second one answers at 90 ms, and the thunder rolls off.
      else { tear(t, 0.24, 38, 0.006, 6000, 1300, 0.34); tear(t + 0.09, 0.2, 16, 0.006, 3600, 1000, 0.18); tone(t, 0.3, 'sine', 115, 42, 0.12); tear(t + 0.02, 1.1, 7, 0.1, 1000, 190, 0.4); }
    },
    reactor: function (t, how) {
      if (how === 'enter') { [0, 0.16, 0.32, 0.48, 0.64, 0.8].forEach(function (d, i) { noise(t + d, 0.03, 'highpass', 3000, 2000, 0.09); tone(t + d, 0.05, 'square', 420 + i * 40, 260, 0.02); }); tone(t + 0.15, 1.05, 'sawtooth', 55, 440, 0.035); tone(t + 0.15, 1.05, 'sine', 110, 1320, 0.07); tone(t + 1.2, 1.3, 'sine', 660, 640, 0.07); tone(t + 1.2, 1.3, 'sine', 990, 985, 0.04); tone(t + 1.2, 0.5, 'sine', 95, 40, 0.24); noise(t + 1.2, 0.8, 'bandpass', 3200, 500, 0.09, 1.2); }
      else if (how === 'swap') { coil(t, 0.12, 240, 520, 0.07); blast(t + 0.08, 0.32, 120, 0.055); }
      // A plate clicks, the power climbs while the rings open, and the blast lands with their flash at 190 ms.
      else { noise(t, 0.02, 'bandpass', 2400, 1700, 0.09, 2); tone(t, 0.035, 'triangle', 920, 610, 0.03); coil(t + 0.015, 0.185, 210, 860, 0.09); blast(t + 0.19, 0.42, 165, 0.075); tone(t + 0.2, 0.5, 'sine', 470, 300, 0.014); tone(t + 0.2, 0.5, 'sine', 477, 303, 0.014); }
    },
    spell: function (t, how) {
      var n = how === 'enter' ? 2.4 : 0.8; noise(t, n, 'bandpass', 2600, 4600, 0.14, 4); noise(t, n * 0.6, 'bandpass', 500, 1500, 0.24, 1.4);
      for (var i = 0; i < n * 14; i++) noise(t + rnd(0, n), 0.018, 'highpass', 5200, 3800, rnd(0.03, 0.1));
      if (how === 'swap') return; [294, 440, 587, 880].forEach(function (f, i) { tone(t + i * 0.08, n, 'sine', f, f * 1.006, 0.04); });
      if (how === 'enter') { tone(t, 2.2, 'sine', 73, 74, 0.13); strike(t + 0.72, 523, 1.7, 0.035); noise(t + 2.45, 0.35, 'bandpass', 1800, 300, 0.12, 1.4); }
    },
    smash: function (t, how) {
      if (how === 'enter') { noise(t, 0.42, 'bandpass', 900, 200, 0.12, 1.2); boom(t + 0.42, 0.46); boom(t + 0.68, 0.24); growl(t + 0.85, 1.25, 72, 0.4, 31); }
      else if (how === 'swap') boom(t, 0.3);
      // A fist into concrete: a snap and a thump, a second give as the cracks run out, then bits falling.
      else { crush(t, 0.08, 34, 700, 5200, 0.17); slab(t + 0.004, 150, 0.22); crush(t + 0.08, 0.13, 18, 600, 3200, 0.1); crush(t + 0.18, 0.75, 20, 800, 3400, 0.085); }
    },
    shield: function (t, how) {
      if (how === 'enter') { [0.215, 0.43, 0.645].forEach(function (d, i) { noise(t + d - 0.2, 0.19, 'bandpass', 500, 1500, 0.09, 2); strike(t + d, 760 + i * 90, 0.6, 0.05); }); noise(t + 0.66, 0.2, 'bandpass', 600, 2200, 0.1, 2); strike(t + 0.88, 587, 2.6, 0.12); tone(t + 0.88, 0.3, 'sine', 150, 70, 0.2); }
      else if (how === 'swap') { noise(t, 0.21, 'bandpass', 600, 2200, 0.1, 2); strike(t + 0.21, 880, 1.2, 0.08); }
      // A rush of air, a knock as it hits at 170 ms, and a long shimmering ring.
      else { noise(t, 0.19, 'bandpass', 500, 1900, 0.04, 1.6); knock(t + 0.17, 210, 0.1); plate(t + 0.17, 520, 1.6, 0.023); }
    },
    claw: function (t, how) {
      if (how === 'enter') {
        // A breath in the dark, a growl as the eyes open, then four claws through the screen.
        tone(t, 1.7, 'sine', 48, 55, 0.09); noise(t + 0.05, 0.45, 'bandpass', 420, 900, 0.035, 0.8);
        snarl(t + 0.42, 1.2, 40, 0.3, 1); glint(t + 0.8, 0.9, 150, 320, 0.008);
        noise(t + 1.62, 0.16, 'bandpass', 600, 3800, 0.18, 1.1); rip(t + 1.7, 4, 0.03, 0.26, 1150, 1200, 0.1); tone(t + 1.72, 0.6, 'sine', 120, 34, 0.26); noise(t + 1.72, 0.5, 'lowpass', 900, 80, 0.2); shimmer(t + 1.85, 1180, 1.2, 0.012);
      }
      else if (how === 'swap') { noise(t, 0.36, 'bandpass', 300, 1900, 0.34, 1); glint(t + 0.04, 0.5, 330, 440, 0.026); rip(t + 0.03, 2, 0.05, 0.12, 2100, 1700, 0.032); }
      else { rip(t, 2, 0.02, 0.07, 2100, 1700, 0.03); release(t + 0.04, 0.2); glint(t + 0.05, 0.6, 392, 370, 0.022); }
    },
    tide: function (t, how) {
      var n = how === 'enter' ? 2 : 0.9; noise(t, n, 'bandpass', 320, 1500, 0.5, 0.9); noise(t + 0.15, n * 0.8, 'highpass', 3000, 5200, 0.08); tone(t, 0.5, 'sine', 210, 330, 0.1);
      for (var i = 0; i < n * 4; i++) { var f = rnd(700, 1500); tone(t + rnd(0.2, n), 0.07, 'sine', f, f * 1.5, 0.03); }
    },
    ink: function (t, how) { tone(t, 0.16, 'square', 190, 48, 0.2); noise(t, 0.13, 'lowpass', 3200, 300, 0.6); if (how === 'enter') { noise(t + 0.12, 0.4, 'bandpass', 1200, 3800, 0.08, 1.5); tone(t + 0.5, 0.5, 'sine', 95, 36, 0.3); noise(t + 0.5, 0.2, 'lowpass', 2200, 200, 0.26); } },
    petals: function (t, how) { (how === 'enter' ? [880, 1175, 1319, 1760, 2093, 2637] : how === 'swap' ? [1319, 1760] : [1319, 1760, 2093]).forEach(function (f, i) { tone(t + i * 0.11, 1.2, 'sine', f, f, 0.04); tone(t + i * 0.11, 0.3, 'triangle', f * 2, f * 2, 0.012); }); if (how === 'enter') noise(t, 2, 'bandpass', 500, 900, 0.04, 0.8); },
    aura: function (t, how) { var n = how === 'enter' ? 1.15 : 0.6; noise(t, n, 'bandpass', 260, 1700, 0.4, 1.2); tone(t, n, 'sawtooth', 70, 330, 0.1); tone(t, n, 'sine', 140, 660, 0.1); if (how === 'enter') { tone(t + 1.13, 0.8, 'sine', 120, 30, 0.34); noise(t + 1.13, 0.7, 'lowpass', 2400, 90, 0.24); } },
    leaf: function (t, how) {
      if (how === 'enter') { growl(t + 0.15, 1.35, 64, 0.42, 27); noise(t + 0.1, 0.9, 'lowpass', 300, 900, 0.16); whirr(t + 1.15, 1, 500, 2400, 0.4, 19); boom(t + 2.12, 0.4); noise(t + 2.12, 0.9, 'bandpass', 3200, 500, 0.3, 1); }
      else if (how === 'swap') [0, 0.08, 0.16].forEach(function (d) { whirr(t + d, 0.32, 3200, 4600, 0.3, 34); tone(t + d + 0.24, 0.12, 'sine', 3300, 3000, 0.04); });
      else { whirr(t, 0.36, 700, 2600, 0.4, 24); noise(t + 0.33, 0.4, 'bandpass', 2600, 400, 0.35, 1); tone(t + 0.33, 0.35, 'sine', 170, 48, 0.24); }
    },
    curse: function (t, how) {
      if (how === 'enter') { tone(t, 2.1, 'sine', 48, 54, 0.22); [220, 233].forEach(function (f) { tone(t + 0.2, 1.5, 'sine', f, f * 1.01, 0.04); }); tone(t + 0.6, 1.2, 'sine', 330, 660, 0.06); tone(t + 0.6, 1.2, 'triangle', 165, 82, 0.1); whirr(t + 0.9, 1.15, 300, 3000, 0.3, 13); boom(t + 2.17, 0.5); noise(t + 2.17, 1.5, 'lowpass', 1800, 60, 0.45); }
      else if (how === 'swap') [0, 0.05, 0.1, 0.15].forEach(function (d, i) { noise(t + d, 0.09, 'bandpass', 5200, 2600, 0.45, 2); tone(t + d, 0.18, 'sine', 2900 + i * 310, 2500, 0.03); });
      else {
        // A light touch, air drawn round and down the hole, and a small soft gulp.
        noise(t, 0.06, 'lowpass', 800, 260, 0.09); eddy(t, 0.5, 330, 1700, 6, 14, 0.07, 0.86);
        tone(t + 0.46, 0.17, 'sine', 230, 58, 0.22); noise(t + 0.46, 0.09, 'lowpass', 1200, 220, 0.14);
      }
    },
    shadow: function (t, how) {
      if (how === 'enter') { noise(t, 1.3, 'bandpass', 300, 900, 0.24, 2); [110, 131, 165, 220].forEach(function (f, i) { tone(t + 0.3 + i * 0.12, 1.5, 'sawtooth', f, f, 0.018); tone(t + 0.3 + i * 0.12, 1.7, 'sine', f, f, 0.05); }); tone(t + 1.15, 0.8, 'sine', 95, 32, 0.34); strike(t + 1.15, 420, 0.9, 0.04); [988, 1319, 1976].forEach(function (f, i) { tone(t + 1.5 + i * 0.09, 0.7, 'sine', f, f, 0.07); }); }
      else if (how === 'swap') [0, 0.11].forEach(function (d) { noise(t + d, 0.16, 'bandpass', 1500, 6800, 0.45, 1.3); tone(t + d + 0.04, 0.3, 'sine', 2300, 2100, 0.03); });
      else { noise(t, 0.6, 'bandpass', 240, 900, 0.35, 1.6); tone(t, 0.55, 'sine', 62, 124, 0.2); tone(t + 0.32, 0.4, 'sine', 740, 735, 0.05); }
    },
    voyage: function (t, how) {
      if (how === 'enter') { noise(t, 1.5, 'bandpass', 300, 900, 0.4, 0.8); noise(t + 1.1, 1.6, 'bandpass', 900, 280, 0.35, 0.8); strike(t + 0.45, 880, 1.2, 0.05); strike(t + 0.75, 880, 1.2, 0.05); [392, 523, 659, 784].forEach(function (f, i) { tone(t + 0.85 + i * 0.1, 0.55, 'triangle', f, f, 0.09); }); for (var i = 0; i < 16; i++) tone(t + 1.3 + rnd(0, 0.9), 0.16, 'sine', rnd(3200, 5200), 3100, 0.035); }
      else if (how === 'swap') { noise(t, 0.75, 'bandpass', 300, 1500, 0.5, 0.8); noise(t + 0.2, 0.6, 'highpass', 2600, 4200, 0.09); }
      else { tone(t, 0.17, 'sine', 190, 620, 0.12); noise(t + 0.17, 0.12, 'lowpass', 2600, 200, 0.6); tone(t + 0.17, 0.25, 'sine', 150, 45, 0.36); tone(t + 0.32, 0.22, 'sine', 560, 170, 0.09); for (var j = 0; j < 4; j++) tone(t + 0.25 + j * 0.07, 0.14, 'sine', rnd(3300, 4800), 3200, 0.03); }
    },
    wall: function (t, how) {
      if (how === 'enter') { noise(t, 0.4, 'lowpass', 400, 90, 0.4); thunder(t + 0.43, 0.32); boom(t + 0.85, 0.3); boom(t + 1, 0.24); growl(t + 1.05, 1, 44, 0.42, 17); noise(t + 1.2, 1.1, 'highpass', 2400, 3600, 0.09); hiss(t + 1.95); hiss(t + 2.01); [2.33, 2.47].forEach(function (d) { noise(t + d, 0.2, 'bandpass', 1200, 6400, 0.5, 1.2); strike(t + d + 0.04, 1650, 0.7, 0.04); }); }
      else { hiss(t); hiss(t + 0.06); strike(t + 0.1, 1200, 0.25, 0.05); noise(t + (how === 'swap' ? 0.17 : 0.23), 0.18, 'bandpass', 1200, 6400, 0.45, 1.2); if (how !== 'swap') noise(t + 0.31, 0.18, 'bandpass', 1200, 6400, 0.45, 1.2); }
    },
    blade: function (t, how) { noise(t, 0.18, 'bandpass', 1800, 7500, 0.4, 1.2); strike(t + 0.05, how === 'swap' ? 2349 : 1976, how === 'enter' ? 1.8 : 0.8, 0.07); if (how === 'enter') { [1.64, 1.83].forEach(function (d) { noise(t + d, 0.2, 'bandpass', 900, 5200, 0.4, 1); }); tone(t + 1.7, 0.6, 'sine', 100, 40, 0.18); } },
    trick: function (t, how) {
      if (how === 'enter') { tone(t, 2.4, 'sine', 65, 66, 0.2); [262, 311, 392, 466].forEach(function (f, i) { tone(t + 0.2 + i * 0.18, 1.7, 'sine', f, f * 1.004, 0.05); tone(t + 0.2 + i * 0.18, 1.7, 'triangle', f / 2, f / 2, 0.05); }); [0, 0.05].forEach(function (d) { noise(t + 1.2 + d, 0.45, 'bandpass', 1200, 4600, 0.22, 4); }); [1568, 1976, 2637, 3136, 3951].forEach(function (f, i) { tone(t + 2.64 + i * 0.05, 0.8, 'sine', f, f * 0.98, 0.05); }); noise(t + 2.62, 0.8, 'highpass', 3000, 6500, 0.16); }
      else if (how === 'swap') { tone(t, 0.55, 'sawtooth', 110, 165, 0.07); tone(t, 0.55, 'sine', 220, 440, 0.16); noise(t, 0.5, 'bandpass', 800, 3000, 0.28, 3); }
      else { noise(t + 0.18, 0.2, 'bandpass', 1600, 6400, 0.4, 1.6); strike(t + 0.38, 1568, 0.5, 0.05); [1976, 2637, 3520].forEach(function (f, i) { tone(t + 0.4 + i * 0.05, 0.5, 'sine', f, f * 0.98, 0.07); }); }
    },
    merc: function (t, how) {
      var pop = function (at, v) { noise(at, 0.05, 'highpass', 2200, 900, v); noise(at, 0.16, 'lowpass', 2800, 120, v * 1.2); tone(at, 0.14, 'sine', 170, 45, v * 0.8); }, clink = function (at) { [0, 0.11, 0.19].forEach(function (d) { tone(at + d, 0.09, 'sine', rnd(4200, 5200), 4100, 0.035); }); };
      if (how === 'enter') { [0, 0.13].forEach(function (d) { noise(t + d, 0.2, 'bandpass', 1500, 7000, 0.35, 1.2); strike(t + d + 0.04, 1865, 0.8, 0.05); }); [98, 98, 117, 131].forEach(function (f, i) { tone(t + 0.36 + i * 0.17, 0.2, 'sawtooth', f, f, 0.07); tone(t + 0.36 + i * 0.17, 0.22, 'sine', f, f, 0.16); }); tone(t + 1.16, 0.09, 'sine', 700, 1500, 0.14); tone(t + 1.7, 0.07, 'sine', 1500, 2300, 0.12); [2.38, 2.48, 2.58].forEach(function (d) { pop(t + d, 0.4); }); clink(t + 2.8); }
      else if (how === 'swap') [0, 0.11].forEach(function (d) { noise(t + d, 0.18, 'bandpass', 1500, 7200, 0.42, 1.3); strike(t + d + 0.04, 2093, 0.5, 0.04); });
      else { [0, 0.095, 0.19].forEach(function (d) { pop(t + d, 0.36); }); clink(t + 0.42); }
    },
    heist: function (t, how) {
      var click = function (at, v) { noise(at, 0.03, 'bandpass', 2600, 1500, v, 3); tone(at, 0.05, 'square', 320, 160, v * 0.14); }, riffle = function (at, n, v) { for (var i = 0; i < n; i++) noise(at + i * 0.028 + rnd(0, 0.01), 0.03, 'bandpass', rnd(2400, 4200), 1800, v, 1.4); };
      // The door comes off its seal: a knock of heavy steel, too short to ring, then a rush of air.
      var unseal = function (at) {
        [[1, 0.13, 1], [2.16, 0.075, 0.7], [4.7, 0.045, 0.5], [8.9, 0.025, 0.32]].forEach(function (m) { tone(at, m[1], 'sine', 104 * m[0], 104 * m[0] * 0.82, 0.1 * m[2]); });
        noise(at, 0.035, 'bandpass', 2300, 900, 0.13, 0.8); noise(at, 0.09, 'lowpass', 900, 160, 0.11);
        noise(at + 0.01, 0.4, 'bandpass', 3000, 900, 0.125, 0.6); noise(at + 0.01, 0.3, 'lowpass', 620, 150, 0.16);
      };
      if (how === 'enter') { for (var i = 0; i < 7; i++) click(t + i * 0.137, 0.5); tone(t + 0.92, 0.5, 'sine', 90, 34, 0.42); noise(t + 0.92, 0.25, 'lowpass', 1200, 90, 0.4); noise(t + 1, 0.7, 'bandpass', 260, 520, 0.2, 5); [73, 73, 87, 73, 98, 87].forEach(function (f, j) { tone(t + 1.1 + j * 0.24, 0.26, 'triangle', f, f, 0.26); }); [587, 698, 880].forEach(function (f, j) { tone(t + 1.55 + j * 0.24, 0.6, 'sine', f, f, 0.05); }); riffle(t + 1.2, 34, 0.16); }
      else if (how === 'swap') { riffle(t, 18, 0.32); noise(t, 0.5, 'bandpass', 600, 2600, 0.26, 1); }
      else { click(t, 0.6); click(t + 0.07, 0.5); riffle(t + 0.1, 11, 0.26); unseal(t + 0.42); }
    },
    feral: function (t, how) {
      var snikt = function (at, v) { noise(at, 0.05, 'highpass', 3200, 5200, v); noise(at + 0.03, 0.17, 'bandpass', 2400, 8200, v * 0.9, 2.2); [2350, 2820, 3290].forEach(function (f, i) { tone(at + 0.03 + i * 0.012, 0.9, 'sine', f, f * 0.995, v * 0.09); }); };
      if (how === 'enter') { tone(t, 1.2, 'sine', 50, 56, 0.2); growl(t + 0.2, 1, 66, 0.4, 27); snikt(t + 1.24, 0.5); growl(t + 1.45, 0.95, 92, 0.4, 34); [2.36, 2.47].forEach(function (d) { claws(t + d, 0.24); }); tone(t + 2.38, 0.7, 'sine', 140, 36, 0.4); }
      else if (how === 'swap') { claws(t, 0.18); snikt(t + 0.02, 0.18); }
      else { snikt(t, 0.24); claws(t + 0.05, 0.16); claws(t + 0.16, 0.14); }
    },
    chaos: function (t, how) {
      if (how === 'enter') { tone(t, 2.3, 'sine', 55, 58, 0.22); [220, 262, 330, 415].forEach(function (f, i) { tone(t + 0.15 + i * 0.15, 2, 'sine', f, f * 1.012, 0.045); tone(t + 0.15 + i * 0.15, 2, 'sine', f * 1.007, f, 0.035); }); whirr(t + 0.5, 1.75, 260, 2200, 0.26, 7); boom(t + 2.3, 0.36); noise(t + 2.3, 1.1, 'bandpass', 3000, 260, 0.26, 1); }
      else if (how === 'swap') { whirr(t, 0.55, 400, 2600, 0.42, 11); tone(t, 0.5, 'sine', 165, 330, 0.12); }
      else {
        // A soft push of air that curls away, and a few embers.
        noise(t, 0.16, 'lowpass', 1300, 220, 0.2); tone(t, 0.16, 'sine', 170, 72, 0.1); curl(t + 0.01, 0.62, 620, 1500, 0.12);
        for (var i = 0; i < 5; i++) noise(t + 0.12 + 0.45 * Math.pow((i + rnd(0, 0.8)) / 5, 1.5), rnd(0.006, 0.016), 'bandpass', rnd(2600, 5600), 2200, 0.05 * rnd(0.4, 1), 1.2);
      }
    }
  };
  // Everything passes through one limiter, with a little of a large room behind it.
  function room() {
    var n = Math.ceil(audio.sampleRate * 1.5), b = audio.createBuffer(2, n, audio.sampleRate), wet = audio.createGain(), hall = audio.createConvolver();
    for (var ch = 0; ch < 2; ch++) for (var d = b.getChannelData(ch), i = 0; i < n; i++) d[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / n, 3.2);
    desk = audio.createDynamicsCompressor(); desk.threshold.value = -14; desk.ratio.value = 8; desk.connect(audio.destination);
    hall.buffer = b; wet.gain.value = 0.22; wet.connect(hall); hall.connect(desk); desk.send = wet;
  }
  // Fades out whatever is still playing: the theme changed, or sound was switched off.
  function hush() { if (mix) { mix.gain.setTargetAtTime(0, audio.currentTime, 0.04); mix = null; } }
  function play(how) {
    if (!root || root.getAttribute('data-fx-sound') !== 'on' || !SOUNDS[name]) return;
    try {
      if (!audio) { audio = new (window.AudioContext || window.webkitAudioContext)(); room(); }
      clearTimeout(sleep); sleep = setTimeout(function () { audio.suspend(); }, 5000);
      var asked = performance.now();
      // A webview may hold sound back until the first tap; by then this one is stale.
      audio.resume().then(function () {
        if (!SOUNDS[name] || performance.now() - asked > 300) return;
        if (!mix) { mix = audio.createGain(); mix.connect(desk); mix.connect(desk.send); }
        SOUNDS[name](audio.currentTime + 0.01, how);
      });
    } catch (e) { /* no audio device: stay silent */ }
  }

  // ---- running ------------------------------------------------------------
  function moving() { return THEMES[name] && !still.matches && root.getAttribute('data-fx') !== 'off'; }
  // How sharp the canvas may be. A phone that can't keep up with a scene gets
  // one step less for as long as the app runs; the others keep the full 2.
  var SHARP = [2, 1.5, 1], step = 0, slow = 0;
  function pace(ms) {
    // Longer gaps are pauses (another scene, the app in the background).
    if (ms > 600) { slow = 0; return; }
    slow = ms > 26 ? slow + 1 : Math.max(0, slow - 0.5);
    if (slow < 8 || step === SHARP.length - 1) return;
    slow = 0; step++; size();
  }
  function size() {
    if (!canvas) return;
    var k = Math.min(window.devicePixelRatio || 1, SHARP[step]); W = window.innerWidth; H = window.innerHeight;
    canvas.width = Math.round(W * k); canvas.height = Math.round(H * k); c.setTransform(k, 0, 0, k, 0, 0); wake();
  }
  function open() {
    if (canvas) return;
    canvas = document.createElement('canvas'); canvas.className = 'ui-fx'; canvas.setAttribute('aria-hidden', 'true');
    document.body.appendChild(canvas); c = canvas.getContext('2d'); size();
  }
  function close() { clearTimeout(hold); hold = 0; cancelAnimationFrame(raf); raf = 0; items = []; if (canvas) canvas.remove(); canvas = c = null; }
  function wake() { if (!raf && canvas && !document.hidden) raf = requestAnimationFrame(frame); }
  function frame(now) {
    raf = 0; if (!canvas) return;
    var theme = THEMES[name], rest = (now - lastTouch - IDLE_MS) / 1500, calm = theme && theme.calm && rest < 1;
    if (now - last < (items.length ? FRAME_MS : CALM_MS) - 4) { wake(); return; }
    // The background motion holds still while something scrolls: the scroll needs the time.
    if (calm && !items.length && now - lastScroll < 160) { wake(); return; }
    // It has its own clock, so it goes on from where it stopped.
    clock += Math.min(now - last, 100) / 1000;
    if (busy && items.length) pace(now - last);
    busy = items.length > 0; last = now; c.clearRect(0, 0, W, H);
    // Fade the background motion out once the phone has been left alone.
    canvas.style.opacity = items.length || rest < 0 ? 1 : clamp(1 - rest);
    if (calm) { c.save(); theme.calm(clock, theme.memo = theme.memo || {}); c.restore(); }
    items = items.filter(function (i) { return now < i.t0 + i.ms; });
    items.slice().forEach(function (i) { if (now >= i.t0) { c.save(); i.draw((now - i.t0) / i.ms); c.restore(); } });
    // Through wake(): a scene that started another one has asked for the frame already.
    if (items.length || calm) wake();
  }
  // The opening scene, once its pictures are here or have taken too long.
  function begin() {
    clearTimeout(hold); hold = 0; if (!canvas) return;
    lastTouch = performance.now(); play('enter'); THEMES[name].enter(); wake();
  }
  function read() {
    root = document.querySelector('.ui-theme'); if (!root) return;
    var s = getComputedStyle(root), v = function (k) { return s.getPropertyValue(k).trim(); }, next = v('--fx').replace(/["']/g, '');
    ['primary', 'emphasis', 'info', 'text', 'surface'].forEach(function (k) { col[k] = v('--c-' + k); });
    col.font = s.fontFamily; col.warm = v('--c-danger'); col.petal = INK.white;
    var changed = next !== name; name = next;
    if (changed || root.getAttribute('data-fx-sound') !== 'on') hush();
    // Without motion there is no opening scene to follow, so the short sound does.
    if (!moving()) { if (changed) play('tap'); close(); return; }
    open(); lastTouch = performance.now();
    var coming = fetchArt();
    if (changed) { items = []; clearTimeout(hold); if (coming) hold = setTimeout(begin, 800); else begin(); }
    wake();
  }
  function start() {
    read(); if (!root) { setTimeout(start, 100); return; }
    for (var i = 0; i < 9; i++) ambient.push({ x: rnd(0.35, 1.1), o: rnd(0, 1), v: rnd(0.05, 0.11), s: rnd(0, 1), w: rnd(-0.8, 0.8) });
    // A moment later, so the new theme's variables are in force. A timer, not
    // a frame: frames stop while the app is in the background.
    var wait = 0, reread = function () { clearTimeout(wait); wait = setTimeout(read, 40); };
    new MutationObserver(reread).observe(root, { attributes: true, attributeFilter: ['data-theme', 'data-light', 'data-dark', 'data-fx', 'data-fx-sound'] });
    [still, osDark].forEach(function (m) { m.addEventListener('change', reread); });
    window.addEventListener('resize', size);
    document.addEventListener('visibilitychange', function () { if (!document.hidden) { lastTouch = performance.now(); wake(); } });
    document.addEventListener('pointerdown', function () { lastTouch = performance.now(); if (canvas) wake(); }, { passive: true, capture: true });
    document.addEventListener('scroll', function () { lastScroll = performance.now(); }, { passive: true, capture: true });
    // `click`, not touch start: a scroll never sets one off, and a keyboard press has no place to land.
    document.addEventListener('click', function (e) {
      if (!e.detail || !THEMES[name] || (e.target.closest && e.target.closest('input,textarea,select'))) return;
      var now = performance.now(); if (now - lastTap < 220) return; lastTap = now;
      var tab = THEMES[name].swap && e.target.closest && e.target.closest('.ui-tabbar__item'), on = document.querySelector('.ui-tabbar__item--active'), moved = tab && on && tab !== on;
      if (moving()) {
        open();
        if (moved) THEMES[name].swap(tab.getBoundingClientRect().left > on.getBoundingClientRect().left ? 1 : -1);
        else THEMES[name].tap(e.clientX, e.clientY);
      }
      play(moved ? 'swap' : 'tap');
    }, true);
  }
  start();
})();
