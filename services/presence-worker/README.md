# opennet friends service on Cloudflare Workers

Friends, friend requests and campus spots for dev builds of opennet, on
MongoDB. The app uses it when Settings → Developer tools → Presence server URL
is set (or built in); otherwise everything stays on Supabase as in the
official app. Supabase still does Google sign-in: this service checks its
access tokens.

**Students only.** Every call needs a token whose email is
`<register number>@sastra.ac.in` (6–12 digits). Faculty addresses (names) and
other domains get `403 students_only`. The reg no is read from that email on
every call and never from a request body, so it is fixed for the account.
Signing in with another student account is that student's own identity.

## API

| Call | Does |
| --- | --- |
| `POST /v1/me` `{"key"?}` | Creates or refreshes my profile (name and picture from the token) and my card key (X25519 public key, base64url). Returns `{reg, name, avatar, sharing}`. |
| `PUT /v1/me/sharing` `{"on"}` | Ghost mode off/on. |
| `PUT /v1/me/spot` `{"s"}` | My packed grid spot, or `null`. |
| `DELETE /v1/me` | My spot (sign-out). Friends stay. |
| `DELETE /v1/me/account` | My profile, friendships, requests and spot. |
| `GET /v1/roster` | `{friends, incoming, outgoing}` with `ETag`. A friend has `i, reg, name, avatar?, share, ghost, card?, needs_card?`. |
| `GET /v1/friends` | Friends' spots `[{i, s?, t}]` with `ETag`. |
| `POST /v1/requests` `{"reg"}` | Sends a request (`requested`), or accepts theirs if they had asked (`friends`). |
| `POST /v1/requests/:reg/accept` | Accept. |
| `DELETE /v1/requests/:reg` | Decline theirs, or cancel mine. |
| `PUT /v1/friends/:reg/share` `{"on"}` | Show my spot to one friend. |
| `PUT /v1/friends/:reg/card` `{"card"}` | My reg no + DOB sealed to their key. |
| `DELETE /v1/friends/:reg` | Unfriend. |

Errors are `{"error", "code"}`; the app words each `code` itself.

## Data (MongoDB)

```js
users    { _id: UUID, r: "128156078", n: name, a?: picture, k?: card key, g?: true (ghost), c, t }
         unique index r
links    { _id: "<lo>|<hi>", u: [lo, hi], f: friends?, by: requester,
           cl?, ch?: sealed cards (lo's for hi, hi's for lo),
           zl, zh: lo shows hi their spot, hi shows lo, t }
         index u (multikey)
presence { _id: UUID, s?: packed spot, t, v: [viewer UUIDs], g?: true }
         TTL index t (30 min), index v (multikey)
```

- One `links` document per pair: a request (`f: false`) becomes the
  friendship when accepted. The pair key makes duplicates impossible, also
  when both ask at the same moment.
- `presence.v` (who may see my spot) is derived from `links` by the server
  (`refreshViewers`) whenever a friendship, a share switch or ghost mode
  changes. Phones never send it, so they can't widen it.
- A spot write is one MongoDB write. Only the first one after the document
  expired (30 minutes) reads profile and links to rebuild it.
- **Timetables** are not stored. Once friends, each phone seals its own reg
  no + DOB to the other's card key and leaves it in `links`; the friend's
  phone opens it and reads the timetable from SASTRA's parent portal. The
  server can't open a card. A new card key (reinstall) clears the cards
  sealed to the old one, and `needs_card` asks friends' phones for new ones.
- A new Supabase account for the same email (deleted, signed up again) takes
  over the reg no; the old profile and its links go.

## How a request flows

```
phone ── HTTPS ──▶ Worker (nearest Cloudflare city)
                     │ 1. checks the Supabase token: signature (JWKS, cached),
                     │    exp, aud, issuer. Refuses with 401 without a DB call.
                     │ 2. drops the token, passes only the user id
                     ▼
                   Durable Object "presence" (one, in one city)
                     │ 3. per-user rate limit (in memory)
                     │ 4. one MongoDB connection kept open between requests
                     ▼
                   MongoDB Atlas M0
```

