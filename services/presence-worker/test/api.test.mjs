// End-to-end tests of the Worker: run `npm run dev:test` (wrangler dev on
// :8787 with .dev.vars.test and a local MongoDB on :27017), then
// `npm run test:e2e`. Tokens are signed here with the test secret.
import { test } from "node:test";
import assert from "node:assert/strict";
import { randomUUID, randomBytes } from "node:crypto";
import { SignJWT } from "jose";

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
  assert.deepEqual(me.body, { reg, name: "Meera S", avatar: null, sharing: true });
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
  // Document gone (as after the 30-minute TTL), next spot rebuilds it.
  await call("DELETE", "/v1/me", a.tok);
  await call("PUT", "/v1/me/spot", a.tok, { s: 1008 });
  assert.equal((await call("GET", "/v1/friends", b.tok)).body[0].s, 1008);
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
