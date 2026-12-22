# Presence service: how it works

A study guide to the service in this folder: what happens on every request,
which line of code does it, and what each part costs. The design and the
reasons for it are in [docs/presence-service.md](../../docs/presence-service.md).
The last section lists the knobs you can turn to optimise it.

## The one-paragraph version

Phones send their campus grid spot to this service and ask it where their
friends are. The service checks the phone's Supabase access token itself
(no call to Supabase), then reads or writes one MongoDB collection,
`presence`, which holds one small document per student. Each document says
where the student is, when they last said so, and who may see it. MongoDB
deletes a document by itself 30 minutes after its last write.

```text
 Phone (opennet app)
   │  HTTPS, header  Authorization: Bearer <Supabase access token>
   ▼
 ┌──────────────── presence service (this folder) ────────────────┐
 │ api.rs    route the request, check the input                   │
 │ auth.rs   verify the token: signature, exp, aud, iss → user id │
 │ limit.rs  per-user budget: 120 writes / 600 reads per 10 min   │
 │ store.rs  one MongoDB call                                     │
 └───────────────────────────────┬────────────────────────────────┘
                                 ▼
 MongoDB  (Atlas M0 for launch; same code on any MongoDB)
   collection presence:  { _id, s, t, v[] }     about 25 bytes + 23 per friend
   index t   TTL 30 min  → stale spots vanish by themselves
   index v   multikey    → "who shares with me" in one lookup
```

## Files

