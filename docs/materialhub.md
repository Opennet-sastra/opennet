# MaterialHub tab

MaterialHub (the SASTRA study-material site run by the student team
"sastranet", at `hub.sastra.edu/sastranet/materialhub`) opened inside opennet
as its own tab. It should feel like a screen of the app, not a website pasted
into it, and it should open instantly because the site is cached on the phone.

> Status: **plan only.** Nothing is implemented. The "Open questions" section
> lists facts about the site that must be checked in the spike (phase 0)
> before the design is final.

---

## Contents

1. [Goals](#goals)
2. [Non-goals](#non-goals)
3. [How the app works today](#how-the-app-works-today-why-this-is-not-trivial)
4. [Approach options](#approach-options)
5. [Recommended design](#recommended-design)
6. [Caching strategy](#caching-strategy)
7. [Making it not feel like a website](#making-it-not-feel-like-a-website)
8. [Files to add or change](#files-to-add-or-change)
9. [Build phases](#build-phases)
10. [Testing](#testing)
11. [Risks](#risks)
12. [Open questions](#open-questions)

---

## Goals

- A **MaterialHub** tab in the tab bar, next to Map, usable like any other tab.
- **Fast every time.** Second and later opens show content in well under a
  second, including with a bad or no connection.
- **No "website" feel:** no URL bar, no browser chrome, no white flash, no
  visible reload on tab switches, the app's own theme, back button handled by
  the app.
- **Works offline** for anything the user has already seen.
- Stays fresh: cached pages update in the background, so the user doesn't get
  stuck on old material lists.

## Non-goals

- Not a general browser. Only MaterialHub's own origin is loaded. Other links
  open in the system browser.
- Not re-implementing MaterialHub natively (no scraping into native lists).
  That's a possible later step, see [Later](#later).
- No changes to MaterialHub itself. We don't own it, so everything here works
  from the client side.
- No account-data syncing between MaterialHub and the SASTRA portal login.

## How the app works today (why this is not trivial)

opennet is a Dioxus 0.7 app (`features = ["mobile"]`). On Android the whole UI
is **one WebView**, serving the app's own HTML under Dioxus's custom origin.
The campus map already runs inside it (`src/campus/view.rs`, MapLibre).
`unsafe_code` is forbidden in the crate, so hand-written JNI to spawn a second
native `WebView` is not an option.

Consequences for embedding a remote site:

- An `<iframe src="https://hub.sastra.edu/...">` is the obvious route, but it
  fails if the site sends `X-Frame-Options` or CSP `frame-ancestors`.
- A **service worker** (the usual way to cache a site) needs a secure origin
  it controls. Our page isn't served from MaterialHub's origin, and the Dioxus
  origin is a custom scheme, so we can't register one for MaterialHub.
- A cross-origin iframe can't be scripted from the app (no theming, no
  back-button hooks, no link interception) unless we control what is served
  into it.

So the caching and the "feels native" goals both point to the same answer:
**the app itself must sit between the WebView and the network.**

## Approach options

| # | Approach | Fast / cached | Feels native | Effort | Verdict |
|---|---|---|---|---|---|
| A | Plain `<iframe>` of the live site | Only browser HTTP cache; no offline | Poor, can't theme or control | Tiny | Fallback only; blocked if framing is denied |
| B | Dioxus **custom protocol** (e.g. `mh://`) served by Rust: a caching proxy in front of the site, shown in an iframe or navigated directly | Full control: own disk cache, offline, stale-while-revalidate | Good: we can rewrite HTML, inject CSS and JS, strip frame blocking | Medium | **Recommended** |
| C | Rust fetches pages, parses them, renders native Dioxus components | Best | Best | Large, brittle against site changes | Later, per page, only if worth it |
| D | Second native WebView via JNI/Kotlin | Good | Good | High; breaks `unsafe` rule and the Dioxus-only build | No |

## Recommended design

Approach **B**: a caching proxy inside the app, reached through a custom URL
scheme.

```
 Dioxus WebView (app UI)
   │  MaterialHub tab = <iframe src="mh://app/..."> (or same-document navigation)
   ▼
 custom protocol handler (Rust)           src/materialhub/proxy.rs
   │  1. map mh://app/<path> → https://hub.sastra.edu/<path>
   │  2. look up disk cache  ──hit──► reply now (and revalidate in background)
   │  3. miss ──► fetch with HTTP client ──► store ──► reply
   │  4. rewrite HTML/CSS/JS responses (URLs, frame headers, injected shim)
   ▼
 disk cache (app data dir)                src/materialhub/cache.rs
```

Pieces:

1. **Custom protocol.** Register an asynchronous custom protocol on the
   Dioxus desktop/mobile config (wry's `with_asynchronous_custom_protocol`).
   The WebView treats `mh://` as its own origin, so the proxied site's
   requests all come back to Rust. Need to confirm Android's form of the
   scheme (wry exposes custom protocols on Android as
   `http://<scheme>.localhost/...`); the code must go through wry's helper, not
   hardcode either form.
2. **HTTP client.** Reuse whichever TLS-capable client `sastrakit` already
   pulls in so we don't add a second one. Check `Cargo.lock` first. Must work
   on Android (rustls, not system OpenSSL).
3. **Cache layer** (next section).
4. **Rewriter.** For HTML responses: rewrite absolute `https://hub.sastra.edu`
   URLs to the `mh://` form, drop `X-Frame-Options` and CSP `frame-ancestors`,
   and inject a small shim (theme, link handling, back handling, see
   [below](#making-it-not-feel-like-a-website)). CSS and JS are passed through
   unless they contain absolute URLs that break.
5. **Tab UI.** New `Tab::MaterialHub` in `src/app.rs`, a `TabButton`, and a
   `src/materialhub/view.rs` that renders the iframe. The iframe is created
   **once and kept mounted** (hidden with CSS when another tab is active), so
   switching tabs doesn't reload the site. Same idea as the one-time MapLibre
   eval in `src/campus/view.rs`.

If phase 0 shows the site works fine un-proxied (no frame blocking, simple
cookie login), a thinner variant is possible: keep the iframe but still route
through the proxy purely for the cache. The design above covers both.

## Caching strategy

Goal: the user never waits on the network for something they've seen.

| Resource | Policy |
|---|---|
| App shell: HTML pages the user opens, CSS, JS, fonts, icons, images | **Stale-while-revalidate.** Serve the cached copy immediately, refetch in the background, swap in on next load (or live-update, see below). |
| Study-material listings / search results (dynamic pages or JSON/XHR) | Stale-while-revalidate with a short max age (for example 10 min fresh, then show stale and refresh). Mark clearly if shown from cache while offline. |
| Downloaded material files (PDFs, slides) | **Cache on first open**, keyed by URL, size-capped with LRU eviction. Offered as "available offline". |
| Authenticated / user-specific requests (login, upload, POST, anything with `Set-Cookie`) | **Never cached.** Pass through. Cache key must not mix users: key on URL plus a login-state marker, and wipe on logout. |
| Anything non-GET | Pass through. |

Details:

- **Storage:** files under the app's data dir (one file per entry plus a small
  index), not in the WebView's cache, so we control size and eviction and it
  survives WebView data clears. Keep a total cap (for example 200 MB) with LRU
  eviction; user-visible "Clear MaterialHub cache" in Profile or settings.
- **Respect the site:** honor `Cache-Control: no-store` and `private`.
  Otherwise apply our own policy above, because the origin's headers are
  probably not tuned for an app.
- **Prewarm:** on app start (once logged in or on Wi-Fi), quietly fetch the
  MaterialHub home page and the user's most-visited section so the first open
  is warm. Skip on metered or low-battery conditions if detectable.
- **Offline:** if the network fails and there's a cache hit, serve it. If
  there's no cache, show an in-app "Not available offline" screen, not a
  browser error page.
- **Versioning:** include a cache schema version so an app update can drop
  incompatible entries.

## Making it not feel like a website

- **No chrome:** no URL bar, no site-level scrollbar styling mismatches. The
  tab bar of the app stays visible and consistent with other tabs.
- **No white flash:** set the iframe/WebView background to the app's theme
  colour and show the app's own skeleton/spinner until first paint.
- **Theme:** inject CSS that applies the app's colours and font to the site,
  where this can be done safely (variables or a thin override sheet). Keep it
  small; don't fight the site's layout.
- **Navigation:** intercept in-site links in the injected shim. Same-origin
  links stay in the tab; external links open in the system browser. Hardware
  back goes to the previous page inside the tab first, and only leaves the tab
  when there's no history.
- **Pull-to-refresh and loading bar** implemented by the app, not the site.
- **Touch feel:** disable text selection and tap highlight on chrome-like
  elements, `touch-action` tuned for scroll, no 300 ms delay, viewport meta
  matching the app.
- **Persistence:** keep scroll position and the open page when switching tabs
  and when the app returns from the background.

## Files to add or change

| File | Change |
|---|---|
| `src/materialhub/mod.rs` | New module; exports the view, protocol registration and cache settings. |
| `src/materialhub/proxy.rs` | Custom protocol handler: URL mapping, fetch, cache lookup, response rewriting. |
| `src/materialhub/cache.rs` | Disk cache: index, get/put, freshness, LRU eviction, clear. |
| `src/materialhub/rewrite.rs` | HTML/CSS URL rewriting and header stripping; pure functions so they're unit-testable. |
| `src/materialhub/shim.js` | Injected script: theme, link handling, back stack, offline banner, messages to the app. |
| `src/materialhub/view.rs` | Tab component: persistent iframe, loading and offline states. |
| `src/main.rs` | Register the custom protocol on the Dioxus launch config. |
| `src/app.rs` | Add `Tab::MaterialHub`, a `TabButton`, and route it to the view. |
| `Cargo.toml` | Only if the HTTP client isn't already available through `sastrakit`; avoid adding a second one. |
| `Dioxus.toml` / Android manifest | Confirm network permission (already needed for the portal) and any cleartext rules if the site mixes http. |
| `FEATURES.md`, `docs/README.md` | Add a row and a link; keep this doc's Status line current. |

## Build phases

**Phase 0: Spike (1–2 days). Answers the open questions.**
Fetch the site from a test binary and in a plain iframe in the app. Record:
framing headers, login model, how pages are built, what's cacheable, where the
files live. Update this doc with the answers. Pick final design (full proxy vs.
thin cache-only proxy) from the results.

**Phase 1: Tab + live iframe.**
Add the tab, persistent iframe, theme background, external-link handling.
No cache yet. Establishes the baseline load time to beat.

**Phase 2: Caching proxy.**
Custom protocol, HTTP client, disk cache with stale-while-revalidate, offline
fallback screen. Unit tests for cache policy and URL rewriting.

**Phase 3: Native feel.**
Injected shim: theming, link and back handling, pull-to-refresh, loading bar,
scroll restore.

**Phase 4: Files and prewarm.**
Offline PDFs with an "available offline" marker, LRU eviction, cache clear
control, startup prewarm.

**Phase 5: Hardening.**
Login/logout cache isolation, low-storage behaviour, cache versioning, battery
and data checks, real-device pass on a low-end phone.

## Testing

- **Unit (no device):** URL mapping both ways, HTML rewriting, header
  stripping, cache freshness decisions, LRU eviction, cache key isolation per
  login state. Run with the existing `just` test target.
- **Device checks:**
  - Cold open of the tab with no cache vs. warm open (target: warm shows
    content in under 1 s on a mid-range phone; measure and write the numbers
    here).
  - Airplane mode after one visit: previously seen pages and PDFs still open.
  - Tab switch away and back: no reload, scroll position kept.
  - Back button: steps back inside the site, then leaves the tab.
  - Logout then login as another account: no data from the first account.
  - Upload / form submit still works through the proxy.

## Risks

| Risk | Mitigation |
|---|---|
| Site forbids framing or breaks when URLs are rewritten | Phase 0 finds out early; proxy rewriting is designed for it; fallback is navigating the WebView to the proxied origin rather than framing. |
| Login cookies don't survive through a custom scheme (cross-origin cookie rules) | Keep the cookie jar in Rust and attach cookies in the proxy; never expose them to the page. Test early in phase 0. |
| Caching private data or serving one user's page to another | Authenticated and `Set-Cookie` responses are never cached; cache is wiped on logout; per-state keys. |
| Site changes its markup and breaks the injected theme or shim | Keep the shim small and defensive; theme is cosmetic and must degrade to the site's own look. |
| Stale content confuses users | Background revalidate, visible "updated" refresh, pull-to-refresh forces a refetch. |
| Terms and permission | MaterialHub is run by a student team; check with them before shipping a cache that re-serves their content, and keep their attribution visible (for example an "About MaterialHub" link). |
| App size and data use | Cache cap, LRU eviction, prewarm only on Wi-Fi. |
| Custom protocol behaves differently on Android vs desktop | Test on Android from phase 1; use wry's helpers, not hand-built URLs. |

## Open questions

Answer these in phase 0 and write the answers into this doc.

1. What's the exact entry URL, and is the site public or login-gated? If
   gated, which login: its own, Google, or the SASTRA portal?
2. Does it send `X-Frame-Options` / CSP `frame-ancestors`?
3. Is it server-rendered pages, or a single-page app calling a JSON API? (This
   decides how much of it we can cache by URL.)
4. How are material files served: direct links, signed or expiring URLs,
   redirects to Google Drive or similar? (Expiring URLs change the file-cache
   key.)
5. Does it use cookies that depend on `SameSite` or a specific origin?
6. Does it already set useful caching headers or ETags?
7. Do we need the team's go-ahead, and is there an API we should use instead
   of proxying pages?
8. Should the tab show to everyone, or only after portal login like the
   portal tabs? (Updates, Curriculum, Faculty, Calendar and Map are public.)

## Later

- Replace the slowest or ugliest pages (for example the material list and
  search) with native Dioxus components fed from the cached JSON, keeping the
  proxied site for everything else.
- Link with the timetable: show materials for today's courses on the
  home/updates tab.
- Share-to-app: open MaterialHub links from outside the app inside this tab.
