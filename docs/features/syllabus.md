# Course syllabus

Skeleton: `src/features/syllabus/`. Main focus: **offline storage**. The UI is
deliberately minimal and will be redesigned.

## Purpose

Per user spec: every course's syllabus document must be **downloaded into the
app and work fully offline**. That covers the hostel with no signal, the exam
hall and flight mode. The user opens the list of their courses, taps one and
reads the syllabus. A badge on each row shows whether it is on the device.

Requirements:

- Syllabi for this semester's courses download on their own after the first
  sync. The user doesn't have to open each one.
- A syllabus that has been downloaded once always opens, offline or online,
  and opening it never waits on the network.
- The user can pin any syllabus ("Keep offline") so it is never removed.
- When the portal publishes a newer file, the app picks it up. The old copy
  stays readable until the new one is verified.
- Settings → Data & storage shows how much space syllabi use and lets the user
  clear the cache.

## Source

- **Index.** The portal's course syllabus page lists one row for each
  registered course: a course title (HTML-escaped, so `&amp;` appears) and an
  attachment link of the form `../attachment/<id>`. A row can have an empty
  link or a bare `../attachment/`, which means no file was uploaded. The
  reference build did **not** get a course code from this page. sastrakit
  should check whether the page has one and expose it if so (see S1).
- **File.** A **PDF** at `<portal base>/attachment/<id>`. The reference did
  not send a session for this request. Verify that. Until then, assume it
  needs the authenticated portal client (S2).
- **Format.** Opaque PDFs only, so the app gets no structured units or topics.
  Per course for the current semester. The page gives no regulation or
  semester metadata.
- **Versioning.** The portal gives no per-file version. The reference used a
  single version string for the whole response, so one change marked every
  file as outdated. Here the remote revision (`RemoteRev`) is made of the
  attachment id plus the HTTP `ETag`, `Last-Modified` and `Content-Length`
  when the server sends them. The **content hash** of the downloaded bytes
  decides whether the file really changed.
- **Supabase.** Not used. The calendar's Supabase pattern
  (`academic-calendar.md`) is only a fallback for later, for example a storage
  bucket keyed by course code for past-semester syllabi the portal no longer
  lists. Don't build it now.
- **Current courses** come from the timetable's `Course { code, name }`
  (`timetable::model::Course`). The attendance course list is the fallback.
  The Theory/Lab badge reuses `internal_marks::model::CourseKind`, keyed by
  code, and is left out when unknown.

Matching (`logic/matching.rs`) works in this order:

1. Match by course code when the index has one.
2. Otherwise match by normalised title: decode entities, collapse whitespace,
   upper-case.
3. Index rows that match no current course are still listed after the user's
   courses.

`SyllabusKey` is the upper-cased code, or `title:<normalised>` when there is
no code.

## Storage design

### Where files live

| Platform | Root | Why |
|---|---|---|
| Android | `Context.getFilesDir()/syllabus/` | App-private and persistent. **Not** `getCacheDir()`: the OS purges that under storage pressure, which silently breaks offline. Removed on uninstall and on "Clear storage". |
| Desktop | `<dirs::data_local_dir()>/opennet/syllabus/` | Per-user app data. Not a temp dir. |

```
syllabus/
  index.json            Manifest { schema, entries: key → ManifestEntry }
  policy.json           StoragePolicy { auto_download, cache_budget_bytes }
  blobs/<sha256>.pdf    content-addressed, immutable once renamed in
  tmp/<n>.part          in-flight downloads; wiped on every open
```

`ManifestEntry` holds: `key`, `title`, `course_code`, `rev` (attachment id,
etag, last-modified, size), `hash`, `size`, `downloaded_at`, `last_opened_at`
and `retention`.

Why the blobs are content-addressed:

- The file name is the integrity check.
- Identical PDFs (for example a theory course and its lab sharing one
  document) are stored once.
- An update never overwrites a file that something might be reading.

### Download, verify, commit (atomic)

1. Create `tmp/<unique>.part` on the same filesystem as `blobs/`, so the
   rename below is atomic.
2. Stream the body. Hash it with SHA-256 as the bytes arrive. Abort past
   `MAX_PDF_BYTES` (25 MB).
3. Verify:
   - The HTTP status is 2xx.
   - The first bytes are `%PDF-`. This rejects the portal's HTML login or
     error pages, which come back with status 200.
   - The length equals `Content-Length` when the server sent one.
4. `fsync` the file, then rename it to `blobs/<hash>.pdf`. If that blob
   already exists, drop the temp file.
5. Update the manifest entry. Write `index.json.tmp`, `fsync` it, then rename
   it over `index.json`.
