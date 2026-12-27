// Unit test for src/supporters.ts: node --experimental-strip-types --test test/supporters.test.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { isActive, limitsFor, semesterEnd, tierFor } from "../src/supporters.ts";

// An IST wall-clock time as a Date.
const ist = (s) => new Date(new Date(`${s}Z`).getTime() - 330 * 60_000);
const end = (d) => d.toISOString();

test("tierFor", () => {
  assert.equal(tierFor(0), null);
  assert.equal(tierFor(9), null);
  assert.equal(tierFor(10), "semester");
  assert.equal(tierFor(99), "semester");
  assert.equal(tierFor(100), "lifetime");
  assert.equal(tierFor(499), "lifetime");
  assert.equal(tierFor(500), "patron");
  assert.equal(tierFor(5000), "patron");
  assert.equal(tierFor(NaN), null);
});

test("semesterEnd: end of the day in IST", () => {
  // 23:59:59.999 IST on 30 Jun = 18:29:59.999 UTC
  assert.equal(end(semesterEnd(ist("2026-03-01T12:00:00"))), "2026-06-30T18:29:59.999Z");
  assert.equal(end(semesterEnd(ist("2026-08-01T12:00:00"))), "2026-12-31T18:29:59.999Z");
});

test("semesterEnd: 45-day rule around 30 Jun", () => {
  // 30 Jun minus 46 days = 15 May: still this semester; 16 May (45 left): next.
  assert.equal(end(semesterEnd(ist("2026-05-15T10:00:00"))), "2026-06-30T18:29:59.999Z");
  assert.equal(end(semesterEnd(ist("2026-05-16T10:00:00"))), "2026-12-31T18:29:59.999Z");
  assert.equal(end(semesterEnd(ist("2026-06-30T23:00:00"))), "2026-12-31T18:29:59.999Z");
  // 1 Jul starts the Dec semester.
  assert.equal(end(semesterEnd(ist("2026-07-01T00:30:00"))), "2026-12-31T18:29:59.999Z");
});

test("semesterEnd: 45-day rule around 31 Dec", () => {
  // 31 Dec minus 46 days = 15 Nov; 16 Nov has 45 left.
  assert.equal(end(semesterEnd(ist("2026-11-15T10:00:00"))), "2026-12-31T18:29:59.999Z");
  assert.equal(end(semesterEnd(ist("2026-11-16T10:00:00"))), "2027-06-30T18:29:59.999Z");
  assert.equal(end(semesterEnd(ist("2026-12-31T22:00:00"))), "2027-06-30T18:29:59.999Z");
  assert.equal(end(semesterEnd(ist("2027-01-01T00:10:00"))), "2027-06-30T18:29:59.999Z");
  // Jan 1 to mid-May are far from 30 Jun? 1 Jan has 180 days left.
  assert.equal(end(semesterEnd(ist("2027-01-02T09:00:00"))), "2027-06-30T18:29:59.999Z");
});

test("semesterEnd: uses the IST date, not UTC", () => {
  // 15 May 23:30 UTC is already 16 May in IST (45 days left) -> next semester.
  assert.equal(end(semesterEnd(new Date("2026-05-15T23:30:00Z"))), "2026-12-31T18:29:59.999Z");
  assert.equal(end(semesterEnd(new Date("2026-05-15T18:00:00Z"))), "2026-06-30T18:29:59.999Z");
});

test("semesterEnd: leap year (2028)", () => {
  // 2028 has 29 Feb but the rule only counts days to 30 Jun / 31 Dec.
  assert.equal(end(semesterEnd(ist("2028-05-15T10:00:00"))), "2028-06-30T18:29:59.999Z");
  assert.equal(end(semesterEnd(ist("2028-05-16T10:00:00"))), "2028-12-31T18:29:59.999Z");
});

test("isActive", () => {
  const now = new Date("2026-09-01T00:00:00Z");
  assert.equal(isActive(null, now), false);
  assert.equal(isActive(undefined, now), false);
  assert.equal(isActive({ until: null }, now), true);
  assert.equal(isActive({ until: new Date("2026-09-01T00:00:01Z") }, now), true);
  assert.equal(isActive({ until: new Date("2026-08-31T23:59:59Z") }, now), false);
});

test("limitsFor", () => {
  const now = new Date("2026-09-01T00:00:00Z");
  const live = { until: null };
  const dead = { until: new Date("2026-01-01T00:00:00Z") };
  assert.deepEqual(limitsFor(null, now, {}), { friends: 5, daily: 100 });
  assert.deepEqual(limitsFor(live, now, {}), { friends: 10, daily: 150 });
  assert.deepEqual(limitsFor(dead, now, {}), { friends: 5, daily: 100 });
  assert.deepEqual(limitsFor(null, now, { DAILY_LIMIT: "30" }), { friends: 5, daily: 30 });
  assert.deepEqual(limitsFor(live, now, { DAILY_LIMIT: "30", SUPPORTER_DAILY_LIMIT: "60" }), { friends: 10, daily: 60 });
  assert.deepEqual(limitsFor(live, now, { SUPPORTER_DAILY_LIMIT: "junk" }), { friends: 10, daily: 150 });
});