| File | Lines | Job |
|---|---|---|
| `src/main.rs` | ~50 | Reads settings from environment variables, connects to MongoDB, starts the HTTP server. |
| `src/api.rs` | ~200 | The four routes, input checks, error replies, the ETag. |
| `src/auth.rs` | ~110 | Verifies Supabase access tokens (HS256 secret or the project's JWKS keys). |
| `src/spot.rs` | ~90 | The packed spot: one 32-bit integer for a grid square and its 10 m spot. |
| `src/store.rs` | ~140 | Every MongoDB call: create indexes, set spot, set viewers, read friends, delete. |
| `src/limit.rs` | ~75 | In-memory rate limits per user. |
| `tests/api.rs` | | End-to-end tests against a real MongoDB. |
| `examples/load.rs` | | Load generator for the numbers in the design doc. |

## The data

One small document per student. Every byte is chosen, because a document's
size is paid in storage, in the bytes sent between the service and MongoDB,
and in the replies to phones.

```js
{
  _id: UUID("7d3f…"),             // the student: Supabase user id, 16 raw bytes
  s:   2687255,                   // where: packed grid spot (Int32, 4 bytes)
                                  //        absent = sharing off (ghost)
  t:   ISODate("2026-12-22T10:20:00Z"),  // last write (8 bytes)
  v:   [UUID("a1b2…"), UUID("c3d4…")]    // viewers: who may see me (16 bytes each)
}
```

### Choices that keep it tiny

| Choice | Instead of | Saves |
|---|---|---|
| User ids as binary UUIDs (BSON binary subtype 4) | 36-character text | 20 bytes per id: on `_id` and on every viewer |
| The spot packed into one `Int32` | `"g30:41:17:21"` as text | about 13 bytes, and an integer is cheaper to compare |
| One-letter field names `s`, `t`, `v` | `spot`, `at`, `viewers` | BSON stores every field name in every document |
| No names, photos, coordinates or zone names | Copying them from Supabase | The phone already has names; it computes the grid itself |
| Grid size and origin not stored | A precision field per document | Encoded in 3 version bits inside `s`, at no cost |
| Sorting the reply in the service | `sort()` in MongoDB | Database work moved off the 100 ops/s budget |

### The packed spot (`s`)

The phone does the packing. It already computes the grid square
(`col`, `row`) and the 10 m spot inside it (`dx`, `dy`, each 0–2) in the
app's `src/features/campus_map/grid.rs`.

```text
 bit  31   30..28     27..16    15..4     3..0
      0    grid       col       row       sub = dx * 3 + dy
           version    0..4095   0..4095   0..8

 g30:41:17:21  →  col 41, row 17, sub 2*3+1 = 7
               →  (41 << 16) | (17 << 4) | 7  =  2687255
```

- **Grid version** `0` = 30 m squares and 10 m spots from the fixed origin
  south-west of campus (`10.7225, 79.0110`). A new origin or cell size would
  be version `1`. The service accepts only versions it knows.
- **Bit 31** stays 0, so a spot is never negative.
- The service only checks the number (`spot::valid`). It never needs to know
  where a spot is.

### Measured size (10,000 students, 8 friends each)

| | Old schema (text ids, `"g30:…"`, long names) | Tiny schema |
|---|---|---|
| One document | 450 B | **249 B** (−45%) |
| All documents | 4.52 MB | **2.49 MB** |
| Indexes | 0.91 MB | **0.69 MB** |
| One friend in a reply (from MongoDB) | 84 B | **49 B** (−42%) |

Where a document's 249 bytes go: about 25 for `_id`, `s`, `t` and BSON
framing, and about 23 per viewer (16 bytes of id plus BSON's per-element
overhead). **Viewers are three-quarters of every document.** 512 MB of Atlas
storage would hold about 2 million students with 8 friends each: storage
will never be the limit.

### The two indexes

| Index | Kind | Why |
|---|---|---|
| `{ t: 1 }`, `expireAfterSeconds: 1800` | TTL | MongoDB's background task (about once a minute) deletes documents whose `t` is over 30 minutes old. No cleanup job to write. |
| `{ v: 1 }` | Multikey (indexes every element of the array) | "Find everyone whose `v` contains me" is one index lookup, not a scan of all students. |

`_id` is always indexed, so writes by user id are lookups too.

- **Who owns `v`:** only the student, because only their own token can change
  it. That is how "only friends I share with see me" works without the
  service ever asking Supabase who is friends with whom.

## Life of a request

### 1. The phone moves to a new grid square: `PUT /v1/me/spot`

```http
PUT /v1/me/spot
Authorization: Bearer eyJhbGciOi…
Content-Type: application/json

{"s": 2687255}
```

1. **Route** (`api.rs`, `router`): axum sends it to `put_spot`. Bodies over
   32 KB are refused before anything else runs.
2. **Who is this?** (`api.rs` `caller` → `auth.rs` `Verifier::user`)
   1. Take the token from `Authorization: Bearer …`. Missing → `401`.
   2. Read the token's header to see how it was signed (`alg`, `kid`).
   3. Pick the key: HS256 → the project secret; ES256/RS256 → the public key
      with that `kid` from the project's JWKS, downloaded once and cached. An
      unknown `kid` (Supabase rotated keys) triggers one fresh download, at
      most once a minute.
   4. Recompute the signature and compare, then check `exp` (with 30 seconds
      of leeway for clock drift), `aud == "authenticated"` and
      `iss == <SUPABASE_URL>/auth/v1`. Any failure → `401`.
   5. The token's `sub` is the user id. Nothing in the body can claim to be
      someone else.
3. **Budget** (`limit.rs`): one write counted for this user in the current
   10-minute window. Over 120 → `429`.
4. **Check the input** (`api.rs` `put_spot`, `spot::valid`): `s` must be
   present, and be `null` (ghost) or a packed spot with a known grid version.
   Anything else (text, negative, a sub-spot over 8, over 32 bits) → `400`. A
   missing `s` is refused rather than read as ghost.
5. **Write** (`store.rs` `set_spot`): one MongoDB call,
   ```js
   updateOne({ _id: me }, { $set: { s, t: now } }, { upsert: true })
   ```
   `upsert` creates the document on a student's first write. Ghost is
   `{ $set: { t: now }, $unset: { s: "" } }`: the document stays, so
   friends see "ghost" instead of nothing.
6. **Reply** `204 No Content`.

Cost: one signature check (CPU, microseconds) and **one MongoDB write**.

### 2. The app's friend list or a share toggle changes: `PUT /v1/me/viewers`

```json
{"v": ["a1b2…-uuid", "c3d4…-uuid"]}
```

Same steps 1–3. Then each entry must be a UUID, at most 500; duplicates and
the student's own id are dropped. One write:
`updateOne({ _id: me }, { $set: { v } }, { upsert: true })`, with the ids
stored as binary UUIDs.

Removing a friend from this list takes effect on that friend's next poll.

### 3. The map is open: `GET /v1/friends` every 30 seconds

1. Same token and budget steps (counted as a read; 600 per 10 minutes).
2. **Read** (`store.rs` `friends`): one query, served by the `v` index,
   ```js
   find({ v: me, t: { $gt: now - 30 min } }, { projection: { s: 1, t: 1 } })
   ```
   The `t` filter makes the 30 minutes exact even though the TTL task only
   runs about once a minute. The projection leaves out everyone's `v` lists,
   so nobody learns who else a friend shares with, and keeps each friend to
   49 bytes. The service sorts the result by id, not MongoDB.
3. **ETag** (`api.rs` `get_friends`): a hash of the result. If the phone sent
   the same value in `If-None-Match`, the reply is `304 Not Modified` with no
   body: "nothing moved". Otherwise `200` with
   ```json
   [{"i": "a1b2…", "s": 2687255, "t": 1766398800}, {"i": "c3d4…", "t": 1766398500}]
   ```

A friend without `s` is a ghost. The phone unpacks `s` and looks up the
friend's name in the list it already has from Supabase.

Cost: **one indexed MongoDB read**, plus a reply of about 60 bytes per
friend, or no body at all when nothing changed.

### 4. Sign-out or account deletion: `DELETE /v1/me`

One `deleteOne({ _id: me })`. Friends stop seeing the student immediately.

## What one student costs in a day

| Action | Requests | MongoDB operations |
|---|---|---|
| Spot changes while walking (heavy: 40) | 40 | 40 writes |
| Heartbeats, every 10 min for 8 h on campus | 48 | 48 writes |
| Map open 1 hour, poll every 30 s | 120 | 120 reads |
| Friend list changes | ~1 | ~1 write |
| **Total (heavy use)** | **~210** | **~210** |

Every request is one MongoDB operation, so **requests = database
operations**. That is the number to bring down when optimising.

### Where the bytes go: the per-operation overhead

Measured with the load test (heavy mix, 8 friends each), counting MongoDB's
own network counters: **204 bytes in and 316 bytes out per operation**. Only
part of that is documents. Each request also carries the command, the
collection name, a session and cluster timestamp, and the reply's cursor
fields: roughly 150–200 bytes either way, whatever the schema. So:

- The tiny schema roughly halves the document part.
- **Beyond that, the number of operations matters far more than their size.**
  Cutting one request saves about 500 bytes; trimming another field saves 5.

### What that means on MongoDB Atlas M0 (launch plan)

Atlas M0, from memory (check the current page): about 100 operations per
second, 10 GB in and 10 GB out per rolling 7 days, 512 MB storage, 500
connections. The service uses one connection string and a small pool, so
connections are not a concern.

Heavy use, ~210 operations per student per day:

| Daily students | Peak ops/s (cap ~100) | Out per week (cap 10 GB) | In per week (cap 10 GB) | Storage |
|---|---|---|---|---|
| 1,000 | ~17 | 0.46 GB | 0.30 GB | ~0.3 MB |
| 5,000 | **~85** | 2.3 GB | 1.5 GB | ~1.3 MB |
| 10,000 | ~170 (over) | 4.6 GB | 3.0 GB | ~2.5 MB |

Peak = everyone moving at class change while 30% have the map open.
Bandwidth and storage stay far below their caps even at 10,000 students; **the
100 ops/s cap is the only one that binds**, close at 5,000 heavy users. The
optimisation levers below are what keep it under.

The service itself must also run somewhere. Atlas is only the database.

## Running it

```sh
# MongoDB locally
docker run -d --name presence-mongo -p 127.0.0.1:27017:27017 mongo:7

# The service (Atlas: PRESENCE_MONGO_URI="mongodb+srv://…")
SUPABASE_URL=https://<project>.supabase.co \
PRESENCE_MONGO_URI=mongodb://127.0.0.1:27017 \
cargo run --release

# Tests (the end-to-end ones need MongoDB)
PRESENCE_TEST_MONGO=mongodb://127.0.0.1:27017 cargo test

# Load test: see the top of examples/load.rs
```

| Variable | Meaning |
|---|---|
| `SUPABASE_URL` | Required. Issuer and JWKS come from it. |
| `SUPABASE_JWT_SECRET` | Only if the project still signs tokens with the legacy HS256 secret. Keep it out of the repo. |
| `SUPABASE_JWKS` | `0` turns off JWKS (default on). |
| `PRESENCE_MONGO_URI` | Default `mongodb://127.0.0.1:27017`. The Atlas connection string holds a password: keep it out of the repo. |
| `PRESENCE_DB` | Default `opennet`. |
| `PRESENCE_BIND` | Default `0.0.0.0:8080`. |

## Optimisation levers

Each row is a knob in the current design: where it lives, its value today,
and what changing it trades. Most of them cut requests, and so database
operations.

| Lever | Where | Today | Effect of changing it | Trade-off |
|---|---|---|---|---|
| Heartbeat interval | App (`grid::background_send`) | 10 min | 25 min: 48 → ~19 writes a day per student | Needs `FRESH` raised to over 25 min, so stale spots linger longer |
| Freshness / TTL | `store.rs` `FRESH` | 30 min | Longer: fewer heartbeats needed | A phone that died shows its last spot longer |
| Heartbeats at all | App + `FRESH` | on | Keep a spot until leaving campus (geofence) or end of day: writes = spot changes only | Dead phone shows its last spot until evening |
| Poll interval | App (`presence::POLL_SECS`) | 30 s | 60 s halves reads | Friends' moves appear up to a minute late |
| Poll only when visible | App | while map screen open | Pause when the app is in the background | None |
| Spot granularity | App (`grid.rs`) + a new grid version in `spot.rs` | 30 m squares, 10 m spots | Coarser squares mean fewer spot changes while walking | Less precise card position |
| Skip the database on "no change" | `api.rs` | Every poll queries MongoDB, then compares the ETag | Keep a per-user "last change" counter in memory, answer `304` without a query | Only right with one server process |
| Push instead of poll | New route (Server-Sent Events) | polling | Reads drop to near zero; moves arrive instantly | Long-lived connections; Atlas M0 caps connections at 500 |
| Batch writes | `store.rs` | one write per request | Buffer spot writes for 1–2 s and send one `bulkWrite` | Slight delay; more code |
| Rate limits | `limit.rs` | 120 writes, 600 reads / 10 min | Tighter protects the cap from a broken or abusive client | Must stay above honest heavy use |
| Reply size | `api.rs` | Compact JSON, about 60 bytes per friend | gzip, or binary replies | Bandwidth only, already small; no effect on ops |
| Viewers storage | `store.rs` | Binary UUIDs, ~23 B each | Small integer user numbers instead of UUIDs | Smaller docs, but needs an id-mapping table: not worth it while storage is ~0.1% used |

Today's numbers to measure any change against: about 210 operations per heavy
student per day; 204 B in and 316 B out per operation; a 249-byte document;
12,463 requests a second measured on the 4-core VM; and the Atlas M0 cap of
about 100 operations a second.