Why a Durable Object: a plain Worker can't keep a connection between
requests, so each one would open a new TCP + TLS connection to Atlas
(~300 ms). The Durable Object keeps it (~35 ms warm, per Cloudflare). It is
evicted after about 1–2 minutes without requests; the next request then
reconnects once.

The Rust server in [`../presence`](../presence) has only the earlier
presence-only API (spots, client-sent viewers). The app's MongoDB mode needs
this Worker.

## Quiet hours

Friends' places are off from **21:00 to 07:00 IST** (`QUIET_HOURS: "21-7"` in
`wrangler.jsonc`; `"off"` turns them off). `PUT /v1/me/spot` and
`GET /v1/friends` then answer `403 {"code": "quiet_hours"}`, checked before
the token, so no Durable Object request is spent. Friend requests and the
roster work at night. The app doesn't call either route then
(`presence_server::QUIET_FROM_IST`/`QUIET_TO_IST`): change both together.

## Daily limit per student

Each account (one SASTRA Google account, so one reg no) gets **100 calls per
UTC day** (`DAILY_LIMIT` in `wrangler.jsonc`). The day resets at 00:00 UTC
(05:30 IST), with Cloudflare's own daily count.

- Every call reaching the Durable Object counts, `304`s included. Each
  answer carries `x-opennet-remaining`.
- The app shows a popup once (reason + Support opennet, the fundraiser's
  page), also when Cloudflare's own 100,000 a day runs out (its `429` page).
- Past the limit: `429 {"code": "daily_limit"}` with `x-opennet-limit: daily`
  and `Retry-After` (seconds to the reset). `DELETE /me` (sign-out) and
  `DELETE /me/account` still work.
- The app stops calling after the first such answer until the reset
  (`presence_server::check_daily`): a refused call still costs one of
  Cloudflare's 100,000 a day.
- Counters are kept in memory and saved to Durable Object storage at most
  once a minute, in 16 shards (`src/daily.ts`): at most ~23,000 storage writes
  a day, under the free plan's 100,000. A restart before a save forgets up to
  a minute of counts, in the student's favour.
- The 10-minute burst limits (`BUDGET`) still apply on top.

With 5,000 students the 100 is a ceiling, not an average: if more than ~1,000
use all of it on one day, Cloudflare's 100,000 runs out first.

## Free plan limits (checked 2026-12-22)

| Limit | Free | What it means here |
| --- | --- | --- |
| Requests | 100,000 / day (UTC) | The binding limit. Every app call is one. |
| Durable Object requests | 100,000 / day | One per app call, so the same cap. |
| CPU per request | 10 ms | Token check is well under 1 ms. |
| Durable Object duration | 13,000 GB-s / day | One object busy all day ≈ 11,000. |

Over 100,000 requests a day, Cloudflare answers with error 1027 until 00:00
UTC (05:30 IST), and the map shows friends as unavailable.

With the load model in `../presence/README.md` (a heavy user ≈ 200 calls a
day), that is **about 500 heavy users a day**, or about 3,000 with ~30 calls a
day each. Atlas M0 carries about 5,000. Levers: poll less often while the map
is idle, or the Workers Paid plan ($5/month, 10 million requests).

## Setup

```sh
npm ci
npx wrangler login                      # once, in a browser
npx wrangler secret put MONGODB_URI < ~/.config/opennet-presence/mongo-uri
npx wrangler deploy                     # prints https://opennet-presence.<you>.workers.dev
```

Atlas must allow Cloudflare's addresses: Workers have no fixed outgoing IP,
so the access list needs `0.0.0.0/0`. The database user's password is then
the only lock, so make it long and give it only `readWrite` on `opennet`.

Settings (`wrangler.jsonc`): `SUPABASE_URL` (public), `PRESENCE_DB`.
Secrets: `MONGODB_URI` (required), `SUPABASE_JWT_SECRET` (legacy HS256
tokens, and the tests).

## Tests

```sh
npm run check                           # TypeScript
npm run dev:test &                      # local Worker on :8787, local MongoDB
npm run test:e2e                        # 13 end-to-end tests
npm run test:unit                       # quiet hours
```
