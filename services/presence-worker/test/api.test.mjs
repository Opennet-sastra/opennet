// End-to-end tests of the Worker: run `npm run dev:test` (wrangler dev on
// :8787 with .dev.vars.test and a local MongoDB on :27017), then
// `npm run test:e2e`. Tokens are signed here with the test secret.
import { test } from "node:test";
import assert from "node:assert/strict";
import { randomUUID, randomBytes } from "node:crypto";
import { SignJWT } from "jose";
import { MongoClient, UUID } from "mongodb";

const W = process.env.WORKER_URL ?? "http://127.0.0.1:8787";
const ISS = "http://127.0.0.1:54321/auth/v1";
const SECRET = new TextEncoder().encode("test-secret-at-least-32-bytes-long!!");

let nextReg = 100_000_000 + Math.floor(Math.random() * 800_000_000);

const token = (sub, { email, name = "Student", aud = "authenticated", iss = ISS, exp = "1h", secret = SECRET } = {}) =>
  new SignJWT({ role: "authenticated", email, user_metadata: { full_name: name } })
    .setProtectedHeader({ alg: "HS256" })
    .setSubject(sub).setAudience(aud).setIssuer(iss).setExpirationTime(exp).sign(secret);

const key = () => randomBytes(32).toString("base64url");
const card = () => randomBytes(80).toString("base64url");

async function call(method, path, tok, body, etag) {
  const headers = {};
  if (tok) headers.authorization = `Bearer ${tok}`;
  if (etag) headers["if-none-match"] = etag;
  if (body !== undefined) headers["content-type"] = "application/json";
  const r = await fetch(W + path, { method, headers, body: body === undefined ? undefined : JSON.stringify(body) });
  const text = await r.text();
  return { status: r.status, etag: r.headers.get("etag"), body: text ? JSON.parse(text) : null };
}

/** A student with a profile: { id, reg, tok, name, key }. */
async function student(name = "Student") {
  const id = randomUUID();
  const reg = String(nextReg++);
  const tok = await token(id, { email: `${reg}@sastra.ac.in`, name });
  const k = key();
  const r = await call("POST", "/v1/me", tok, { key: k });
  assert.equal(r.status, 200, JSON.stringify(r.body));
  return { id, reg, tok, name, key: k };
}

const uuid = (id) => new UUID(id);

/** Runs `f` on the Worker's presence collection. */
async function presence(f) {
  const client = await MongoClient.connect(MONGO);
  try {
    return await f(client.db(DB).collection("presence"));
  } finally {
    await client.close();
  }
}

async function befriend(a, b) {
  assert.equal((await call("POST", "/v1/requests", a.tok, { reg: b.reg })).body.status, "requested");
  assert.equal((await call("POST", `/v1/requests/${a.reg}/accept`, b.tok)).body.status, "friends");
}

test("students only: the reg no comes from the email", async () => {
  const id = randomUUID();
  for (const email of ["arjun.k@sastra.ac.in", "128156078@gmail.com", "12815@sastra.ac.in", undefined, "x128156078@sastra.ac.in"]) {
    const r = await call("POST", "/v1/me", await token(id, { email }), {});
    assert.equal(r.status, 403, String(email));
    assert.equal(r.body.code, "students_only");
  }
  const reg = String(nextReg++);
  const me = await call("POST", "/v1/me", await token(id, { email: `${reg}@SASTRA.AC.IN`, name: "Meera S" }), {});
  assert.equal(me.status, 200);
  assert.deepEqual(me.body, {
    reg, name: "Meera S", avatar: null, sharing: true,
    limits: { friends: 5, daily: 30 }, supporter: null,
  });
});

test("a new account for the same email takes over the reg no", async () => {
  const old = await student("Old");
  const fresh = randomUUID();
  const tok = await token(fresh, { email: `${old.reg}@sastra.ac.in`, name: "New" });
  const r = await call("POST", "/v1/me", tok, { key: key() });
  assert.equal(r.status, 200);
  assert.equal(r.body.reg, old.reg);
  const b = await student();
  const sent = await call("POST", "/v1/requests", b.tok, { reg: old.reg });
  assert.equal(sent.body.name, "New");
});

