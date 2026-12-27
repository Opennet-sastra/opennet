# Presence service

Friends, friend requests and the campus map's live part (where friends are)
run on a Cloudflare Worker backed by MongoDB Atlas. Supabase keeps Google
sign-in, the calendar, the mess menu and feedback.

The service lives in [services/presence-worker](../services/presence-worker/):
its README has the API, the data layout, the limits of the free plans and the
deploy steps. The app side is in
[friends.md](friends.md#friends-on-the-worker) and
[campus-map.md](campus-map.md#what-friends-see-the-grid).

## Why it is separate from Supabase

The map was about 70% of the app's Supabase traffic: every sharing phone sends
its grid spot when it changes and a heartbeat every 10 minutes, and an open
map polls friends every 30 seconds. On the free plan the limit that breaks
first is egress (5 GB a month). Presence is tiny, short-lived, rewritten
constantly and read by key, so it suits a separate store.

## How it fits together

```text
 Phone ── Google sign-in ──► Supabase (auth only)
   │
   │ Supabase access token (JWT) on every call
   ▼
 Cloudflare Worker ── checks the token itself, no call to Supabase
   ▼
 MongoDB Atlas: profiles, friendships, requests, spots (TTL index)
```

- **Students only:** the token's email must be `<register number>@sastra.ac.in`.
- **A spot is a grid square, never coordinates.** One packed integer, deleted
  by MongoDB's TTL index a day after the last update. For 30 minutes it counts
  as where you are; after that, or once you leave campus, as where you last
  were, which friends see only by tapping your name. Ghost mode, switching
  sharing off and signing out delete it at once.
- **Each friend is a separate switch:** you can hide your spot from one
  friend, or go ghost for everyone.
- **At most 5 friends** per person.
- **Built in to release builds** by the Release workflow
  (`OPENNET_PRESENCE_URL`, from the `PRESENCE_URL` variable, else the
  production Worker). Dev builds can change it under More → Developer tools →
  Presence server URL; `off` goes back to the Supabase path.

## Limits

The free Cloudflare plan allows 100,000 requests a day, which is the limit
that binds first; the Worker README has the numbers and the ways to raise it.
