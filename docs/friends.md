# Friends

> **Shipped builds run Friends on the Cloudflare Worker** (MongoDB): student
> Google accounts only, friends by reg no with requests, at most 5 friends.
> See [Friends on the Worker](#friends-on-the-worker) at the end. The rest of
> this page describes the original Supabase flow (invite code and QR), which
> the app still uses only when no presence server URL is set (a local build
> without one, or a dev build with it set to `off`).

One friends list for the whole app. Before this there were two unrelated
ones: map friends (an invite code, on Supabase) and timetable friends (reg no
+ DOB, on the phone). The same person was added twice and managed in two
places. Now there is **one Friends screen, one list, one row per person**,
and one QR scan adds a friend for everything at once.

## What the student sees

**Friends screen** (`/friends`: More → Friends, the Map tab's 👥, the
Timetable Friends tab's "Manage friends"):

- **Scan QR** (main way): opens the in-app camera. Scan → "You and Arjun are
  friends": both see each other on the map **and** both get each other's
  timetable.
- **You in Friends** ("You: Name · reg no"): the portal account your QR and
  scans speak for. With one portal account it is that one; with several, you
  pick one before your first scan or QR and can *Change* it any time (here
  or on My QR).
- **My QR**: what the friend scans. Carries that account's reg no + date of
  birth. Has a "make a new QR" button and, for friends far away, the 8-letter
  code (map only).
- **Friends (n)**: every friend with their spot on campus and what you share
  (`Map · Timetable`, `Map`, `Timetable`). Tap one for: where they are, their
  timetable (opens the Timetable Friends tab on them), *Show my spot to
  them* (per friend), Remove.
- **Other ways to add**: *Enter a friend's code* (map only) and *Reg no and
  date of birth* (timetable only, no account needed: the old natural flow).
- **Share my spot on campus**: ghost mode.

**Date of birth** (`identity.rs`): the one given in Student details. A DOB is
used only after the parent portal accepts it (a login, then straight out):
Student details checks it on save (refused → error; portal unreachable →
saved, checked before Friends uses it), and Friends checks any DOB not yet
accepted. When no DOB is known for the account (older installs: sastrakit's
copy is write-only), Friends asks once, checks it, and also saves it to
Student details. Friends keeps it in plain `friends-identity.json` (no extra
encryption) with the chosen account; signing an account out deletes its entry.

The Map and Timetable tabs keep their friend views and read the same list.

## How one scan works

```
 A (shows QR)                    Supabase                    B (scans)
 create_invite() ─────────────▶ friend_invites
 QR = code + A's reg no + DOB + one-time public key ───────▶ reads QR
                                                              seal(B's reg no + DOB, A's key)
                               ◀── redeem_invite_v2(code, sealed) ──
                                friendships (both ways)       parent portal ← A's reg no + DOB
                                friend_invites.reply = sealed       = A's timetable
 claim_invite_replies() ◀──────
 open(sealed) = B's reg no + DOB → parent portal = B's timetable
```

- **The QR** is `https://opennet.punith.tech/#f1.<code>.<reg>.<ddmmyyyy>.<key>`
  (`src/features/friends/qr.rs`). A plain phone camera opens the website.
  The part after `#` never leaves the phone. Without an opennet account,
  code and key are `-`, and the QR adds a timetable-only friend.
- **Timetables never touch our server.** Each phone reads its friends'
  timetables from SASTRA's parent portal with their reg no + DOB, as the old
  flow did, and keeps them sealed on the phone (`friends.sealed`).
- **The way back** (so A gets B's timetable from one scan): B seals its own
  reg no + DOB to the one-time key from A's QR (X25519 sealed box,
  `card.rs`). The server stores those bytes but cannot open them, and
  `claim_invite_replies()` clears them when A's phone collects them (or
  after a day). A keeps the secret key on the phone (`friends-me.sealed`)
  until then.
- **The QR holds your DOB**, the parent portal's password, so show it only to
  friends. Each code works once, and a new QR appears after it's used.

## Server (`supabase/migrations/20261220120000_friends_v2.sql`)

| Change | Why |
|---|---|
| `profiles.reg_no` + `set_my_reg_no()` | Your portal identity on your account; friends see it, and it joins a QR friend to the same person added by reg no |
| `friendships.share_zone` + `set_friend_share_zone()` | Hide your spot from one friend |
| `friend_invites.reply` (not client-readable) | The sealed card on its way back |
| `redeem_invite_v2(code, reply)`, `claim_invite_replies()` | Scan / collect |
| `friends_overview()` | One call for the Friends screen |
| `friends_presence()`, presence RLS respect `share_zone` | Map keeps working with the old call |

Old apps keep working: nothing they call changes its arguments. The app works
before the migration too: `friends_overview` falls back to
`friends_presence`, `redeem_invite_v2` to `redeem_invite` (no way back), and
the rest are skipped. Tested on Postgres 16 with a stub `auth` schema.

## Code (`src/features/friends/`)

```
model.rs    Friend (timetable half): reg no, nickname, DOB, timetable, account_id
state.rs    FriendsStore (context, app root) + merge(): server + phone → Person
remote.rs   friends RPCs          flow.rs   make QR / add from QR / collect cards
qr.rs       QR payload            card.rs   sealed reg no + DOB
identity.rs which portal account is me + its checked DOB (plain JSON)
me.rs       QR keys, cards waiting for a timetable fetch (sealed)
scan.rs     camera bridge (Android ScanActivity: CameraX + ZXing, offline)
store.rs    friends.sealed (moves the old plain friends.json in once)
service.rs  parent-portal fetch + DOB check   logic.rs  now / free together
ui/         hub (Friends screen), setup (account + DOB), my_qr, person,
            list + detail (Timetable tab), add_sheet
```

New friend features (exam schedules, "meet me at", groups) add a half to
`Person` and a share switch. The add flow, list and permissions stay the same.

## Friends on the Worker

Release builds have the Worker's URL built in (`OPENNET_PRESENCE_URL` in the
Release workflow), so Friends runs on the MongoDB service
(`services/presence-worker`). Dev builds can change it under More → Developer
tools → Presence server URL (`off` = Supabase). Supabase is used only for
Google sign-in.