test("request, accept, cards and roster", async () => {
  const [a, b] = [await student("Arjun"), await student("Bala")];
  // Before accepting: a request, no friendship, no spots.
  assert.equal((await call("POST", "/v1/requests", a.tok, { reg: b.reg })).body.status, "requested");
  let rb = (await call("GET", "/v1/roster", b.tok)).body;
  assert.deepEqual(rb.incoming.map((p) => [p.reg, p.name]), [[a.reg, "Arjun"]]);
  assert.deepEqual(rb.friends, []);
  assert.deepEqual((await call("GET", "/v1/roster", a.tok)).body.outgoing.map((p) => p.reg), [b.reg]);
  assert.equal((await call("PUT", `/v1/friends/${b.reg}/card`, a.tok, { card: card() })).status, 404, "no cards before friends");

  assert.equal((await call("POST", `/v1/requests/${a.reg}/accept`, b.tok)).body.status, "friends");
  rb = (await call("GET", "/v1/roster", b.tok)).body;
  assert.equal(rb.incoming.length, 0);
  const fa = rb.friends[0];
  assert.equal(fa.reg, a.reg);
  assert.equal(fa.share, true);
  assert.equal(fa.ghost, false);
  assert.equal(fa.card, undefined);
  assert.equal(fa.needs_card, a.key, "B is asked to seal a card to A's key");

  const sealed = card();
  assert.equal((await call("PUT", `/v1/friends/${a.reg}/card`, b.tok, { card: sealed })).status, 204);
  const ra = (await call("GET", "/v1/roster", a.tok)).body;
  assert.equal(ra.friends[0].card, sealed, "A gets B's card");
  assert.equal(ra.friends[0].needs_card, b.key, "A still owes B a card");
  const rb2 = await call("GET", "/v1/roster", b.tok);
  assert.equal(rb2.body.friends[0].needs_card, undefined);
  assert.equal((await call("GET", "/v1/roster", b.tok, undefined, rb2.etag)).status, 304);

  // A new key (reinstall) drops the cards sealed to the old one.
  await call("POST", "/v1/me", a.tok, { key: key() });
  assert.equal((await call("GET", "/v1/roster", a.tok)).body.friends[0].card, undefined);
});

test("asking someone who asked you makes you friends", async () => {
  const [a, b] = [await student(), await student()];
  await call("POST", "/v1/requests", a.tok, { reg: b.reg });
  assert.equal((await call("POST", "/v1/requests", b.tok, { reg: a.reg })).body.status, "friends");
});

test("request refusals", async () => {
  const a = await student();
  assert.equal((await call("POST", "/v1/requests", a.tok, { reg: a.reg })).body.code, "own");
  assert.equal((await call("POST", "/v1/requests", a.tok, { reg: "999999999999" })).body.code, "not_on_opennet");
  assert.equal((await call("POST", "/v1/requests", a.tok, { reg: "abc" })).status, 400);
  assert.equal((await call("POST", "/v1/requests/123456789/accept", a.tok)).status, 404);
  const noProfile = await token(randomUUID(), { email: `${nextReg++}@sastra.ac.in` });
  assert.equal((await call("POST", "/v1/requests", noProfile, { reg: a.reg })).body.code, "no_profile");
});

test("decline and cancel", async () => {
  const [a, b] = [await student(), await student()];
  await call("POST", "/v1/requests", a.tok, { reg: b.reg });
  assert.equal((await call("DELETE", `/v1/requests/${a.reg}`, b.tok)).status, 204);
  assert.equal((await call("GET", "/v1/roster", a.tok)).body.outgoing.length, 0);
  await call("POST", "/v1/requests", a.tok, { reg: b.reg });
  await call("DELETE", `/v1/requests/${b.reg}`, a.tok);
  assert.equal((await call("GET", "/v1/roster", b.tok)).body.incoming.length, 0);
});

test("only friends who are shown see a spot", async () => {
  const [a, b, c] = [await student(), await student(), await student()];
  await befriend(a, b);
  await befriend(a, c);
  assert.equal((await call("PUT", "/v1/me/spot", a.tok, { s: 2687255 })).status, 204);
  assert.deepEqual((await call("GET", "/v1/friends", b.tok)).body.map((f) => [f.i, f.s]), [[a.id, 2687255]]);
  const stranger = await student();
  assert.deepEqual((await call("GET", "/v1/friends", stranger.tok)).body, []);

  // Hide from C only.
  assert.equal((await call("PUT", `/v1/friends/${c.reg}/share`, a.tok, { on: false })).status, 204);
  assert.deepEqual((await call("GET", "/v1/friends", c.tok)).body, []);
  assert.equal((await call("GET", "/v1/friends", b.tok)).body.length, 1);
  assert.equal((await call("GET", "/v1/roster", c.tok)).body.friends[0].ghost, true, "C sees A as hidden");
  assert.equal((await call("GET", "/v1/roster", a.tok)).body.friends.find((f) => f.reg === c.reg).share, false);

  // Unfriend B: gone at once.
  assert.equal((await call("DELETE", `/v1/friends/${b.reg}`, a.tok)).status, 204);
  assert.deepEqual((await call("GET", "/v1/friends", b.tok)).body, []);
  assert.deepEqual((await call("GET", "/v1/roster", b.tok)).body.friends, []);
});

