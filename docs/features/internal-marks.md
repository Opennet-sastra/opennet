# Internal marks

Shows each course's continuous internal assessment (CIA) components and the
internal total out of 50. Also shows the end-semester mark needed for each grade,
a "next CIA" planner and a what-if predictor. It tells the user when new marks
appear.

Skeleton: `src/features/internal_marks/` (not yet wired into `main.rs`).

```
internal_marks/
  mod.rs
  model/  marks.rs targets.rs change.rs
  logic/  parse.rs totals.rs end_sem.rs cia_plan.rs what_if.rs lookup.rs changes.rs
  service.rs  state.rs
  ui/     screen.rs course_card.rs breakdown_row.rs grade_targets.rs cia_planner.rs
          what_if.rs empty.rs
```

## Data sources

- `PortalData.marks: Vec<InternalMark>`. Each row has `code`, `description`,
  `component`, `marks`, `max_marks`, with one row per component.
- Per user spec, sastrakit owns background fetching, persistence, retries,
  priority and **change detection**. `service::courses` only parses the cached
  rows. `service::subscribe_changes` wraps sastrakit's change report for marks.
- The app stores only what-if inputs and planner targets, which are local user
  edits (`service::{load_what_if, save_what_if}`).

## Parsing (`logic::parse`)

- **Course key**: normalised code (uppercase, alphanumerics only). Drop rows with
  an empty code, and drop header rows that leak from the portal table (code
  "Sub Code", description "Description", component "Component").
- **Mark cell** → `MarkValue`: a number with stray characters stripped becomes
  `Scored`. "AB"/"A" becomes `Absent`. Blank or "-" becomes `NotEntered`. Never
  turn text into 0, because "not entered" must look different from "scored 0".
- **Max cell**: a positive number, or `None`. A mid-term with no max uses
  `DEFAULT_MID_MAX = 20`.
- **Component kind** (`classify`):
  - Labels with assignment, seminar or quiz → `Assignment`. This check runs
    first, so "CIA assignment" is an assignment.
  - Labels with mid, midterm, cia or test → `MidTerm { n }`, with `n` taken from
    "1st", "2", "II" and similar.
  - Labels with practical or laboratory → `Practical`.
  - Anything else → `Other`. It is shown but not counted.
- **Course kind**: `Lab` if any component is `Practical`, or if the title has
  "laboratory" or "practical" as a whole word. Otherwise `Theory`.
- **Stable component id**: `"<CODE>::<raw label>"`. sastrakit's change report has
  to use the same id.

## Formulas

Notation: `m` = recorded mid-term mark, `M` = recorded max of one mid-term
(usually 20), `P` = mid-term paper mark out of 50, `A` = assignment mark,
`I` = internal total, `E` = end-sem mark out of 100.

1. **Paper → recorded scale** (`totals::scale_paper`): `m = P·M/50`.
2. **Assignment budget** (`totals::assignment_max`): `A_max = max(0, 50 − 2·M)`.
   With M = 20 this gives 10.
3. **Theory internal** (`totals::total`): `I = best two mids + ΣA`.
   - Rank mids by **fraction** `m/max`, not by raw marks.
   - `Absent` counts 0. `NotEntered` is skipped and sets `complete = false`.
   - `I_max = min(Σ max of the counted components, 50)`. Clamp `I` to `I_max` too.
4. **Lab internal**: `I = Σ` scored of `Practical` and `Assignment` components,
   with `I_max = min(Σ max, 50)`.
5. **Displayed internal** (`totals::rounded`): round half up, so 47.5 → 48 and
   47.2 → 47. The math keeps the unrounded value.
6. **Overall %** (`end_sem::overall`): `T = I + E/2`. That is internal out of 50
   plus end-sem out of 100 halved.
7. **End-sem needed for a grade** (`end_sem::target`):
   `E_req = 2·(T_min − I_r)` where `I_r` is the internal rounded half up
   (formula 5). This matches the official internal → end-sem lookup table exactly.
   - `attainable = E_req ≤ 100` and `secured = E_req ≤ 0`.
   - Display value is clamped to 0..=100.
   - Thresholds (official): S 91, A+ 86, A 75, B 66, C 55, D 50; below 50 is F.
   - Shown only for grades with `E_req ≤ 100` ("—" otherwise), as in the official table.
   - Test cases from the official table (internal → S, A+, A, B, C, D):
     0 → –,–,–,–,–,100 · 5 → –,–,–,–,100,90 · 16 → –,–,–,100,78,68 ·
     25 → –,–,100,82,60,50 · 36 → –,100,78,60,38,28 · 41 → 100,90,68,50,28,18 ·
     47 → 88,78,56,38,16,6.
8. **Next CIA needed** (`cia_plan::next_cia`): the target is an integer internal
   `T_I`. Because of formula 5, the unrounded need is `I ≥ T_I − 0.5`.
   - **0 mids written**: assume the next two papers are equal:
     `x = (T_I − 0.5 − A)/2`.
   - **1 written** (`m₁`): `x = T_I − 0.5 − m₁ − A`.
   - **2 written** (`m₁ ≥ m₂`): `x = T_I − 0.5 − m₁ − A`. If `x ≤ m₂`, the answer
     is `Achieved`.
   - **3 written**: `Achieved` if `round(I) ≥ T_I`, else `NoneLeft`.
   - Convert to the paper scale: `P = ⌈x·50/M⌉`. If `P ≤ 0` → `Achieved`. If
     `P > 50` → `Unreachable`. Otherwise `Need { paper: P }`.
   - `A` is the portal assignment mark, or the user's input clamped to
     `A_max` when the portal has none.
