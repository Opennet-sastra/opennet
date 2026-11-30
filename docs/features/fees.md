# Fees

## Purpose

Show what the student owes, by when, and what they have already paid. When
fee data changes in the background, tell the user with a toast on screen.
Per user spec, this is a very important feature, and handling new data
correctly matters most.

Per user spec, sastrakit does all background fetching, persistence and
fetch priority. The fees feature only reads sastrakit's cached snapshot,
subscribes to its update stream, and asks for an on-demand refresh. It never
scrapes, parses portal strings or schedules fetches.

## Behaviour

| # | Behaviour | Notes |
|---|---|---|
| 1 | Balance card: total due, overdue part, amount still being verified ("processing"), next due date | `logic::totals` |
| 2 | "Pay now" opens the official payment portal in the system browser | No in-app webview and no credential injection |
| 3 | Outstanding demands grouped by category (Tuition, Hostel, Mess, Exam, Other), overdue first | Every demand is listed. A processing item never hides its siblings |
| 4 | Per-demand urgency badge: Overdue / Due today / Due soon / Processing | `logic::due_state` |
| 5 | Payment history, newest first, with multi-select category chips and a filtered total | `logic::sort_receipts`, `filter_receipts` |
| 6 | Cache-first: the last snapshot shows instantly and offline; a banner appears when the last refresh failed | `FeeService::cached` |
| 7 | Pull-to-refresh asks sastrakit to refresh fees now | No success toast for a refresh that changed nothing |
| 8 | **Toast on new or changed fee data**, on any screen | See the change-detection and toast spec below |
| 9 | "New" / "Updated" badges on changed rows until the user has seen the screen | `FeeState::unseen` |
| 10 | Home's Fee tile shows the total due in rupees | `FeeDerived::home_fee_due_inr`, `logic::home_fee_due_inr` |

### Due-date rules (`logic.rs`)

- `today` is the IST local date from `service::today_ist()`. Every function takes it as an argument.
- `DueState` for a demand:
  - `Processing` or `Waived` gives `NotPayable`. These are never overdue and never counted in "due".
  - No date gives `NoDate`.
  - `due < today` gives `Overdue { days_late }`.
  - `due == today` gives `DueToday`.
  - `due - today <= DUE_SOON_DAYS` (7) gives `DueSoon`.
  - Anything later gives `Upcoming`.
- Totals are sums in integer paise (`Paise(i64)`, saturating):
  - `due` = Pending demands.
  - `overdue` = the Overdue part of `due`.
  - `processing` = Processing demands.
  - `paid` = all receipts.
  - `next_due` = the earliest dated Pending demand, past or future. An overdue date stays visible and is never skipped in favour of a later one.
- Home tile: `due` in whole rupees, **rounded up**, so ₹0.50 still shows as 1. It returns `None` until a snapshot exists.
- Formatting:
  - Amounts use Indian grouping (`₹1,23,456`). Paise show only when non-zero.
  - Dates look like `15 Dec`, or `15 Dec 2027` when the year differs from the current year.

## Change detection (`diff.rs`, pure)

Input is two snapshots from sastrakit: `FeeUpdate { seq, previous, current }`.

**Identity**

- A demand is identified by `FeeId`. sastrakit builds it from the portal's demand id when one exists.
- When there is no portal id, sastrakit builds it from source + normalised title (trimmed, case-folded, whitespace collapsed) + academic term + occurrence ordinal. The ordinal handles two identical titles.
- The id never contains the amount or due date. Otherwise every revision would look like "new demand + cleared demand".
- A receipt is identified by `ReceiptId`, the portal receipt number.

**What counts as a change**

| Change | Rule |
|---|---|
| `NewDemand` | The id is in `current` but not in `previous` |
| `AmountChanged` | Same id, and `amount` differs in paise |
| `DueDateChanged` | Same id, and the parsed `due` differs. `None` ↔ `Some` counts. Only a different date counts, never different formatting of the same date |
| `StatusChanged` | Same id, and the status differs (e.g. Pending → Processing) |
| `DemandCleared` | The id is in `previous` but missing from `current`, **and** its source is in `current.fresh_sources` |
| `ReceiptAdded` | The receipt id is new, **and** `Receipts` is in `fresh_sources` |

The following are not changes:

- Title or whitespace or case edits (the row updates silently).
- Reordering.
- Anything in a source whose fetch failed, because sastrakit carries the old data forward for it.
- A wipe: a fresh source drops from 1 or more demands to 0 with no new receipt (`diff::looks_like_wipe`). The "cleared" changes for that source are suppressed and not recorded, so nothing toasts until real data confirms it.

`previous == None` (the first-ever fetch) gives **no changes**. That fetch only sets the baseline.

## Toast spec (`notify.rs` pure, `state::run_notifier` drives it)

**Which changes toast**

- These toast: `NewDemand`, `AmountChanged`, `DueDateChanged`, `ReceiptAdded`, and `DemandCleared`.
- `StatusChanged` to `Processing` is silent, because the user just paid.
- When a `ReceiptAdded` and a `DemandCleared` have the same amount and category, `notify::pair_payments` merges them into one "payment" item.