test("ghost mode, unchanged answer and sign-out delete", async () => {
  const [a, b] = [await student(), await student()];
  await befriend(a, b);
  await call("PUT", "/v1/me/spot", a.tok, { s: 1000 });
  const first = await call("GET", "/v1/friends", b.tok);
  assert.equal(first.body[0].s, 1000);
  assert.equal((await call("GET", "/v1/friends", b.tok, undefined, first.etag)).status, 304);

  assert.equal((await call("PUT", "/v1/me/sharing", a.tok, { on: false })).status, 204);
  let seen = (await call("GET", "/v1/friends", b.tok)).body;
  assert.equal(seen[0].s, undefined, "ghost: no spot");
  await call("PUT", "/v1/me/spot", a.tok, { s: 2000 });
  seen = (await call("GET", "/v1/friends", b.tok)).body;
  assert.equal(seen[0].s, undefined, "a spot sent in ghost mode is not stored");
  assert.equal((await call("POST", "/v1/me", a.tok, {})).body.sharing, false);

  await call("PUT", "/v1/me/sharing", a.tok, { on: true });
  await call("PUT", "/v1/me/spot", a.tok, { s: 3000 });
  assert.equal((await call("GET", "/v1/friends", b.tok)).body[0].s, 3000);

  assert.equal((await call("DELETE", "/v1/me", a.tok)).status, 204);
  assert.deepEqual((await call("GET", "/v1/friends", b.tok)).body, []);
  assert.equal((await call("GET", "/v1/roster", b.tok)).body.friends.length, 1, "sign-out keeps friends");
});

test("a spot after expiry rebuilds viewers from friendships", async () => {
  const [a, b] = [await student(), await student()];
  // Spot first, friendship after: the live document gets the new viewer.
  await call("PUT", "/v1/me/spot", a.tok, { s: 1000 });
  await befriend(a, b);
  assert.equal((await call("GET", "/v1/friends", b.tok)).body.length, 1);
  // Document gone (as after the TTL), next spot rebuilds it.
  await call("DELETE", "/v1/me", a.tok);
  await call("PUT", "/v1/me/spot", a.tok, { s: 1008 });
  assert.equal((await call("GET", "/v1/friends", b.tok)).body[0].s, 1008);
});

test("the last spot stays after leaving campus, and goes when hidden", async () => {
  const [a, b, c] = [await student(), await student(), await student()];
  await befriend(a, b);
  await befriend(a, c);
  const now = (who) => call("GET", "/v1/friends", who.tok).then((r) => r.body);
  const last = (who) => call("GET", "/v1/friends?last=1", who.tok).then((r) => r.body);
  await call("PUT", "/v1/me/spot", a.tok, { s: 1000 });
  assert.equal((await last(b))[0].s, 1000, "there now: s");
  assert.equal((await last(b))[0].p, undefined);
  const at = (await last(b))[0].t;

  // Left campus: not there now, last spot with the time they were there.
  await call("PUT", "/v1/me/spot", a.tok, { s: null });
  assert.deepEqual(await last(b), [{ i: a.id, t: at, p: 1000 }]);
  assert.equal((await now(b))[0].s, undefined, "older apps never get it as live");
  assert.equal((await now(b))[0].p, undefined);

  // Quiet for two hours without leaving: the same.
  await call("PUT", "/v1/me/spot", a.tok, { s: 1008 });
  await presence((col) => col.updateOne({ s: 1008, v: uuid(b.id) }, { $set: { t: new Date(Date.now() - 2 * 3600_000) } }));
  assert.equal((await last(b))[0].p, 1008);
  assert.equal((await last(b))[0].s, undefined);
  assert.deepEqual(await now(b), []);

  // Hidden from C only, then from everyone.
  await call("PUT", `/v1/friends/${c.reg}/share`, a.tok, { on: false });
  assert.deepEqual(await last(c), []);
  assert.equal((await last(b))[0].p, 1008);
  await call("PUT", "/v1/me/sharing", a.tok, { on: false });
  assert.equal((await last(b))[0].p, undefined, "ghost mode deletes it");
  await call("PUT", "/v1/me/sharing", a.tok, { on: true });
  assert.deepEqual(await last(b), [], "and it doesn't come back");
});