6. Only now delete the **previous** blob, and only if no other entry
   references it.

If the app crashes at any step, the old file and manifest are left intact.
At worst an orphan blob or `.part` file is left behind, and the next open
cleans it up.

### Reconcile on open (`SyllabusStore::open`)

- Load the manifest. If it is missing, unreadable or has a newer schema, start
  from an empty manifest. The blobs then become orphans and can be downloaded
  again.
- Drop entries whose blob is missing or whose size differs from the manifest.
- Delete orphan blobs (`logic::integrity::orphans`) and everything under
  `tmp/`.
- A full re-hash is too slow at startup. It runs when a file is opened
  (`local_path(verify = true)`). A mismatch drops the entry, and the service
  then downloads the file again if online.

## Policies

Each stored file has a **retention class**, `Retention`:

| Class | How it gets there | Evicted by budget? |
|---|---|---|
| `Current` | Auto-downloaded because the course is in this semester's course list | Never, while the course is current |
| `Pinned` | User turned on "Keep offline" | Never |
| `Cached` | Opened on demand, or a past course after semester rollover | Yes, LRU by `last_opened_at`, falling back to `downloaded_at` |

- **Auto-download** (`logic::policy::plan_auto_downloads`). After each index
  refresh, fetch current courses whose file is missing or whose `RemoteRev`
  differs from the stored one.
  - `AutoDownload` is `Off`, `UnmeteredOnly` or `Any`. The default is `Any`:
    the PDFs are small (often under 1 MB) and being available offline is the
    point of the feature.
  - Nothing runs while offline.
  - Downloads run one at a time, at the lowest sync priority, after
    attendance and the other portal sources.
- **On demand.** Opening a course that isn't stored downloads it as `Cached`
  when online. Offline, the app shows "Not downloaded yet".
- **Semester rollover** (`reclassify`):
  - `Current` entries that are no longer current become `Cached`.
  - Stored entries for newly current courses become `Current`.
  - `Pinned` entries are untouched.
- **Eviction** (`plan_eviction`). After every commit and policy change, trim
  `Cached` until it fits `cache_budget_bytes`. The default is 50 MB. The
  picker offers 25, 50, 100 and 250 MB, or no limit. The file being viewed is
  protected.
- **Update detection** (`needs_update`):
  - For `Current` and `Pinned` entries the update downloads in the
    background.
  - For `Cached` entries it downloads on the next online open.
  - If the new hash equals the old one, only the stored `rev` is updated.
  - When an update fails, the old copy opens with an "Older copy" banner
    (`OpenTarget.outdated`).
- **Settings → Data & storage** (`SyllabusStorageSection`) shows:
  - "Kept offline" with its size.
  - "Cache" with its size and a clear action. Clearing removes `Cached`
    files only.
  - The auto-download picker and the cache limit picker.
  - "Remove all downloaded syllabi" (destructive, with a confirmation).
- **Logout** wipes the whole `syllabus/` directory. That is part of the
  one-call wipe in sastrakit item #5.
- **Open-first rule.** `open()` always serves the local file first. It never
  fetches the index just to open a file that is already stored.

## Rendering choice

The options:

| Option | Android | Desktop | Verdict |
|---|---|---|---|
| Point the WebView at the file (`<iframe>`/`<embed>`) | Android System WebView has **no** PDF viewer, so this fails | WebView2 and WKWebView render it; WebKitGTK does not | ✗ inconsistent |
| System viewer intent (`ACTION_VIEW` + `FileProvider`) | Works when a PDF app is installed; leaves the app; needs JNI and manifest setup | `open` crate | Secondary action only |
| Android `PdfRenderer` → PNG pages | Native and offline, but no text selection or search, and heavy JNI | n/a | ✗ |
| **Bundled pdf.js** in the WebView | Works | Works on every backend | **✓ recommended** |

**Recommendation: bundle pdf.js** (Mozilla, Apache-2.0). Use the *legacy*
build so older Android WebViews work, and ship the worker as a local asset.

- The same code path runs on every platform, fully offline, with zoom, text
  selection and find.
- The cost is about 2–3 MB of assets. Check that against the APK budget.
- Serve the stored blob to the page with a Dioxus local asset handler, for
  example `use_asset_handler("syllabus-pdf", …)`, which reads
  `blobs/<hash>.pdf` and streams it. pdf.js loads that URL.
- Verify the handler API and its path format on Dioxus 0.7.10. The mobile
  crate re-exports the desktop one. The fallback is to send the bytes to
  pdf.js through `document::eval` as base64. That is fine for files under
  about 5 MB.
- "Open with…" goes through the platform service (S8) for users who prefer
  their own reader.

## Ownership: app vs sastrakit