**Never toast**

- On the first-ever load. `NotifyLedger.baselined == false` means record the baseline and stay silent.
- For data restored from cache at launch.
- For a refresh that found nothing new, whether background or pull-to-refresh.
- For a change whose `ChangeKey` is already in the ledger.

**De-duplication**

- `ChangeKey` = kind + id + new value, for example `amt:<id>:<paise>`, `due:<id>:<date>` or `rcpt:<receipt no>`.
- Each key toasts at most once. This holds across restarts and across flapping, where a value changes, reverts and changes back again.
- The ledger keeps the newest 200 keys for 120 days. It is persisted through sastrakit's app-state store.
- sastrakit replays unacknowledged updates after a restart, so a change fetched while the app was closed still toasts once. The app calls `acknowledge(seq)` only after the ledger is saved.

**Batching**

- All toastworthy changes in one update are combined, along with any updates that arrive within `COALESCE_MS` (2 s). They produce **one** toast.

**Wording** (amounts via `format_inr`, dates via `format_date`)

| Change | Message |
|---|---|
| New demand | `New fee: Hostel fee ₹45,000, due 15 Dec` (", due …" omitted when undated) |
| Amount up/down | `Tuition fee changed: ₹52,000 → ₹54,500` |
| Due date | `Mess fee is now due 10 Dec` (or `… no longer has a due date`) |
| Payment | `Payment received: ₹45,000 (receipt 12345)` |
| Cleared without receipt | `Hostel fee cleared` |
| Several | `3 fee updates: 1 new fee, 2 payments received` (counts per kind, new fees first) |

**Tone**

- `Warning` when the batch has a new demand, an amount increase, or an earlier due date.
- `Success` when the batch is only payments or clears.
- `Info` otherwise.

**Tap**

- A single change focuses its item: `FeeFocus::Demand` or `FeeFocus::Receipt`. A batch uses `FeeFocus::Screen`.
- `state::open_focus` sets `focus` and navigates to `Route::Fees`. The screen scrolls to the item and highlights it.
- Changed rows also keep a "New"/"Updated" badge until the user has viewed the screen, so a missed 2.5 s toast loses nothing.

## Data model

All money is `Paise(i64)` and all dates are `FeeDate`. Both are parsed by sastrakit.

The types live in `model.rs`:

- `FeeDemand { id, source, category, title, amount, due, status }`
- `Receipt { id, date, particulars, category, amount }`
- `FeeSnapshot { demands, receipts, fresh_sources, fetched_at_unix }`
- `DemandStatus`: `Pending`, `Processing`, `Waived`. "Overdue" is derived and never stored.

The change and toast types live in `change.rs`: `FeeChange`, `ChangeKey`, `FeeFocus`, `FeeToast`, `NotifyLedger`.

### Needs from sastrakit

These items refine requirements #9 and #17 in `docs/sastrakit-requirements.md`. That file was not edited.

1. **Fee domain types** matching `model.rs`:
   - Amounts parsed to integer paise.
   - Dates parsed to y/m/d (IST).
   - The category assigned (mess split from hostel).
   - Status mapped from the portal's verification flag.
2. **Stable `FeeId`** as defined above, and **`ReceiptId`** = the receipt number. Receipts without a number get a deterministic id (hash of date + amount + particulars).
3. **Typed "no dues" vs failure.**
   - A "no pending fees" page means an empty list.
   - A parse or session failure means an error for that source, never an empty list.
   - Placeholder rows such as "last payment" or "registration" are dropped in the scraper.
4. **Per-source freshness.** `fresh_sources` lists the sources fetched successfully this round. Failed sources carry their previous data forward.
5. **Persistence and fetch priority** for the fees source. A cached snapshot is available synchronously at launch.
6. **Update stream** `FeeUpdate { seq, previous, current }` emitted after each stored snapshot that differs by content hash. It needs:
   - Durable unacknowledged updates that are replayed after a restart.
   - `acknowledge(seq)`.
   - `request_refresh()` for pull-to-refresh.
   - `last_error()`.