test("spots are deleted by MongoDB after a day", async () => {
  await student(); // the Worker has connected
  const ttl = await presence((col) => col.indexes()).then((ix) => ix.find((i) => i.key.t));
  assert.equal(ttl.expireAfterSeconds, 24 * 3600);
});

test("account deletion removes friendships and spot", async () => {
  const [a, b] = [await student(), await student()];
  await befriend(a, b);
  await call("PUT", "/v1/me/spot", a.tok, { s: 1000 });
  assert.equal((await call("DELETE", "/v1/me/account", a.tok)).status, 204);
  assert.deepEqual((await call("GET", "/v1/friends", b.tok)).body, []);
  assert.deepEqual((await call("GET", "/v1/roster", b.tok)).body.friends, []);
  assert.equal((await call("POST", "/v1/requests", b.tok, { reg: a.reg })).body.code, "not_on_opennet");
});

test("bad tokens are refused", async () => {
  const u = randomUUID();
  const email = "128156078@sastra.ac.in";
  const cases = [
    null,
    "not-a-jwt",
    await token(u, { email, exp: Math.floor(Date.now() / 1000) - 3600 }),
    await token(u, { email, aud: "anon" }),
    await token(u, { email, iss: "https://evil.example/auth/v1" }),
    await token(u, { email, secret: new TextEncoder().encode("another-secret-another-secret-123") }),
    await token("not-a-uuid", { email }),
  ];
  for (const t of cases) assert.equal((await call("GET", "/v1/friends", t)).status, 401, String(t).slice(0, 20));
});

test("bad input is refused", async () => {
  const a = await student();
  for (const b of [{ s: "g30:41:17:21" }, { s: -1 }, { s: 9 }, { s: 268435456 }, { s: 1.5 }, { s: 4294967296 }, { spot: 5 }, {}]) {
    assert.equal((await call("PUT", "/v1/me/spot", a.tok, b)).status, 400, JSON.stringify(b));
  }
  assert.equal((await call("POST", "/v1/me", a.tok, { key: "short" })).status, 400);
  assert.equal((await call("PUT", "/v1/me/sharing", a.tok, { on: "yes" })).status, 400);
  assert.equal((await call("PUT", "/v1/me/viewers", a.tok, { v: [] })).status, 410);
  const b = await student();
  await befriend(a, b);
  assert.equal((await call("PUT", `/v1/friends/${b.reg}/card`, a.tok, { card: "!!" })).status, 400);
});

test("daily limit per account: 30 in tests, then 429 until UTC midnight; sign-out still works", async () => {
  const a = await student("Daily");
  const r0 = await fetch(`${W}/v1/friends`, { headers: { authorization: `Bearer ${a.tok}` } });
  const left = Number(r0.headers.get("x-opennet-remaining"));
  assert.ok(left >= 0 && left < 30, `remaining ${left}`);
  for (let i = 0; i < left; i++) assert.notEqual((await call("GET", "/v1/friends", a.tok)).status, 429, `call ${i}`);
  const r = await fetch(`${W}/v1/friends`, { headers: { authorization: `Bearer ${a.tok}` } });
  assert.equal(r.status, 429);
  assert.equal((await r.json()).code, "daily_limit");
  assert.equal(r.headers.get("x-opennet-limit"), "daily");
  const wait = Number(r.headers.get("retry-after"));
  assert.ok(wait > 0 && wait <= 86400, `retry-after ${wait}`);
  assert.equal((await call("PUT", "/v1/me/spot", a.tok, { s: 2687255 })).status, 429);
  // Sign-out and account deletion are never refused.
  assert.equal((await call("DELETE", "/v1/me", a.tok)).status, 204);
  // Another student is unaffected.
  const b = await student("Other");
  assert.equal((await call("GET", "/v1/friends", b.tok)).status, 200);
});

// ── Supporters ──────────────────────────────────────────────────────────────
// The supporter row is inserted directly into the test db, as the owner's
// script would. Run with the same MONGODB_URI / PRESENCE_DB as the Worker.
const MONGO = process.env.MONGODB_URI ?? "mongodb://127.0.0.1:27017";
const DB = process.env.PRESENCE_DB ?? "presence_worker_test";

