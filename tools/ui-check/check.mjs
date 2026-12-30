// Loads target/ui-gallery/index.html (written by `cargo test ui_gallery -- --ignored`)
// in Chromium at phone widths and Android font scales, and reports text that
// leaves its box, boxes that leave their card or the screen, and text that
// overlaps other text. Exit code 1 when anything is found.
//
//   node tools/ui-check/check.mjs [--shots DIR] [--only SPEC] [--themes LIST]
//       [--skip-signin]
//
// LIST holds `dark` and `light` (the default theme of each) or theme ids such
// as `swiss-light`. CHROMIUM names the browser to use.
//
// Android's font size setting reaches the WebView as textZoom, which scales
// every font size but no box: emulated here by multiplying each element's
// computed font-size.

import puppeteer from 'puppeteer-core';
import { mkdirSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const page_url = pathToFileURL(resolve(here, '../../target/ui-gallery/index.html')).href;
const args = process.argv.slice(2);
const opt = (name) => { const i = args.indexOf(name); return i >= 0 ? args[i + 1] : undefined; };
const shots = opt('--shots');
const only = opt('--only');
const widths = (opt('--widths') ?? '280,320,360,393,412,600,900').split(',').map(Number);
const scales = (opt('--scales') ?? '0.85,1,1.3,1.5').split(',').map(Number);
const themes = (opt('--themes') ?? 'dark').split(',');

// `light` -> `carbon-coral-light`, the same default the app starts with.
const theme_id = (theme) => (theme === 'dark' || theme === 'light' ? `carbon-coral-${theme}` : theme);

const browser = await puppeteer.launch({
  executablePath: process.env.CHROMIUM ?? '/usr/bin/chromium',
  headless: true,
  args: ['--no-sandbox', '--font-render-hinting=none'],
});
let problems = 0;
for (const theme of themes) for (const width of widths) for (const scale of scales) {
  const page = await browser.newPage();
  await page.setViewport({ width, height: 800, deviceScaleFactor: 2 });
  await page.emulateMediaFeatures([{ name: 'prefers-reduced-motion', value: 'reduce' }]);
  await page.goto(page_url);
  const loaded = await page.evaluate(async (id) => {
    const mode = id.endsWith('-light') ? 'light' : 'dark';
    const gal = document.querySelector('.gal');
    gal.setAttribute('data-theme', mode);
    gal.setAttribute(`data-${mode}`, id);
    await document.fonts.ready;
    // Without a rule for this id the root (dark) colours would be measured.
    return [...document.styleSheets].some((sheet) => [...sheet.cssRules].some((rule) =>
      rule.selectorText?.includes(`[data-${mode}="${id}"]`)));
  }, theme_id(theme));
  if (!loaded) {
    console.error(`Unknown theme "${theme}": the gallery has no colours for it.`);
    await browser.close();
    process.exit(2);
  }
  const found = await page.evaluate(async (scale, only) => {
    // 1. textZoom emulation: read every size first, then write.
    if (scale !== 1) {
      // Text inside `.ui-fit` inherits its (fitted) size, as it does on a phone.
      const all = [...document.querySelectorAll('.gal *')].filter((el) => !el.parentElement.closest('.ui-fit'));
      all.forEach((el) => el.classList.contains('ui-fit') && el.style.setProperty('--fit', '1'));
      const sizes = all.map((el) => parseFloat(getComputedStyle(el).fontSize));
      all.forEach((el, i) => {
        // Keep `.ui-fit`'s shrink factor working on top of the zoomed size.
        const v = el.classList.contains('ui-fit') ? `calc(${sizes[i] * scale}px * var(--fit,1))` : `${sizes[i] * scale}px`;
        el.style.setProperty('font-size', v, 'important');
      });
    }
    window.dispatchEvent(new Event('resize'));
    await new Promise((r) => setTimeout(r, 150));
    // Whole pixels first; when they are equal the exact widths decide, as in
    // the app's fitter: a tenth of a pixel too much already draws the ellipsis.
    const cut = (el) => {
      if (el.scrollWidth !== el.clientWidth) return el.scrollWidth > el.clientWidth;
      const r = document.createRange();
      r.selectNodeContents(el);
      const cs = getComputedStyle(el);
      return r.getBoundingClientRect().width + parseFloat(cs.paddingLeft) + parseFloat(cs.paddingRight)
        > el.getBoundingClientRect().width + 0.02;
    };
    // The first page of a run can take longer than that to start the text
    // fitter: wait until every line that needs shrinking has been fitted.
    const unfitted = () => [...document.querySelectorAll('.gal .ui-fit')].some((el) =>
      cut(el) && !(parseFloat(el.style.getPropertyValue('--fit')) < 1));
    for (let i = 0; i < 30 && unfitted(); i++) await new Promise((r) => setTimeout(r, 100));
    const out = [];
    const tol = 1.5;
    const label = (el) => {
      const cls = (el.className && el.className.baseVal === undefined ? el.className : '').split(' ')[0];
      return `${el.tagName.toLowerCase()}${cls ? '.' + cls : ''}`;
    };
    const clipped = (el) => {
      // Inside an ellipsis / scroll container: cut on purpose.
      for (let a = el; a && !a.classList?.contains('gal-spec'); a = a.parentElement) {
        const cs = getComputedStyle(a);
        if (cs.textOverflow === 'ellipsis' || cs.overflowX === 'auto' || cs.overflowX === 'scroll' || cs.webkitLineClamp !== 'none') return true;
      }
      return false;
    };
    for (const spec of document.querySelectorAll('.gal-spec')) {
      const name = spec.dataset.spec;
      if (only && name !== only) continue;
      const col = spec.querySelector('.ui-screen__content').getBoundingClientRect();
      const texts = [];
      const walker = document.createTreeWalker(spec, NodeFilter.SHOW_TEXT);
      for (let n = walker.nextNode(); n; n = walker.nextNode()) {
        if (!n.textContent.trim() || n.parentElement.closest('.gal-name, .ui-sr')) continue;
        const r = document.createRange();
        r.selectNodeContents(n);
        const rects = [...r.getClientRects()].filter((x) => x.width > 0);
        const parent = n.parentElement;
        // Pseudo-element text (CountUp) has no node: its parent box stands in.
        const pr = parent.getBoundingClientRect();
        for (const x of rects) {
          if (clipped(parent)) continue;
          texts.push({ x, el: parent, text: n.textContent.trim().slice(0, 40) });
          if (x.right > pr.right + tol || x.left < pr.left - tol) {
            out.push(`${name}: text "${n.textContent.trim().slice(0, 40)}" spills out of ${label(parent)} by ${Math.round(Math.max(x.right - pr.right, pr.left - x.left))}px`);
          }
        }
      }
      // 2. Boxes leaving their card / tile / row, or the screen column.
      const boxSel = '.ui-card, .ui-stat, .ui-row, .ui-link, .ui-banner, .ui-btn, .ui-badge, .ui-chip, .ui-kv, .ui-tbl-card, .ui-sheet, .ob__card, .ui-tabbar__item';
      for (const el of spec.querySelectorAll('.ui-screen__content *')) {
        if (clipped(el)) continue;
        const r = el.getBoundingClientRect();
        if (r.width === 0 && r.height === 0) continue;
        const box = el.parentElement.closest(boxSel);
        const c = box ? box.getBoundingClientRect() : col;
        if (r.right > c.right + tol || r.left < c.left - tol) {
          out.push(`${name}: ${label(el)} "${el.textContent.trim().slice(0, 30)}" leaves ${box ? label(box) : 'the screen'} by ${Math.round(Math.max(r.right - c.right, c.left - r.left))}px`);
        }
      }
      for (const el of spec.querySelectorAll('.ui-fit')) {
        if (cut(el)) out.push(`${name}: "${el.textContent.trim().slice(0, 30)}" is cut off even at the smallest size (${el.scrollWidth} > ${el.clientWidth}px, fit ${el.style.getPropertyValue("--fit") || 1})`);
      }
      // 3. Text drawn over other text.
      for (let i = 0; i < texts.length; i++) for (let j = i + 1; j < texts.length; j++) {
        const a = texts[i], b = texts[j];
        if (a.el === b.el || a.el.contains(b.el) || b.el.contains(a.el)) continue;
        const w = Math.min(a.x.right, b.x.right) - Math.max(a.x.left, b.x.left);
        const h = Math.min(a.x.bottom, b.x.bottom) - Math.max(a.x.top, b.x.top);
        if (w > 2 && h > 2) out.push(`${name}: "${a.text}" overlaps "${b.text}"`);
      }
    }
    return [...new Set(out)];
  }, scale, only);
  if (found.length) {
    problems += found.length;
    console.log(`\n[${theme} ${width}px font ${Math.round(scale * 100)}%]`);
    for (const f of found) console.log('  ' + f);
  }
  if (shots) {
    mkdirSync(shots, { recursive: true });
    const file = `${shots}/${only ? only + '-' : ''}${theme}-${width}-${Math.round(scale * 100)}.png`;
    const el = only && (await page.$(`[data-spec="${only}"]`));
    if (el) await el.screenshot({ path: file });
    else await page.screenshot({ path: file, fullPage: true });
  }
  await page.close();
}
// Sign-in screen, full window: plain, then with the keyboard open (the
// window shrinks to ~55%) and the register-number field focused.
const signin_url = page_url.replace('index.html', 'signin.html');
if (!args.includes('--skip-signin') && (!only || only === 'signin')) for (const width of widths.filter((w) => w <= 600)) for (const scale of scales) {
  for (const [label, height, focus] of [['open', 760, false], ['keyboard', 420, true], ['keyboard-small', 330, true]]) {
    const page = await browser.newPage();
    await page.setViewport({ width, height: 760, deviceScaleFactor: 2 });
    await page.emulateMediaFeatures([{ name: 'prefers-reduced-motion', value: 'reduce' }]);
    await page.goto(signin_url);
    await page.evaluate(async (scale) => {
      await document.fonts.ready;
      if (scale !== 1) {
        const all = [...document.querySelectorAll('.gal *')];
        const sizes = all.map((el) => parseFloat(getComputedStyle(el).fontSize));
        all.forEach((el, i) => el.style.setProperty('font-size', `${sizes[i] * scale}px`, 'important'));
      }
    }, scale);
    if (focus) await page.focus('input');
    await page.setViewport({ width, height, deviceScaleFactor: 2 });
    await new Promise((r) => setTimeout(r, 400));
    const found = await page.evaluate((focus) => {
      const out = [];
      const vw = innerWidth, vh = innerHeight;
      for (const el of document.querySelectorAll('.ob__card *')) {
        const r = el.getBoundingClientRect();
        const card = document.querySelector('.ob__card').getBoundingClientRect();
        if (r.width && (r.right > card.right + 1.5 || r.left < card.left - 1.5)) out.push(`signin: ${el.tagName.toLowerCase()}.${String(el.className).split(' ')[0]} leaves the card`);
      }
      if (focus) {
        const box = document.activeElement.closest('.ui-field__box').getBoundingClientRect();
        if (box.top < 0 || box.bottom > vh) out.push(`signin: focused field is off screen (top ${Math.round(box.top)}, bottom ${Math.round(box.bottom)}, window ${vh})`);
      }
      if (document.documentElement.scrollWidth > vw) out.push('signin: page scrolls sideways');
      return [...new Set(out)];
    }, focus);
    if (found.length) {
      problems += found.length;
      console.log(`\n[signin ${label} ${width}x${height} font ${Math.round(scale * 100)}%]`);
      for (const f of found) console.log('  ' + f);
    }
    if (shots) {
      mkdirSync(shots, { recursive: true });
      await page.screenshot({ path: `${shots}/signin-${label}-${width}-${Math.round(scale * 100)}.png` });
    }
    await page.close();
  }
}
await browser.close();
console.log(problems ? `\n${problems} problem(s)` : 'No layout problems found.');
process.exit(problems ? 1 : 0);
