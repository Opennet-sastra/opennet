// Unit test for src/quiet.ts: node --experimental-strip-types --test test/quiet.test.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { isQuiet, parseQuiet } from "../src/quiet.ts";

const ist = (h, m = 0) => Date.UTC(2026, 11, 23, h, m) - (5 * 60 + 30) * 60 * 1000;

test("21-7 is quiet from 9 PM to 7 AM IST", () => {
  for (const [h, m] of [[21, 0], [23, 59], [0, 0], [6, 59]]) assert.ok(isQuiet("21-7", ist(h, m)), `${h}:${m}`);
  for (const [h, m] of [[7, 0], [12, 0], [20, 59]]) assert.ok(!isQuiet("21-7", ist(h, m)), `${h}:${m}`);
});

test("off, empty and malformed specs are never quiet", () => {
  for (const s of ["off", "", undefined, "25-3", "7-7", "nine-seven"]) {
    assert.equal(parseQuiet(s), null, String(s));
    assert.ok(!isQuiet(s, ist(23)));
  }
});

test("a daytime range works too", () => {
  assert.ok(isQuiet("13-14", ist(13, 30)));
  assert.ok(!isQuiet("13-14", ist(14, 0)));
});