/** A student marked as a supporter BEFORE their first call (the Worker caches lookups). */
async function supporter(name, doc = {}) {
  const id = randomUUID();
  const reg = String(nextReg++);
  const client = await MongoClient.connect(MONGO);
  try {
    await client.db(DB).collection("supporters").insertOne({
      _id: reg, total: 100, tier: "lifetime", until: null, at: new Date(),
      payments: [{ amount: 100, at: new Date() }], ...doc,
    });
  } finally {
    await client.close();
  }
  const tok = await token(id, { email: `${reg}@sastra.ac.in`, name });
  const r = await call("POST", "/v1/me", tok, { key: key() });
  assert.equal(r.status, 200);
  return { id, reg, tok, name, me: r.body };
}

/** `from` asks `to`, who accepts: the accept's response. */
async function askAccept(from, to) {
  assert.equal((await call("POST", "/v1/requests", from.tok, { reg: to.reg })).body.status, "requested");
  return call("POST", `/v1/requests/${from.reg}/accept`, to.tok);
}

test("supporters: 10 friends instead of 5, each side held to its own cap", async () => {
  const sup = await supporter("Sup");
  const plain = await student("Plain");
  assert.deepEqual(plain.key && (await call("POST", "/v1/me", plain.tok, {})).body.supporter, null);
  assert.equal(sup.me.supporter.tier, "lifetime");
  assert.equal(sup.me.supporter.until, null);
  assert.equal(sup.me.limits.friends, 10);
  assert.equal((await call("GET", "/v1/roster", plain.tok)).body.limits.friends, 5);
  assert.equal((await call("GET", "/v1/roster", plain.tok)).body.supporter, null);

  // Plain student: 5 friends, then refused on accepting the 6th.
  for (let i = 0; i < 5; i++) assert.equal((await askAccept(await student(), plain)).status, 200);
  const extra = await student("Extra");
  const refused = await askAccept(extra, plain);
  assert.equal(refused.status, 409);
  assert.equal(refused.body.code, "friend_limit");
  assert.equal(refused.body.limit, 5);
  assert.equal(refused.body.by, "me");

  // The supporter can go past 5, up to 10.
  for (let i = 0; i < 10; i++) assert.equal((await askAccept(await student(), sup)).status, 200, `friend ${i + 1}`);
  const r = (await call("GET", "/v1/roster", sup.tok)).body;
  assert.equal(r.friends.length, 10);
  assert.deepEqual(r.limits, { friends: 10, daily: r.limits.daily });
  assert.deepEqual(r.supporter, { tier: "lifetime", until: null });
  const over = await askAccept(await student(), sup);
  assert.equal(over.status, 409);
  assert.equal(over.body.limit, 10);
  assert.equal(over.body.by, "me");

  // Their own side: the supporter has room but the plain student is full.
  const sup2 = await supporter("Sup2");
  const theirs = await askAccept(plain, sup2);
  assert.equal(theirs.status, 409);
  assert.equal(theirs.body.limit, 10);
  assert.equal(theirs.body.by, "them");
});

test("supporters: a semester supporter reports `until`; an expired one is normal", async () => {
  const until = new Date(Date.now() + 30 * 86_400_000);
  const s = await supporter("Sem", { tier: "semester", total: 20, until });
  assert.deepEqual(s.me.supporter, { tier: "semester", until: until.toISOString() });
  const gone = await supporter("Old", { tier: "semester", total: 20, until: new Date(Date.now() - 1000) });
  assert.equal(gone.me.supporter, null);
  assert.equal(gone.me.limits.friends, 5);
});

test("supporters: a higher daily limit", { skip: !process.env.SUPPORTER_DAILY_LIMIT }, async () => {
  const cap = Number(process.env.SUPPORTER_DAILY_LIMIT);
  const s = await supporter("DailySup"); // POST /me was call 1
  assert.equal(s.me.limits.daily, cap);
  let last;
  for (let i = 1; i < cap; i++) last = await call("GET", "/v1/friends", s.tok);
  assert.equal(last.status, 200, "call number " + cap);
  const r = await fetch(`${W}/v1/friends`, { headers: { authorization: `Bearer ${s.tok}` } });
  assert.equal(r.status, 429);
  assert.equal((await r.json()).code, "daily_limit");
  assert.equal((await call("DELETE", "/v1/me", s.tok)).status, 204);
});
