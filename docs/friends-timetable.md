# Friends' timetables

See your friends' class timetables in the app, so you can tell where they are
and when you're both free. Each timetable is fetched **by your own phone**
from SASTRA's parent portal and stored only on your phone. There's no opennet
server and no shared database of timetables.

> Status: **built in the app (2026-12-04), untested against the live parent
> portal.** sastrakit already had what the plan below asked for: a parent
> `PortalClient` (`PortalKind::Parent`, `Credentials::parent(reg, dob)`) and
> the timetable page parser, so `src/features/friends/` calls them directly
> and stores friends itself in `friends.json` (app data dir). The UI is the
> **Friends** tab of the timetable screen (replacing the unbuilt week grid)
> and the More → Friends route. Remaining gaps: manual captcha fallback, and
> confirming the parent portal serves `academy/frmStudentTimetable.jsp`.

---

## Contents

1. [The idea](#the-idea)
2. [Why this design](#why-this-design)
3. [How it works](#how-it-works)
4. [What exists today vs. what's needed](#what-exists-today-vs-whats-needed)
5. [sastrakit work](#sastrakit-work)
6. [App work (opennet)](#app-work-opennet)
7. [Data model](#data-model)
8. [Screens](#screens)
9. [Refreshing and errors](#refreshing-and-errors)
10. [Link with the campus map](#link-with-the-campus-map)
11. [Open questions (TBD)](#open-questions-tbd)
12. [Build order](#build-order)
13. [Testing](#testing)
14. [Later / out of scope](#later--out-of-scope)

---

## The idea

1. You add a friend with their **register number and date of birth**.
2. sastrakit logs into SASTRA's **parent portal**, which needs only reg no,
   DOB and a captcha. The captcha is solved on the device, like the student
   portal's.
3. It scrapes the friend's **timetable** and stores it locally.
4. The app shows each friend's timetable, and later "who's free now" and
   "free together".

## Why this design

- **No server or API calls.** Everything happens between the phone and
  SASTRA's own portal, as with the rest of the app.
- **No mass collection.** opennet never stores every student's timetable or
  maps students to classes. Each phone holds only the friends its owner added.
- **Uses an existing, read-only channel.** The parent portal is SASTRA's own
  design: reg no + DOB, read-only views. Using it this way was an explicit
  product decision.

## How it works

```text
 Add friend (reg no, DOB, nickname)
        │
        ▼
 sastrakit: fetch parent-portal captcha ──► solve on device (ONNX)  ──fallback──► user types it
        │
        ▼
 sastrakit: parent-portal login (reg, DOB, captcha)  ──► session (kept only for this fetch)
        │
        ▼
 sastrakit: scrape timetable page ──► Timetable { slots[] }
        │
        ▼
 sastrakit storage: save under the friend's reg no ──► app reads it, renders grid / "now"
```

The friend's DOB is needed again only to **refresh**. The app keeps it so a
refresh is one tap, and never sends it anywhere except the parent portal.

## What exists today vs. what's needed

At sastrakit rev `28f3083` (the one `Cargo.toml` pins):

| Piece | Today | Needed |
|---|---|---|
| Captcha fetch + on-device solve | ✅ student portal (`fetch_captcha`, `try_solve_captcha_debug`) | Same for the parent portal (**TBD**: same captcha type?) |
| Captcha solve on Android | ✅ model runs on `tract`, compiled into the app | — |
| Student portal login + scraping | ✅ `scraper/src/portal/student.rs`, base `https://webstream.sastra.edu/sastrapwi` | — |
| **Parent portal login** | ❌ | New |
| **Timetable scraper** | ❌ (no timetable for students either) | New |
| **Multiple profiles** (friends) | ❌ `Storage` holds one session + one `PortalData` | New |
| **Persistent storage** | ❌ in memory only (sastrakit task 05) | Needed, or friends vanish on restart |

## sastrakit work

Per the project rule in the README, portal logic belongs in sastrakit, not in
this app. Proposed additions (names are suggestions):

**`domain`**

```rust
pub struct ParentCredentials { pub reg_no: String, pub dob: NaiveDate /* or String in portal format */ }

pub struct Timetable {
    pub reg_no: String,
    pub semester: Option<String>,
    pub slots: Vec<TimetableSlot>,
    pub fetched_at: i64,            // unix seconds
}

pub struct TimetableSlot {
    pub day: Weekday,               // Mon..Sat
    pub period: u8,                 // 1-based
    pub start: Option<NaiveTime>,   // if the page gives times
    pub end: Option<NaiveTime>,
    pub course_code: String,
    pub course_name: Option<String>,
    pub room: Option<String>,       // TBD: does the page show rooms?
    pub faculty: Option<String>,
}
```

**`scraper`**: a new `portal/parent.rs`:
- `fetch_captcha()`: the parent-login captcha image
- `login(creds, captcha) -> ParentSession`
- `timetable(&session) -> Timetable`, parsed from the page HTML
- Fixture tests with saved, anonymised HTML of the login and timetable pages,
  like `public/tests.rs`

**`storage`**
- `set_friend_timetable(reg_no, Timetable)`, `get_friend_timetables()`,
  `remove_friend(reg_no)`
- Friend list entries hold `reg_no`, nickname and DOB (the DOB is needed for
  refresh).
- Depends on task 05 (persistent storage). Until then, everything is lost on
  restart.

**`sync`**: `SyncService` methods the app calls:

```rust
async fn fetch_parent_captcha(&self) -> Result<CaptchaChallenge, DomainError>;
async fn fetch_friend_timetable(&self, creds: &ParentCredentials, captcha: &str)
    -> Result<Timetable, DomainError>;          // logs in, scrapes, stores, logs out
fn friend_timetables(&self) -> Vec<(Friend, Timetable)>;
fn remove_friend(&self, reg_no: &str);
```

The parent session must **not** replace the user's own student-portal
session. Keep them separate.

## App work (opennet)

- A new **Friends** tab (or a section under the Map tab), in its own module
  `src/friends/` (the README already asks to split up `main.rs`).
- An add-friend form: reg no, DOB, nickname, plus the captcha, auto-filled by
  OCR with manual fallback, as on the login screen.
- A friend list, a per-friend timetable view, and refresh/remove actions.
- Everything in the WebView with Dioxus. **No Kotlin.**

## Data model

On the phone, per friend:

| Field | Source | Notes |
|---|---|---|
| `reg_no` | user input | Key. |
| `nickname` | user input | Shown in the UI and on map markers later. |
| `dob` | user input | Kept only for refreshes. Never leaves the phone except to the parent portal. |
| `timetable` | scraped | `Timetable` above. |
| `fetched_at` | scraped | Shows "updated 3 days ago". |

## Screens

```text
Friends                              Arun (1234…)          ⟳  ⋮
┌──────────────────────────────┐     ┌────────────────────────────────┐
│ Now · Mon P3 (10:00–10:50)   │     │      Mon  Tue  Wed  Thu  Fri  Sat
│ Arun    CSE301 · LTC-204     │     │  P1  CSE301 …                  │
│ Divya   Free                 │     │  P2  …                         │
│ Karthik MAT201 · VKJ-105     │     │  P3  ▶ CSE301  ← highlighted now
│                              │     │  …                             │
│ [ Free together ▸ ]          │     └────────────────────────────────┘
│ [ + Add friend ]             │
└──────────────────────────────┘
```

1. **Friends home:** what each friend has *right now*, or "Free".
2. **Friend timetable:** a day × period grid with the current period highlighted.
3. **Add friend:** reg no, DOB, nickname and captcha, then a progress state,
   then success or an error.
4. **Free together:** periods where you and the selected friends are all free.
   Your own timetable comes from the student portal once sastrakit scrapes it.

## Refreshing and errors

- **When to refresh.** Timetables change rarely (once a semester, plus
  occasional updates), so refresh **only on a manual tap**, and suggest it
  when the data is older than ~2 weeks. No background jobs.
- **Captcha.** Each fetch needs one, auto-solved when possible. A
  "refresh all" would need one captcha per friend (**TBD**: does a
  parent-portal session allow switching students?).

| Error | What the user sees |
|---|---|
| Wrong reg no / DOB | "Reg no or date of birth didn't match." Nothing is saved. |
| Wrong captcha | A new captcha, with the form fields kept. |
| Portal down / offline | "Couldn't reach SASTRA." The cached timetable stays visible. |
| Page layout changed | "Timetable format changed. Please report." The parser fails loudly instead of showing a wrong timetable. |

## Link with the campus map

Once timetables have rooms, "where is my friend now" can be guessed with
**no location sharing**: the room of the current slot → its building → the
map highlights it ("Arun · probably in LTC"). This needs a room-to-zone table,
for example from room code prefixes to `campus.geojson` zone ids. That's
optional and later. Live presence (Supabase zone ids) stays a separate
feature; see [campus-map.md](campus-map.md).

## Open questions (TBD)

Answer these by inspecting the parent portal with a real (own) reg no + DOB:

1. Portal URL and login form fields: DOB format? hidden tokens?
2. Is the captcha the same kind as the student portal's, so the existing
   ddddocr model works?
3. Does the parent portal show the **timetable** at all? On which page, and
   in what HTML structure?
4. Does it include rooms and period times, or only course codes?
5. Rate limiting or lockout after failed logins?
6. Can one session view several students, or is it one login per student?
7. Semester boundaries: does the page say which semester it is?

## Build order

| Step | Where | Result |
|---|---|---|
| 1. Inspect the parent portal and save anonymised HTML fixtures | sastrakit | Answers to the open questions |
| 2. Parent login + timetable parser + fixture tests | sastrakit `scraper` | `Timetable` from HTML |
| 3. `SyncService::fetch_friend_timetable` + storage of friends | sastrakit `sync`/`storage` | API for the app |
| 4. Persistent storage (task 05) | sastrakit `storage` | Friends survive restarts |
| 5. Friends tab: add/list/view/remove | opennet `src/friends/` | Usable feature |
| 6. "Now" view and "free together" | opennet | The useful bits |
| 7. Room → building → map hint | both | Optional |

Bump the sastrakit `rev` in `Cargo.toml` after each sastrakit step lands.

## Testing

- **Parser:** fixture HTML → expected `Timetable` (sastrakit). Include an
  empty timetable, labs spanning several periods, and a changed layout (which
  must return an error, not garbage).
- **Logic:** "current period" and "free together" as pure functions in the
  app, with unit tests (fixed clock).
- **Manual:** add your own reg no + DOB first and compare with the portal.
- **Never commit** real reg numbers, DOBs or timetables. Anonymise fixtures.

## Later / out of scope

- Sharing your own timetable by QR code instead of reg + DOB.
- Notifications ("Arun is free now").
- Syncing friends between devices.
- Privacy controls, hiding, ghost mode and polling. These are deliberately
  postponed, as with the map presence feature.
