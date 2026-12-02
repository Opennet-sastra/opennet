# Auth and portal login

How a student signs in to the student portal, how the session is kept alive
and re-established, and what the app does when that fails.

> Status: **sign-in built, awaiting live-portal testing.** This records the
> agreed behaviour (per user spec) and behaviour worth matching from a
> reference implementation, and compares both with what opennet does today.
> Code: `src/features/auth/` (login screen, session redirect, hard-failure
> dialog, sign out). Not yet: pull-to-refresh, parent DOB entry, deep links.

---

## Contents

1. [Decisions](#decisions)
2. [Scope](#scope)
3. [Login flow](#login-flow)
4. [Captcha step](#captcha-step)
5. [Session lifecycle](#session-lifecycle)
6. [Credential storage](#credential-storage)
7. [Error states and messages](#error-states-and-messages)
8. [UX touches worth keeping](#ux-touches-worth-keeping)
9. [Gap vs our current implementation](#gap-vs-our-current-implementation)
10. [Pitfalls: do not replicate](#pitfalls-do-not-replicate)

---

## Decisions

Per user spec (2026-11-30):

1. **Typed errors in sastrakit.** These are definitely needed and are being
   built in sastrakit. They will be done better than the reference's
   string-matched `SESSION_EXPIRED` error. The app branches on the error
   type, never on message text.
2. **Re-auth runs entirely in the background.** On pull-to-refresh or session
   expiry, the app calls sastrakit's scraper module, and sastrakit logs in
   again silently with the stored credentials and its on-device captcha
   solve. **There is no re-auth UI and no captcha screen.**
3. **Only a hard failure reaches the user.** If sastrakit returns one, such as
   invalid credentials after a password change, the app shows a dialog with
   a **Log out** button. The button logs the user out.
4. **sastrakit owns session persistence, background work and fetch order.**
   The app does none of it. It calls sastrakit and renders what comes back.
5. **Dropped:** the captcha-only quick re-auth screen from the reference.

---

## Scope

The reference has **two layers** of auth:

1. An **app account** (Google sign-in, plus a separate fresher login) that
   gets access and refresh tokens from the app's own backend.
2. A **portal login** (register number, password, captcha) that gets a portal
   session cookie (`JSESSIONID`). The backend makes the portal calls for the
   client.

opennet has **no backend and no app account**. It talks to the portal
directly from the device through sastrakit. Layer 1 doesn't apply, apart from
one rule described in
[Session lifecycle → Rules sastrakit should follow](#rules-sastrakit-should-follow).
The rest of this doc is about layer 2.

---

## Login flow

The full login form appears only for the **first** login, and again after a
logout. After that, every re-login happens silently inside sastrakit (see
[Decisions](#decisions)).

1. **Open the screen.**
   - Prefill the register number if one is stored.
   - Fetch a captcha right away.
2. **Captcha arrives** with three things: the image, the session id it is
   bound to, and an OCR guess. The guess is pre-filled into the captcha input.
3. **Password field.** It has a show/hide toggle. The reference stops input at
   8 characters and shows an inline hint when the user tries to type more.
   Check the portal's real limit before copying that.
4. **Captcha input.** The user types the code, or corrects the OCR guess.
5. **Submit.** The button stays disabled until a captcha has loaded, the
   required fields are filled and the code is the full 5 characters. While a
   request is in flight, more taps do nothing.
6. **On success:** sastrakit saves the credentials and session and syncs the
   data. The app switches to the logged-in state and shows whatever sastrakit
   has.
7. **On failure:**
   - Show the error inline.
   - Fetch a fresh captcha in the background, without clearing the error.
   - Clear the captcha input and put focus on it.
   - Keep the register number and password as typed.
8. **Back / close** on the login screen returns to the public tabs. It does
   not log the user out of anything else.

The reference also has a degree / programme picker on this form. It is
filtered by campus (register-number prefix `2…`) and remembered across
logins. Add it only if a feature needs it, such as fee or timetable variants.

---

## Captcha step

- **Each captcha belongs to one session.** The session id that comes with the
  captcha must be the one sent with the login. A new captcha means a new
  session id. Never mix them.
- **OCR.** The ONNX model runs on the device, and the user can type the code
  by hand if OCR fails (see `docs/captcha-onnx-android.md`). The silent
  re-login uses the same OCR inside sastrakit.
- **The user sees a captcha only on the first-login form.** Fetch hygiene
  worth having there:
  - Join a fetch that is already running instead of starting a second one.
  - Ignore non-forced reloads that come within about 1.2 s of the last one.
    The reload button forces a fetch and skips this check.
  - Time out after about 12 s.
  - Retry once with a short backoff. After that, show "Failed to load captcha"
    with a **Retry** button.
  - Treat a captcha that arrives with an empty image as a failure.
- **Input.** The reference uses 5 single-character boxes. Typing moves to the
  next box, and backspace on an empty box moves back and clears the previous
  one. "Done" on the last box submits. One field with a 5-character limit is
  simpler and works just as well. Whichever you use, take the code length
  from a single constant.
- **Refresh.** One tap. It clears the input and puts focus back on the first
  character.

---

## Session lifecycle

Per user spec, sastrakit owns all of this: storing and restoring the session,
detecting expiry, re-logging in silently, background refresh and the order
pages are fetched in. The app's part is small.

### What the app does

- **Startup.** Ask sastrakit for its stored state. If a session or
  credentials exist, start in the logged-in state and show the cached data.
  Don't block the UI on the network.
- **Pull-to-refresh.** Call sastrakit's refresh. sastrakit re-logs in silently
  if it has to.
- **Result handling**, by typed error:
  - **Success:** render the new data.
  - **Transient failure** (network, timeout, portal down): keep the cached
    data and at most show a small non-blocking notice.
  - **Hard failure** (invalid credentials, for example after a password
    change): show a dialog with a **Log out** button. See
    [Error states](#error-states-and-messages).
- **Logout.** Ask sastrakit to delete its credentials, session and cached
  portal data. Then reset the app's UI state and return to the public tabs.
  Device-level settings (theme and so on) stay.

### Rules sastrakit should follow

These come from the reference's session and token handling, and are listed
here so the sastrakit work can use them:

- **Network errors, timeouts and 5xx responses never count as a hard
  failure.** Only a definite rejection of the credentials does.
- **Wrong captcha is not a hard failure.** When the on-device OCR misreads,
  get a new captcha and retry a bounded number of times. Only then report a
  (transient) failure.
- **Allow one re-login at a time.** Queue the other callers behind it.
- **Never replace good cached data with empty data** when a scrape fails or
  the session has expired.
- **The expiry TTL is only a hint.** The reference assumes a session lasts 30
  minutes from login. If the server says the session is fine, it is fine.
- **Fetch the most important data first.** The reference gets attendance
  first, then CGPA, fees, internal marks and hostel attendance.
- **Background work fails quietly.** Only a hard failure is reported to the
  app.

---

## Credential storage

Silent re-login needs the **password stored on the device**. The reference
keeps its portal password and session id in **plain** app storage, which is
a mistake (see the pitfalls section). Per user spec, sastrakit handles
persistence. Whatever implements it should follow these rules:

| Item | Where | Notes |
|---|---|---|
| Register number | Normal app storage | Not secret. Used to prefill. |
| Password | OS secure storage only (Android Keystore-backed storage; the platform keyring on desktop) | Required for silent re-login. |
| Session id and issue time | Secure storage, or encrypted app storage | It grants full account access. sastrakit already hides it in `Debug` output. |
| Cached portal data | Normal app storage, under a per-user namespace | So that logout can delete it in one go. |

Never log a password, a session id or part of one (no "first 10 chars"
either).

---

## Error states and messages

| Situation | Message | Behaviour |
|---|---|---|
| Captcha timeout (login form) | "Captcha request timed out. Please check your connection and try again." | Retry button |
| Captcha network error (login form) | "Network error. Please check your internet connection and try again." | Retry button |
| Captcha other / empty (login form) | "Failed to load captcha. Please try again." | Retry button |
| Wrong captcha (login form) | sastrakit: "Wrong captcha. Try again." | New captcha, focus input |
| Wrong reg no / password (login form) | sastrakit: "Wrong registration number or password." | New captcha, keep fields |
| Other login failure (login form) | "Login failed: <reason>" | New captcha |
| Session expired | none | sastrakit re-logs in silently |
| Transient refresh failure | Optional small notice | Keep the cached data |
| **Hard failure after login** (credentials rejected) | Dialog, for example "Your portal password seems to have changed. Please log in again." | One button, **Log out**: logs out, then opens the login form |
| Missing required field | Disabled submit button rather than an error | n/a |

On the login form, show errors **inline** with an icon and the error colour,
not in blocking alert dialogs. The hard-failure dialog is the **only** modal
in the auth flow.

---

## UX touches worth keeping

- OCR guess pre-filled into the captcha input. (We have this.)
- A failed login replaces the captcha by itself and keeps what the user typed.
- Cached data stays on screen through expiry, errors and silent re-login.
- Keyboard flow: "next" moves reg no → password → captcha, and "done" on the
  captcha submits. When the captcha field gets focus, it scrolls into view
  above the keyboard.
- Password show/hide toggle.
- Deep link kept across login: a link opened while logged out lands on that
  screen after login.
- Logout keeps device-level settings.

---

## Gap vs our current implementation

What opennet does now (`src/features/auth/`):

- `AppRoot` opens one `Sastrakit` at startup (`OsVault` + on-device OCR solver)
  and provides it as `AuthState` context. If opening fails, a full-screen
  error replaces the router.
- Signed out, every route inside the shell redirects to Login; signed in,
  Login redirects to Home (both `replace`).
- Login: register number (last one prefilled, stored in plain app storage),
  password with show/hide, Sign in with busy state. No captcha field. Errors
  come from typed variants (`logic::LoginFailure`).
- After sign-in a background sync runs (`spawn_forever`, not tied to the screen).
  `Event::CredentialsInvalid` shows the mandatory dialog with **Log out**.
- Settings → Sign out calls `kit.logout()`, `OsVault::forget()`, then opens a
  fresh vault and kit. Settings → Developer → Sync status is a debug view.

| Idea | We have it? | Worth adding? |
|---|---|---|
| Captcha fetch + OCR | **Yes** (on-device, no UI) | n/a |
| New captcha after a failed login | **Yes** (sastrakit retries internally) | n/a |
| Clear login error messages | **Yes** (typed variants, inline banner) | Done |
| Double-submit guard | **Yes** (busy state) | n/a |
| Password redacted in `Debug` | **Yes** (sastrakit) | n/a |
| Typed errors (expired / hard auth failure / transient) | **Yes** (`Error::Portal(..)`, `ErrorKind`, `Event::CredentialsInvalid`) | Done in sastrakit |
| Expiry detection | **Yes** (sastrakit reports per-resource failures; stored data is kept) | Done in sastrakit |
| Silent background re-login | **Yes** (inside `sync`) | Done in sastrakit |
| Session + credential persistence across restarts | **Yes** (SQLite + `OsVault`) | Done in sastrakit |
| Offline-first cached portal data | **Yes** (store opened at startup) | Features read it as they land |
| Fetch priority order / background refresh | **Yes** (`SYNC_PRIORITY`) | Done in sastrakit |
| Hard-failure dialog with "Log out" | **Yes** (`CredentialsDialog`, in the shell) | Done; test with a changed password |
| Pull-to-refresh calling sastrakit refresh | No (no private-data refresh in `app.rs`) | **Yes, app side** |
| Logout tells sastrakit to wipe persisted secrets and cache | **Yes** (`logout()` then `OsVault::forget()`) | Done |
| Captcha fetch dedupe / timeout / retry (login form) | n/a (no captcha UI) | No |
| Inline "Retry" when the captcha fails | n/a (Sign in again retries) | No |
| Password show/hide toggle | **Yes** | Done |
| 5-box segmented captcha input | No (single field) | Optional. A single field is fine because OCR fills it |
| Password 8-character limit | No | Only after checking the portal's real limit |
| Degree / programme picker | No | Only when a feature needs it |
| Captcha-only quick re-auth screen | No | **No.** Dropped per user spec |
| Pending deep link kept across login | No | Later, when deep links exist |
| App account / Google sign-in / token refresh | No | No. opennet has no backend |
| Hard-coded review/demo bypass account | No | No (see pitfalls). If store review needs one, use a demo-data build flag |

---

## Pitfalls: do not replicate

- **Portal password in plain storage.** The reference keeps only its tokens in
  the secure store. The password and session id go in plain key-value storage,
  or `localStorage` on web.
- **Logging secrets.** The reference logs the first characters of the ID token
  and the refresh token. Don't log any part of a secret.
- **Errors swallowed into empty data.** A scrape failure must never look like
  "no attendance". sastrakit does this today (see the gap table).
- **The client TTL treated as the truth.** The 30-minute window is a guess.
  Some screens in the reference check it, others only check that a session id
  exists, and others only react to a 401. Pick one helper, use it everywhere,
  and let the server have the final say.
- **Module-level flags with a `setTimeout` reset** used as the "only one
  re-auth" guard. That is racy. Use a proper single-flight state instead.
- **Hard-coded bypass emails** repeated in at least four places. Each
  re-implements a "skip portal login" path with a dummy session id.
- **Two copies of the portal login screen.** An old one with its own captcha
  and submit logic sits next to the current modal. Keep a single login
  component.
- **Duplicated user-type heuristics.** The same "is this a fresher" checks on
  email domain and reg-no prefix appear in two files. The campus check
  (`regNo.startsWith("2")`) is repeated inline in several screens. Give each
  rule one helper.
- **A hand-kept list of keys to delete on logout.** It is easy to miss a new
  key. Put per-user data under one namespace and delete the namespace.
- **Closing the login form logs out of everything.** That is too harsh. In
  opennet, closing it should just return to the public tabs.
- **Blocking alert dialogs** for ordinary login errors, mixed with inline
  errors. Use one inline pattern. Keep the modal for the hard failure only.
- **`autoComplete="new-password"`** on the password field turns off password
  managers. Let autofill work.
- **Stale comments and magic numbers.** One comment says "6-box captcha" but
  the code renders 5 boxes. Captcha length, TTL and timeouts are scattered
  literals. Make them named constants.
- **Spoofed browser headers and dead client-side scraping code** kept next to
  the code path that is actually used. Delete what isn't used.
- **Trying many base URLs** (production, localhost, emulator, LAN) on each
  captcha fetch in production builds. Keep dev fallbacks out of release
  builds.
- **Errors detected by matching strings.** The reference throws
  `Error("SESSION_EXPIRED")` and compares `.message` / `.name`. Use typed
  error variants instead.