9. **What-if prediction** (`what_if::predict`): convert each missing paper input
   `Pᵢ` (clamped to 0..=50) to `mᵢ = Pᵢ·M/50`. Combine with the entered mids and
   apply formula 3. Entered marks are never replaced. The predicted `I` feeds
   formula 7.
10. **Lookup for CGPA** (`lookup::by_code`): code → `round(I)`, only when
    `I_max == 50`. Duplicate codes are kept only if they round to the same
    value.

## "New marks" notification (hook design)

Per user spec: when new marks appear, tell the user with a toast.

1. sastrakit compares each sync with its stored copy and reports changed marks
   components (Added or Updated) by stable id. It never reports the first-ever
   sync, because that sync is the baseline.
2. `service::subscribe_changes(cb)` maps that report into `Vec<MarksChange>` and
   returns a `ChangeSubscription` that unsubscribes on drop.
3. `state::use_new_marks_toasts()` is mounted **once at app level**, under the
   shell's context providers, so a toast fires whichever tab is open. It calls
   `logic::changes::toast_message` and then
   `crate::ui::layout::use_toast().show(msg, Tone::Info)`. It also adds course
   codes to a shared `unseen: Signal<HashSet<String>>`, provided through context.
4. `CourseCard` shows a "New" `Badge` for codes in `unseen`. The marks screen
   calls `state::mark_seen` on mount.
5. Copy: "New marks: Mid-term 2 in Data Structures" for one change, "New marks
   in Data Structures" for several in one course, "New marks in 3 courses" for
   more than one course. One toast per sync, never one per component.
6. Local OS notifications while the app is backgrounded fall under the platform
   notifications need (requirement #21). The same `MarksChange` list feeds them.

The shell file is not changed by this skeleton. Wiring
`use_new_marks_toasts()` into the root or shell is a follow-up.

## Edge cases

- Start of semester: there are no rows, so show `MarksEmpty`. A failed sync with no
  cache shows different copy (needs a per-source status).
- A course with only an assignment so far shows the total out of its partial max,
  with `complete = false`.
- An absent mid-term counts as 0 and stays visible as "Absent".
- More than 3 mid-term rows (retest): best two still applies. The planner counts
  the written ones and caps at `MIDS_PER_COURSE`.
- A non-standard max (mid max ≠ 20, total max < 50) is supported throughout via
  `M` and `I_max`. Don't hard-code "/50" in display.
- Labs: hide the CIA planner and what-if. Show end-sem targets only when `I_max == 50`.

## UI

- `InternalMarksScreen`: `Screen { on_refresh }` with one `CourseCard` per course.
- `CourseCard`: rounded internal ("38 / 50"), one `BreakdownRow` per component,
  and a "New" badge. Tapping it expands the card to show `GradeTargets`,
  `CiaPlanner` (theory courses with fewer than 3 mids) and `WhatIfSection`
  (theory courses with something missing).
- Inputs use `Stepper` / `TextField`. The result lines use `Badge` with `Tone`.
  No hard-coded colours.

## Needs from sastrakit

1. Stable ids for marks components (`code` plus raw component label). This
   firms up requirement #18.
2. A change report per source: added/updated components after each sync, the
   first sync treated as the baseline, and a subscription API the app can hold
   and drop. This is requirement #9; it needs to exist as a callback or stream
   for `service::subscribe_changes`.
3. Raw mark cells kept as text. Don't coerce "AB" or blank to 0 in the scraper.
4. Per-source status (fresh / stale / failed, requirement #8) for the empty-state copy.
5. A "sync marks now" call for pull-to-refresh that respects sastrakit's priority queue.

## Decisions (per user spec)

- No separate end-sem minimum: pass = aggregate ≥ 50 (internal 47 needs only 6/100 for D).
- No E grade; below 50 is F (0 points).
- Best-two mid-terms are ranked by fraction of max (equivalent to raw when maxima match).

## Pitfalls — do not replicate

- Choosing the best two mid-terms by **raw** score when their maxima can differ.
- Capping the **max** at 50 while leaving the **scored** total uncapped.
- Turning every unparsable cell ("AB", blank) into 0. An absent or not-yet-entered
  component then looks like a real zero.
- Using the **first** mid-term's max for every mid-term and every conversion.
- In the what-if predictor, treating a mid scored 0 as "missing" while still
  keeping it in the existing list. The same component then counts twice.
- Lab detection by the bare substring "lab". It also matches unrelated words in
  course titles.
- An end-sem target that rounds *to nearest*. It can be half a mark short. Use
  the ceiling.
- Treating an empty response as session expiry. That is sastrakit's call to
  make, with typed errors.
- Picking between two calculators with a server-side feature flag. Ship one
  correct planner.
- Parsing the planner's result back out of its own display string with a regex.
  Return a typed `NextCia`.
- Two different threshold tables in two components that can drift apart. Keep
  one `THRESHOLDS` constant.