7. **Small app-state key/value store** for `NotifyLedger`.
8. Optional: local notifications (#21) to announce fee changes while the app is in the background, reusing `notify` wording.

### Needs from the app shell

- A `Route::Fees {}` variant at `/fees` mapping to `FeesScreen`. Home's `HomeTarget::Fee` and the toast tap both need it.
- A toast tap action, e.g. `ToastHandle::show_with_action(msg, tone, on_tap)`. The current `ToastHandle::show` takes only a message and a tone. Until the action exists, the notifier uses `show`, and the "New"/"Updated" badges and `focus` still guide the user.
- Call `use_fees_provider()` once in the root provider stack, so the notifier runs on every screen.
- `use_toast` is reached as `crate::ui::layout::use_toast`. It is not re-exported at `crate::ui`.

## UI tree

```
FeesScreen
└─ Screen
   ├─ TopBar("Fees", back)
   └─ PullRefresh
      ├─ FeeBanners       Banner × n (not supported / session / stale / processing)
      ├─ BalanceCard      Card: due total, Badge overdue, Badge processing, next due, Button "Pay now"
      ├─ DueList          Section + SectionHeader per category → Card → DemandRow (ListRow + Badge)
      ├─ ReceiptFilter    Chip × categories
      └─ ReceiptList      Section "Payments" → Card → ReceiptRow | EmptyState
```

## States

| State | UI |
|---|---|
| `Loading` (no cache) | Skeleton balance card + 3 skeleton rows |
| `Ready { refreshing: false }` | Content |
| `Ready { refreshing: true }` | Content + PullRefresh spinner |
| `Ready` + `stale_error` | Content + Warning banner "Showing data from <time>" |
| `Failed(err)` with no cache | EmptyState with the error text + Retry |
| `Failed(NotSupportedYet)` | EmptyState "Fees are coming soon" |
| No demands | BalanceCard shows "No dues" (Success); receipts are still listed |
| Any Processing demand | Info banner "Payment being verified"; the other demands are still shown |

## Skeleton file map

```
src/features/fees/
├─ mod.rs          module wiring + layering note
├─ model.rs        Paise, FeeDate, FeeSource, FeeCategory, FeeId, ReceiptId, DemandStatus, FeeDemand, Receipt, FeeSnapshot
├─ change.rs       FeeChange, ChangeKey, FeeFocus, FeeToast, NotifyLedger
├─ diff.rs         pure: diff_snapshots, diff_demand, added/cleared demands, added_receipts, looks_like_wipe
├─ notify.rs       pure: change_key, is_toastworthy, unseen, pair_payments, plan_toast, messages, tone_for, record, mark_baseline
├─ logic.rs        pure: DueState, FeeTotals, due_state, totals, group/sort/filter, format_inr, format_date, due_label, home_fee_due_inr
├─ service.rs      FeeService (cached, next_update, acknowledge, request_refresh, last_error, ledger load/save), FeeError, FeeUpdate, open_payment_portal, today_ist
├─ state.rs        FeeState, FeeDerived, LoadState, use_fees_provider, use_fees, run_notifier, open_focus, mark_viewed, refresh
└─ ui/
   ├─ mod.rs  screen.rs  balance_card.rs  banners.rs
   ├─ due_list.rs  demand_row.rs
   └─ receipt_filter.rs  receipt_list.rs  receipt_row.rs
```

Tests to write first, all pure:

- `diff`:
  - First load gives no changes.
  - A failed source gives no "cleared".
  - An amount edit gives exactly one `AmountChanged`.
  - A re-formatted date gives nothing.
  - The wipe guard works.
- `notify`:
  - The same key is never toasted twice.
  - A batch produces one toast.
  - A payment pair produces one message.
  - Nothing toasts before the baseline exists.
- `logic`:
  - Due-soon boundary at 7 days.
  - Overdue vs processing.
  - Round-up on the home tile.
  - Indian grouping.

## Pitfalls — do not replicate

1. **Background changes are never surfaced.** Background refreshes are silent, the success toast is commented out, and there is no change detection, so a new fee demand goes unnoticed. That is the core reason for this design.
2. **Money as float strings.** Amounts are strings, stripped of currency symbols with regexes that differ from file to file, then `parseFloat`-summed. Here, money is integer paise, parsed once in sastrakit.
3. **Many date parsers.** At least four ad-hoc parsers exist (dd-mm-yyyy, yyyy-mm-dd, dd-MMM-yyyy). Unparseable dates silently become the epoch and sort wrong. The "closest due date" uses a `+1e12` penalty hack and falls back to the first raw string.
4. **Placeholder rows filtered in the UI.** "No pending fees", "Last payment" and "Registration" rows are removed by a regex list copied into two places. The scraper should return typed empty results.
5. **Scraper bugs patched in the UI.** The payment-history columns are swapped when the "date" field doesn't look like a date.
6. **One verification flag hides everything.** Any row marked "verification in progress" hides the whole category's amounts and due dates, including unrelated dues.
7. **Category collapsed to one card.** The card uses the *first* due date found, not the earliest. Labels such as "Mess Fee" are inferred by regex over titles.
8. **Hard-coded per-user hacks.** One specific registration number is substituted for another in the pay flow. The registration number is derived from an email prefix. Credentials are injected into a payment webview with JS, and URL-substring allow and block lists guard it.
9. **The app pushes the full fee list to a backend on every refresh,** and the server infers "paid" from a fee disappearing. A failed or partial scrape can therefore mark fees paid. Here, "cleared" is only inferred for fresh sources, and the wipe guard applies.
10. **Duplicated cache-loading code paths** (mount and portal trigger). There are three separate loading/error triples, and an error message reads a stale closure value. Loading flags are only set for foreground loads.
11. **Dead categories.** "Chennai" and "SRC" categories are always `null`.
12. **Layout logic in the screen.** A luminance calculation picks the button text colour in screen code. Use theme tokens instead.
13. **Weak list keys and filters.** Receipt list keys use `receiptNo-index`, and category filters guess from particulars keywords. Use `ReceiptId`, and a category assigned in sastrakit.
