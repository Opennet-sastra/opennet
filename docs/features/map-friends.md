# Friends on the campus map

See which campus zone your friends are in. The phone works out its own zone
on-device ([../campus-map.md](../campus-map.md)) and shares only the **zone id**
with friends, never coordinates.

Decisions (per user, 2026-12-03):

| | Choice |
|---|---|
| Identity | **Google sign-in** (Supabase Auth). The portal login stays on the phone; Supabase never sees it. |
| Becoming friends | **Invite code / QR**, mutual. No search: nobody can find you without your code. |
| Server logic | **SQL functions** called over PostgREST (`POST /rest/v1/rpc/<name>`). No edge functions needed yet. |
| When shared | **Map open and in the background.** Background needs sastrakit + Android work (below). |

## Database

Migrations: `supabase/migrations/20261203062736_map_friends.sql` and `…062927_map_friends_hardening.sql`
(advisor fixes). **Applied to the project on 2026-12-03**, `pg_cron` job `map-friends-cleanup` active.
Remaining advisor warnings are the intended RPCs (security definer, callable by signed-in users).
Tests: `supabase/tests/map_friends.test.mjs` (`cd supabase/tests && npm install && npm test`,
runs the real migration on PGlite with a stand-in `auth` schema).

| Table | Holds | Client access |
|---|---|---|
| `profiles` | display name, Google avatar URL, `sharing` (false = ghost mode) | read self + friends; update own `display_name`, `sharing` |
| `friendships` | one row per direction (a→b, b→a) | read own rows |
| `friend_invites` | 8-char code, creator, 24 h expiry, who redeemed | read own invites |
| `friend_invite_failures` | wrong-code attempts (rate limit) | none |
| `presence` | `user_id → zone_id, updated_at` | read self + sharing friends |

No table is writable by clients except the two profile columns; everything else
goes through the functions. A profile is created by a trigger when a Google
user first signs in. An hourly `pg_cron` job deletes zones older than a day,
invites expired a week ago and old failure rows.

## API (what the app calls)

All need the user's JWT (`Authorization: Bearer <access_token>` + `apikey`).

| RPC | Body | Returns | Notes |
|---|---|---|---|
| `set_my_zone` | `{"p_zone": "w674921391"}` or `{"p_zone": null}` | — | Call on every confirmed zone change and as a heartbeat (≤ 10 min). `null` = off campus. Ghost mode stores nothing. |
| `friends_presence` | `{}` | `[{friend_id, display_name, avatar_url, zone_id, updated_at}]` | `zone_id` is `null` when unknown: older than **30 min**, ghost mode, or never sent. |
| `create_invite` | `{}` | `[{code, expires_at}]` | Max 5 open codes (`hint: invite_limit`). QR payload: `opennet://friend/<code>`. |
| `redeem_invite` | `{"p_code": "K7QX2M9P"}` | `[{friend_id, display_name, avatar_url}]` | **Empty array = wrong, used or expired code.** Errors by `hint`: `invite_own`, `already_friends`, `invite_rate_limited` (10 wrong codes/hour). |
| `remove_friend` | `{"p_friend": "<uuid>"}` | — | Both directions. |
| ghost mode | `PATCH /rest/v1/profiles?id=eq.<me>` `{"sharing": false}` | — | Also deletes your current zone. |

Zone ids are `campus.geojson` feature ids. OSM ids (`w…`) are stable unless a
way is deleted in OSM; keep `cargo test campus` green when regenerating.

## Setup only you can do

1. **Google Cloud console**: create an OAuth client (Web application). Authorized
   redirect URI: `https://<project-ref>.supabase.co/auth/v1/callback`.
2. **Supabase dashboard → Authentication → Providers → Google**: paste the client
   id + secret, enable.
3. **Authentication → URL configuration → Redirect URLs**: add
   `opennet://auth-callback` (Android) and `http://127.0.0.1:*/auth-callback`
   (desktop loopback).

## App (done)

| Piece | Where |
|---|---|
| Google sign-in, session, refresh | `src/features/account/` ([account.md](account.md)) |
| RPC client: presence, invites, remove, ghost mode | `src/features/campus_map/presence.rs`. Every call goes through `AccountState::fresh_session`, the single owner of the session (Supabase rotates refresh tokens; a second copy would end up holding a dead one). |
| Zone sender | Map screen: confirmed real-GPS zone change → `set_my_zone`, heartbeat every 10 min while the map is open. Simulated positions are never sent. |
| Friend markers + list | Map screen polls `friends_presence` every 30 s while open. |
| **Map → Friends** (`/map/friends`) | Ghost-mode switch, "Get my invite code" (shown as `K7QX 2M9P`, share on WhatsApp or copy), "Add a friend" by code (accepts lowercase, spaces, dashes or a pasted `opennet://friend/<code>` link), friend list with Remove. Server refusals map to plain messages by `hint`. |

No QR yet: scanning one would need a camera scanner in the app or an
`opennet://friend/<code>` deep link that Rust can read; the code is typed instead.

## Background sharing (next)

Not built yet: needs an APK build and a phone to test.

Findings for dx 0.7.10 (checked in its source): `[android.raw] application` is
parsed but never reaches the manifest, so a `<service>` or `<receiver>` needs a
full custom manifest (`[application] android_manifest = "android/AndroidManifest.xml"`,
copied verbatim, no merging; start from dx's `AndroidManifest.xml.hbs` and keep the
activity, `lib_name`, permissions and `network_security_config`). Only
`MainActivity.kt` is copied, so the service and receivers go in that same file
(package `dev.dioxus.main`). The Kotlin side cannot read the Rust session, and must
not refresh it (rotation would sign the app out), so it needs its own credential:
e.g. a revocable per-device key (`create_device_key()` → `set_zone_with_key(key, zone)`)
and the zone polygons handed over by Rust through the `OpennetAndroid` bridge.

Plan (Kotlin in this repo, not sastrakit): Distributed as
   an open-source APK (no Play Store), so no Play background-location declaration.
   - One OS geofence (Play services `GeofencingClient`) around the campus boundary.
     Android wakes the app on enter/exit even when it's closed.
   - On enter: start a `location` foreground service (allowed from the background
     for geofence events) with a "Sharing your zone" notification + Pause action.
     Every 1–2 min a balanced-power fix → zone via the Rust `ZoneIndex` (JNI) →
     `set_my_zone` on change, heartbeat every 10 min.
   - On exit: `set_my_zone(null)`, stop the service.
   - Re-register the geofence on boot; per-building geofences are not used
     (circles ≥ ~100 m are needed for reliability, buildings are 30–70 m).
   - One-time setup the app guides: location "Allow all the time", battery
     "Unrestricted", Autostart on Xiaomi/Vivo/Oppo/Realme.
   - Limits: 1–3 min arrival latency; nothing runs after a force stop until reopened.

## Later

- Account deletion (Play Store requirement): an edge function with the service
  role, because deleting `auth.users` needs admin rights.
- Realtime subscriptions instead of polling.