User rule: sastrakit owns background work, scraping, persistence and fetch
ordering. **Recommendation:**

- sastrakit owns the syllabus index, authenticated downloads, the
  file/blob store with its manifest, and the background download/update
  stage.
- The app owns the policy *settings* it passes in, the pure logic, the state
  and the UI.

Until sastrakit ships S3, `src/features/syllabus/storage/` is an **interim**
in-app implementation. Its API mirrors the request below, so the switch only
touches `service.rs`. `logic/` is pure and can move into sastrakit unchanged.

### Needs from sastrakit

Add these to `docs/sastrakit-requirements.md` when it is next edited.

| # | Need |
|---|---|
| S1 | Syllabus index scraper: one row per registered course with course code (if present on the page), entity-decoded title and attachment id. Empty or bare `../attachment/` links come back as "no file", not as rows with a broken URL. Typed errors (shares #1). |
| S2 | Authenticated **binary streaming download**: chunks, status, `Content-Type`, `Content-Length`, `ETag`/`Last-Modified`, a size cap, and silent re-login on session expiry. Also a conditional/HEAD request for cheap update checks. |
| S3 | **Document store** in the app data dir. Content-addressed blobs, a manifest, atomic commit, integrity verification, usage per retention class, eviction under a budget, clear-cached and wipe. Included in the logout wipe (#5). Uses `filesDir` on Android. |
| S4 | **Sync stage "syllabus files"**, run after the index and timetable refresh at the lowest priority: reclassify, auto-download, update, evict. Each file fails on its own and never blocks other sources (#7). It takes `StoragePolicy` and the pinned set from the app. |
| S5 | Network kind signal: offline, metered or unmetered (extends #11). |
| S6 | Change event "syllabus updated for course X" (extends #9) so the app can show a toast or badge. |
| S7 | App data dir resolver: Android `getFilesDir()` via JNI, desktop `data_local_dir`. Also needed by the calendar cache and theme prefs. |
| S8 | Platform: open a file in an external app (Android `FileProvider` + `ACTION_VIEW`, desktop `open`). Sits with #21/#22 in "Platform services". |

## UI tree (minimal)

Route proposal: `Route::Syllabus {}` at `/syllabus` and
`Route::SyllabusViewer { key }` at `/syllabus/:key`. Both are pushed detail
screens under `AppTab::Home` (the home quick-link "Course syllabus").

```
SyllabusScreen
└─ Screen
   ├─ TopBar "Syllabus" (Back)
   └─ AsyncView(phase ← LoadState)
      ├─ loading: Skeleton rows
      ├─ empty:   EmptyState "No syllabus listed"
      └─ Section "This semester"  → CourseRow × n
         Section "Other"          → CourseRow × n (unmatched index rows)

CourseRow  = ListRow { title: name, subtitle: code, leading: Badge Theory/Lab?,
                       trailing: status badge | download button | ProgressRing | Retry }

SyllabusViewerScreen
└─ Screen
   ├─ TopBar title + actions [Keep offline (Switch/Icon), Open with…]
   ├─ Banner Warning "Older copy — couldn't fetch the update" (if outdated)
   └─ pdf.js container (loads syllabus-pdf/<key>)

Settings → Data & storage
└─ SyllabusStorageSection: ListRows (Kept offline · Cache [clear] ·
   Auto-download [Sheet picker] · Cache limit [Sheet picker] ·
   Remove all [ConfirmDialog, destructive])
```

## States

| Situation | Shown |
|---|---|
| First launch, nothing stored, index loading | Skeleton |
| Offline, nothing stored, no cached index | `EmptyState` + Retry ("Connect once to download syllabi") |
| Offline with stored files | List from manifest + cached index; stored rows "Offline"; others disabled with "Not downloaded" |
| Index refresh failed, cache present | List + stale Banner (from `AsyncView`) |
| Row downloading | `ProgressRing` (received / total) |
| Download failed | Row Retry. A stored older copy still shows "Offline" (stored wins over failure) |
| Portal lists no file | Row disabled, "Not on portal" |
| Server has newer file | "Update" badge; `Current`/`Pinned` update in background |
| Session expired | Shell's session flow; stored files still open |
| Disk full | Toast "Not enough space", nothing partial kept |

## Skeleton file map

```
src/features/syllabus/
  mod.rs                  layering + re-exports
  model.rs                SyllabusKey, ContentHash, RemoteRev, RemoteSyllabus, Retention,
                          ManifestEntry, Manifest, OfflineStatus, AutoDownload,
                          StoragePolicy, NetworkKind, StorageUsage, SyllabusRow
  logic/
    mod.rs
    matching.rs           normalize_title, key_for, match_courses, kind_for
    policy.rs             plan_auto_downloads, needs_update, reclassify, plan_eviction
    status.rs             Transfers, status_of, usage, format_bytes
    integrity.rs          MAX_PDF_BYTES, looks_like_pdf, to_hex/from_hex, orphans
  storage/                (interim; becomes sastrakit S3)
    mod.rs                SyllabusStore: open/reconcile, commit, local_path, touch_opened,
                          set_retention, remove, usage, wipe
    paths.rs              root (filesDir / data_local_dir), manifest_file, policy_file, blob, tmp_dir
    manifest.rs           SCHEMA, load/save, load_policy/save_policy (atomic)
    blobs.rs              PartialBlob (create/write/finish), verify, delete, clear_tmp
  service.rs              SyllabusError, OpenTarget, SyllabusService
                          (index, current_courses, download, sync_offline, open,
                          set_pinned, usage, policy/set_policy, clear_cached, remove_all)
  state.rs                LoadState, SyllabusState, use_syllabus_provider, use_syllabus, actions
  ui/
    mod.rs
    screen.rs             SyllabusScreen
    course_row.rs         CourseRow
    viewer.rs             SyllabusViewerScreen (pdf.js + asset handler)
    storage_section.rs    SyllabusStorageSection (Settings → Data & storage)
```

Not wired: no `mod` line in `main.rs` and no `Route` variants yet.

## Tests to write (logic)

- `normalize_title`: `&amp;`, double spaces and case are handled. `key_for`
  prefers the code.
- `match_courses`: matches by code, falls back to name, keeps unmatched index
  rows, and never matches one row to two courses.
- `plan_auto_downloads`: empty when offline, when `Off`, or when metered with
  `UnmeteredOnly`. Picks missing and outdated files. Skips current ones.
- `plan_eviction`: never touches `Current`, `Pinned` or protected keys.
  Follows LRU order. Returns nothing when under budget.
- `reclassify`: rollover demotes `Current` to `Cached` and leaves `Pinned`
  untouched.
- `status_of`: a stored copy plus a failed download gives `Ready`. A stored
  copy with no index gives `Ready`.
- `looks_like_pdf`: accepts `%PDF-1.7`, rejects `<!DOCTYPE html>` and empty
  input.
- `orphans`: lists exactly the blobs that no manifest entry references.

## Pitfalls — do not replicate

- **Online check gates the cache.** When the device looked online, opening a
  syllabus always fetched the whole index first, even if the file was already
  stored. Flaky networks or captive portals then turned a stored file into an
  error. Open the local file first, always.
- **Old file deleted before the new one downloads.** On a version change the
  previous PDF was deleted, then the download wrote directly to the final
  path. A failed or partial download left no syllabus at all, or a truncated
  file recorded as valid. Use temp → verify → rename → manifest → delete old.
- **No content check.** Whatever the server returned was saved as `.pdf` and
  recorded, including HTML login or error pages. Sniff `%PDF-`, check the
  length and hash the bytes.
- **One version string for every file.** A response-level version was copied
  onto every item, so any change re-downloaded everything, and the file name
  embedded the version. Use a per-file `RemoteRev` plus the content hash.
- **Course title as the primary key.** The id was the raw description,
  HTML entities included. Keys silently changed if the portal fixed a typo or
  escaping. Prefer the course code, and normalise titles.
- **Theory/Lab guessed from words in the title** (`"LABORATORY"`, `" LAB"`).
  Use `CourseKind` from existing course data, or show no badge.
- **Web build "offline" was fake.** On web the viewer just got the remote URL,
  and the blob-caching code was commented out. There is no fallback that
  pretends to be offline: either the file is stored, or the UI says it isn't.
- **A storage interface with dead methods.** A "save" that throws or does
  nothing on one platform and a "get blob" that always returns null on
  another, with the download living in the screen hook. Keep one store API,
  with downloads in the service and later in sastrakit.
- **Downloads only on tap.** Nothing was fetched until the user opened each
  course while online, so "offline" only covered what they happened to open.
  Auto-download current courses.
- **No eviction, no usage, no clear.** Files piled up across semesters, and
  manifest rows could point at missing files. Use retention classes, a
  budget, reconcile on open, and the Settings section.
- **Loose index parsing.** The parser searched the response for *any* array
  when the expected key was missing, and accepted rows with empty or bare
  `../attachment/` links. Parse strictly in sastrakit and return typed "no
  file".
- **PDF viewer loaded with a try/require**, and showed "viewer not available"
  at runtime when the native module was missing. Bundle the viewer as a
  build-time asset.
- **Debug `console.log` of every step in production.** Don't.