- **Limit:** at most 5 friends (`friends/limit.rs`; the Worker enforces it
  too, `MAX_FRIENDS`). People who already had more keep them; only adding is
  blocked. At the limit the Friends screen shows a card that opens the
  **Support opennet** screen (More → Friends → limit card), which pays by UPI
  (`src/features/upi/`: amount picker, opens the phone's UPI app) or falls back
  to <https://opennet.punith.tech/support/>.

- **Students only.** Sign-in keeps only `<reg no>@sastra.ac.in` accounts
  (`account::state::sign_in`); the service refuses any other token. Faculty
  addresses (names, not digits) and personal Gmail can't use Friends.
- **You are your email's reg no.** It comes from the token on every call and
  can't be changed. Signing in with another student account is that student.
  Portal accounts added on the phone play no part in Friends.
- **Adding:** type a friend's reg no, or scan their QR
  (`https://opennet.punith.tech/#f2.<reg no>`, nothing else in it). They get a
  request and accept. Asking someone who already asked you makes you friends.
- **Timetables need no request.** *Add a friend's timetable* (Friends, or
  Timetable → Friends) asks for the friend's reg no and DOB, and this phone
  reads their timetable from the parent portal and keeps it on this phone
  (`ui/add_sheet.rs`, `service::fetch_timetable`). The friend does nothing and
  isn't told, no opennet account is needed, and nothing goes to our service.
  It works signed out and with Friends switched off. A friend from a request
  whose timetable is missing needs only their DOB (tap them → Timetable).
  The DOB is the parent portal's password, so the sheet asks for it only from
  friends who gave it.
- **Cards** still save that step between friends from a request: a phone that
  already knows its owner's DOB (Student details, checked with the parent
  portal) seals reg no + DOB to the friend's long-term card key and leaves it
  on the service, which can't open it (`friends/cloud.rs`, `sync`). Friends
  no longer asks for your own DOB.
- **Map:** spot sharing per friend and ghost mode are on the service, which
  works out who may see your spot from friendships itself.

Code: `friends/cloud.rs` (calls and sync), `friends/ui/cloud_hub.rs` (the
screen), `friends/qr.rs` (`encode_student`, `student_reg`). `remote.rs`
sends `overview`, `set_share_zone`, `remove_friend` and `set_sharing` there,
so the map, the person sheet and the Timetable tab work unchanged.
