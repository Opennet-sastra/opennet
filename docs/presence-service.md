# Presence service (experiment)

> **Update:** the Worker (`services/presence-worker`) is now the whole friends
> backend for dev builds with a presence server URL: student-only sign-in,
> profiles, requests, friendships, per-friend spot sharing and ghost mode, on
> MongoDB. Viewer lists are derived on the server, so `PUT /v1/me/viewers`
> and the Supabase reconcile job are gone. API and data:
> [services/presence-worker/README.md](../services/presence-worker/README.md);
> the app side: [friends.md](friends.md#mongodb-mode-dev-builds). The design
> below is the first, presence-only step.

**Status: experiment on branch `feat/presence-service`. Nothing in the shipped
app or in Supabase changes.** The map keeps using Supabase unless a dev build
is pointed at this service in Settings → Developer tools.

The campus map's live part (where friends are) moves to its own small
service backed by MongoDB. Supabase keeps sign-in, profiles and friendships.
The goal is room for every SASTRA student using the map heavily, on free
infrastructure, with the same privacy guarantees as today.

## Why

The map is about 70% of the app's Supabase traffic: every sharing phone sends
its grid spot when it changes and a heartbeat every 10 minutes, and an open
map polls friends every 30 seconds. On the free plan the limit that breaks
first is egress (5 GB a month), at about 6,500 daily users with today's
traffic, and far sooner with heavy map use (see [Load](#load)).

Presence is a different kind of data from the rest of the app: tiny,
short-lived, rewritten constantly, read by key. It suits a separate store.

## Today (Supabase)

| Piece | What it does |
|---|---|
| `presence` table | One row per user: `zone_id` (a `g30:` grid spot or a zone id), `updated_at`. |
| `set_my_zone(p_zone)` | Upserts the caller's row; `null`, or sharing off, deletes it. |
| `friends_presence()` | Joins `friendships`, `profiles`, `presence`: a friend's spot only if they share with you (`share_zone`), sharing is on (else `ghost`), and it is under 30 minutes old. |
| Hourly cleanup | Deletes rows older than a day. |
| `on delete cascade` | Deleting an account deletes its presence. |

Grid spots, the 30-minute expiry and the 10-minute heartbeat are described in
[campus-map.md](campus-map.md#what-friends-see-the-grid).

## Design

```text
                     ┌───────────── Supabase (unchanged) ─────────────┐
 Phone ── sign-in ──►│ auth, profiles, friendships, share_zone        │
   │                 └───────────────────────▲────────────────────────┘
   │ access token (JWT)                      │ reconcile (server key,
   ▼                                         │ server side only)
 Presence service ───────────────────────────┘
   │  checks the JWT itself (no call to Supabase per request)
   ▼
 MongoDB: presence collection (TTL index)
```

### Data: one document per student

```js
{
  _id: UUID(...),        // the JWT's `sub`, 16 raw bytes
  s:   2687255,          // grid spot packed in one Int32; absent = ghost
  t:   ISODate(...),     // last write; TTL index expires the doc
  v:   [UUID(...), ...]  // viewers: who may see me (share_zone on)
}
```

Everything is chosen to keep the document tiny: binary UUIDs, the spot as one
integer packed by the phone, one-letter field names, nothing the phone already
knows. A student with 8 friends takes **249 bytes** (450 with text fields).
The packing, measured sizes and per-operation traffic are explained in
[services/presence/README.md](../services/presence/README.md#the-data).

Indexes: `{ t: 1 }` with `expireAfterSeconds: 1800` (MongoDB deletes stale
spots itself, replacing the 30-minute check and the cleanup job), and
`{ v: 1 }` (multikey: "who lists me" is one index lookup, no join).

Only phones with this version use the service, so it takes grid spots only;
the zone ids of 1.0.x phones stay on Supabase.

### API (JSON over HTTPS, `Authorization: Bearer <Supabase access token>`)

| Method and path | Does |
|---|---|
| `PUT /v1/me/spot` `{"s": 2687255}` | Sets my spot and `t = now`. `{"s": null}` = ghost (spot removed, doc kept so friends see ghost). |
| `PUT /v1/me/viewers` `{"v": ["<uuid>", ...]}` | Replaces who may see me. Sent by the app whenever its friend list or a share toggle changes. |
| `GET /v1/friends` | Everyone who lists me as a viewer: `[{"i": "<uuid>", "s": 2687255, "t": 1766398800}]` (no `s` = ghost), plus an `ETag`. With `If-None-Match` and nothing changed: `304`, no body. |
| `DELETE /v1/me` | Deletes my document (sign-out, account deletion). |
| `GET /healthz` | Liveness, no auth. |

Names and avatars are not stored: the app already has them from Supabase's
`friends_overview`, and joins by id on the phone.

### Security and privacy

- **Every request needs a valid Supabase access token.** The service verifies
  the signature itself (the project's JWKS for ES256/RS256 keys, or the legacy
  HS256 secret), plus `exp`, `aud = authenticated` and the issuer. `sub` is the
  only identity it trusts.
- **A student writes only their own document**, and only they decide who is in
  their `v` (viewers) list. Removing a friend from it takes effect on the next read.
- **Reads return only documents that list the caller.** No endpoint takes
  another user's id.
- **Input checks:** a spot is a non-negative 32-bit integer with a known grid
  version and a sub-spot of 0–8; at most 500 viewers, each a UUID; bodies at
  most 32 KB.
- **Rate limits per user:** at most 120 writes and 600 reads per 10 minutes.
- **Consistency with Supabase:** the viewers list is a copy of
  `friendships.share_zone`. If a friend removes *me*, my phone learns it on its
  next friends refresh; until then they could still see my spot. A reconcile
  job on the server (service key on the server only, never in the app) rewrites
  every viewers list from Supabase every 15 minutes, which bounds that window.
- **Deletion:** `DELETE /v1/me` on sign-out; the reconcile job deletes
  documents of users that no longer exist; the TTL removes everything else
  within 30 minutes.
- **Never logged:** tokens, spots, viewer lists. Logs carry counts and status codes.

## Load

Assumptions, 10,000 daily active students:

| | Normal use | Heavy map use |
|---|---|---|
| On campus with sharing on | 5,000 for 8 h | 10,000 for 8 h |
| Spot changes per sharer per day | 15 | 40 |
| Heartbeats (every 10 min on campus) | 48 | 48 |
| Map open per day | 5 min (10 polls) | 60 min (120 polls) |
| **Requests per day** | **~330,000** | **~2,100,000** |
| Peak requests per second (class change) | ~40 | ~170 |

Peak = 30% of students with the map open at once (one poll per 30 s each)
plus everyone walking to the next class (about two spot changes in 5 minutes).

What each option can take (free-tier figures from memory, to check before
choosing):

| Option | Limit that breaks | Normal use at 10k | Heavy use at 10k |
|---|---|---|---|
| Supabase free (today) | 5 GB egress a month | ✗ about 15 GB | ✗ about 95 GB |
| Cloudflare Worker + MongoDB Atlas M0 | Worker: 100,000 requests a day. Atlas M0: about 100 operations a second | ✗ 3× the Worker cap | ✗ 20× the Worker cap, and above M0 at peak |
| **One always-free VM running the service and MongoDB** (e.g. Oracle Cloud Always Free: 4 ARM cores, 24 GB, 10 TB egress a month) | CPU, thousands of requests a second | ✓ | ✓, with plenty of headroom |

So for heavy use only a self-run server fits for free: managed free tiers
cap requests or bandwidth, a VM does not. MongoDB then runs next to the
service with no operation cap. The measured capacity of the service is below.

### Decision: MongoDB Atlas M0 for launch

Launch expects 1,000 to 5,000 daily students, so the database is **MongoDB
Atlas M0** (free). Its cap of about 100 operations a second leaves room at
that size (every request is one operation):

| Daily students | Heavy use: peak ops/s | Out per week (cap 10 GB) | In per week (cap 10 GB) |
|---|---|---|---|
| 1,000 | ~17 | 0.46 GB | 0.30 GB |
| 5,000 | ~85 (near the cap) | 2.3 GB | 1.5 GB |

Traffic is measured: 204 bytes in and 316 out per operation with the tiny
schema. Bandwidth and storage stay far below their caps; the 100 ops/s cap is
the one that binds.

Past about 5,000 heavy users, either apply the optimisation levers in
[services/presence/README.md](../services/presence/README.md#optimisation-levers)
or move MongoDB next to the service on a free VM. The code is the same either
way; only `PRESENCE_MONGO_URI` changes. Where the service itself runs is still
open (see below).

### Measured

Load test (`services/presence/examples/load.rs`) on one 4 vCPU / 8 GB VM:
the service (release build), MongoDB 7 in Docker and the load generator all on
the same machine, so these numbers understate a dedicated server. 10,000
users per run, each sharing with 8 friends; the heavy-use mix of 57% friend
polls (with ETag) and 43% spot writes; 30 seconds per run.

| Run | Throughput | Errors | Latency p50 / p95 / p99 |
|---|---|---|---|
| Heavy-use peak, 170 requests/s | 170/s | 0 | 1.7 / 5.6 / 9.7 ms |
| 5× that peak, 850 requests/s | 850/s | 0 | 0.6 / 1.3 / 1.9 ms |
| As fast as possible | **12,463/s** | 0 | 10.2 / 13.3 / 15.3 ms |

- The heavy-use peak for 10,000 students is about **1.4%** of measured
  capacity: one small server has room for roughly 70× that peak.
- Memory: the service 26 MB, MongoDB 184 MB. With the first, text-based
  schema, 30,000 presence documents took 13.5 MB of data and 5.5 MB of
  indexes; the tiny schema takes about 45% less (10,000 documents: 2.49 MB).
- Bandwidth at heavy use: about 2.1 million requests a day at roughly 400
  bytes each (most polls answer `304` with no body) is about 25 GB a month.
  That is over managed free tiers, and about 0.25% of a 10 TB VM allowance.
- Not yet measured: TLS (a reverse proxy such as Caddy adds a little CPU per
  request), and the ES256 JWKS path (HS256 was used here).

## Plan

1. **Service** (done) in `services/presence/` (Rust: axum, the official `mongodb`
   driver, `jsonwebtoken`), its own Cargo project, so the app's build is
   untouched. Tests run against a MongoDB in Docker.
2. **Load test** against it locally with the heavy-use mix above (done: see
   [Measured](#measured)).
3. **App, opt-in:** a "Presence server URL" in Developer tools (dev builds
   only), next to "Live map URL". Empty (the default) = Supabase, exactly as
   today. Set = spots, viewers and friend polling go to the service.
4. **Try it with a few friends** on dev builds: Atlas M0 plus a host for the service.
5. **Decide:** keep Supabase, or move the map for everyone (a release, with
   the Supabase path kept as a fallback).

Rollback at any point: clear the URL in Developer tools. Nothing in Supabase
is changed or removed by this experiment.

## Open questions

- Hosting for the service (Atlas is only the database): a free VM, or a free
  container host that doesn't sleep when idle. Oracle Cloud Always Free needs
  an account with a card for verification.
- Which key signs this project's access tokens (JWKS or the legacy secret):
  check Supabase → Project Settings → JWT keys.
- Later: push instead of polling (Server-Sent Events), so an open map gets a
  friend's move at once and the 30-second polls disappear.
