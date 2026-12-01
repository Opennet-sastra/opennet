# CGPA

Shows the student's semester GPAs (SGPA) and cumulative GPA (CGPA) from portal
results, a grade distribution, a calculator for the running semester, and a
target planner ("what SGPA do I need next semester to reach CGPA X?").

Skeleton: `src/features/cgpa/` (not yet wired into `main.rs`).

```
cgpa/
  mod.rs
  model/   grade.rs record.rs planner.rs calculator.rs
  logic/   grade.rs attempts.rs gpa.rs planner.rs combinations.rs distribution.rs calculator.rs
  service.rs  state.rs
  ui/      screen.rs hero.rs sgpa_trend.rs semester_timeline.rs semester_sheet.rs
           grade_distribution.rs arrears_notice.rs calculator.rs calculator_row.rs
           planner.rs combination_table.rs
```

## Data sources

All portal data comes from sastrakit. Per user spec, sastrakit does the
background fetching, persistence, retries and fetch priority. `service.rs` only
reads the cached `PortalData`, and `state.rs` derives everything from the
app-wide `ReadSignal<PortalData>`. When a sync updates grades, the screen and the
Home tile re-render on their own.

| Need | sastrakit field |
|---|---|
| Per-course results | `PortalData.grades: Vec<GradeRecord>` (`semester`, `month_year`, `code`, `description`, `cia`, `credits`, `grade`) |
| Published SGPA / CGPA | `PortalData.gpa: Option<GpaSummary>` (`cgpa`, `sgpa_list: Vec<(u32, String)>`) |
| Current-semester courses and credits (calculator prefill) | `PortalData.course_history: Vec<CourseHistoryItem>` matched by normalised code, plus `profile.semester` |
| Internal mark hint per course | `internal_marks::logic::lookup::by_code` |

The app stores only the calculator draft: its rows, expected grades and planner
inputs. That is a local user edit (`service::{load_draft, save_draft}`).

## Grade scale

Official scale (aggregate = internal /50 + end-sem /100 halved):

| Aggregate | ≥ 91 | 86–90 | 75–85 | 66–74 | 55–65 | 50–54 | < 50 | absent | other |
|---|---|---|---|---|---|---|---|---|---|
| Grade | S | A+ | A | B | C | D | F | Ab | — |
| Points | 10 | 9 | 8 | 7 | 6 | 5 | **0** | **0** | not GPA-bearing |
| Result | Outstanding | Excellent | Very good | Good | Satisfactory | Pass | Fail (arrear) | arrear | n/a |

- Per user spec: **F = 0 and Ab = 0 points** (the printed regulation lists F as 2;
  the app follows the user's ruling). There is **no E grade**.
- Pass = aggregate ≥ 50. No separate end-sem minimum.

- Parse case-insensitively and trim (`logic::grade::parse_grade`). "Ab"/"AB" is `Absent`.
- Unrecognised text ("W", "RA", blank) becomes `Grade::Other(text)`. It is left out
  of every GPA sum and listed in `ArrearsNotice`, so it is never dropped silently.

## Formulas

Notation: `c` = course credits, `gp` = grade points, `C` = credit total, `G` = GPA.

1. **Counted attempt per course** (`logic::attempts::latest_per_course`): group by
   normalised code (uppercase, alphanumerics only). The attempt with the latest
   exam month (`month_year` parsed into `ExamMonth`) counts. On a tie, the best
   grade counts. A cleared arrear therefore replaces its F/Ab attempt. If the
   month can't be parsed, fall back to row order and treat later rows as newer.
2. **Weighted GPA** (`logic::gpa::weighted_gpa`):
   `G = Σ(cᵢ·gpᵢ) / Σcᵢ` over counted attempts with `c > 0` and a GPA-bearing grade.
   F/Ab count with `gp = 0`. Returns `None` when `Σc = 0`.
3. **SGPA(s)** = weighted GPA over the counted attempts whose `semester == s`.
4. **CGPA** = weighted GPA over the counted attempts of all semesters. This equals
   the credit-weighted mean of SGPAs, `Σ(SGPAₛ·Cₛ)/ΣCₛ`, where `Cₛ` is the GPA-bearing
   credits of semester `s`.
5. **Credits earned** = Σc over counted attempts that passed. This is the planner's
   `C_now`.
6. **Projected CGPA** (`logic::planner::projected_cgpa`):
   `G' = (G_now·C_now + SGPA_next·C_next) / (C_now + C_next)`.
7. **Required SGPA** (`logic::planner::required_sgpa`):
   `R = (T·(C_now + C_next) − G_now·C_now) / C_next`.
   - `R ≤ 0`: `AlreadySecured`.
   - `0 < R ≤ 10`: `Need(R)`.
   - `R > 10`: `Unreachable { best_possible = projected(G_now, C_now, 10, C_next) }`.
   - Reject `C_next == 0` and `T` outside 0..=10 as invalid input.
8. **Replace one semester** (`cgpa_replacing`): `Σ_{s≠k}(SGPAₛ·Cₛ) + SGPA'·C'`,
   divided by `Σ_{s≠k}Cₛ + C'`.
9. **Best reachable** = projected CGPA with SGPA 10 over the remaining credits.
10. **Calculator SGPA** (`logic::calculator::evaluate`): formula 2 over the included
    rows, then formula 6 with `(G_now, C_now)` from the snapshot. With no history,
    projected = SGPA. Missing credits are reported before missing grades, and both
    name the affected rows.
11. **Grade combinations** (`logic::combinations`): the input is the next
    semester's credit multiset, e.g. `[4,4,3,3,2]`, and the target `R`.
    `targetPoints = R·Σc`. For each strategy (Balanced, HeavyFirst, LightFirst):
    order the courses, then go through them greedily. For each course, take the
    smallest grade with `gp ≥ remainingPoints/remainingCredits`. Then tighten:
    downgrade any course whose point loss keeps the total `≥ targetPoints`, and
    repeat until nothing changes. Discard a result below target. Deduplicate,
    sort by closeness to target, and keep at most 3. Group the rows by
    (credits, grade). If all-S misses the target, return nothing; the UI shows
    "Unreachable".
12. **Grade distribution** (`logic::distribution`): count the counted attempts per
    grade in `GRADE_ORDER` (S, A+, A, B, C, D, F, Ab), overall and per semester.
    `max_count ≥ 1` for bar scaling.

Rounding: compute in `f32` and round only for display. The hero shows 4 dp
(matching the portal's precision). Everything else shows 2 dp. Never feed a
rounded string back into the math.

## Headline CGPA and SGPA choice

- If the portal's `GpaSummary.cgpa` parses (`parse_gpa`, 0..=10), use it with
  `CgpaSource::Portal`. Otherwise use computed formula 4 with
  `CgpaSource::Computed`, and the hero shows a small "computed" badge.
- Per semester: use the portal SGPA from `sgpa_list` when present, else the
  computed one (`SemesterResult::sgpa`).
- `service::home_tile_cgpa` returns the same value for the Home stat tile:
  `None` before the first grades sync, and masking stays Home's job
  (`HomePrefs.show_gpa`).

## Edge cases

- **Non-credit courses** (`credits == 0`) appear in lists but never in GPA or credit sums.
- **Arrears**: if a course's counted attempt is F/Ab, it adds credits to the
  semester's GPA-bearing credits with 0 points, adds nothing to credits earned,
  and is listed in `open_arrears`.
- **Re-attempts**: earlier attempts stay visible in the semester sheet, marked
  "re-attempt". Only the counted attempt feeds the math. The course belongs to its
  original `semester`, not the exam session where it was cleared.
- **Duplicate rows** (same code, month and grade) are removed before resolving attempts.
- **Missing credits** in the calculator: the row's credit field becomes editable
  and the result is blocked until the user fills it in.
- **Electives/minors**: there's no code-pattern heuristic. Every registered
  course is a row with an `included` switch. If sastrakit later exposes a course
  category, use it to set the default.
- **Empty states**: no grades yet (first semester) shows an `EmptyState`, and the
  calculator still works with no history. A planner with `C_now == 0` treats
  CGPA as SGPA.

## UI

Tabs (`Tabs`, Pill): **Overview** | **Calculator**.

- Overview:
  - `CgpaHero`: CGPA, credits earned, courses cleared.
  - `ArrearsNotice` (only when non-empty).
  - `SgpaTrend` chart.
  - `SemesterTimeline` (tap a row to open `SemesterSheet`).
  - `GradeDistributionChart`.
- Calculator:
  - `SgpaCalculator` with `CalculatorRow`s (grade `Chip`s, credits `TextField`,
    include `Switch`, internal-mark hint).
  - `TargetPlanner` with a Project/Required toggle. Next-semester credits are
    prefilled from the calculator's included credits.
  - `CombinationTable`.
- Pull-to-refresh: `Screen { on_refresh }` calls `state::refresh()`, which asks
  sastrakit to sync grades now.
- Use only `crate::ui` primitives and theme tokens. Grade colours come from
  `Tone` (S/A+ Success, A/B Primary, C/D Warning, F/Ab Danger), not hex values.

## Needs from sastrakit

1. `CourseHistoryItem` has to cover the **current** semester with credits, keyed
   by code, so the calculator never needs a separate credits source or
   name-based matching.
2. An optional course category (core / elective / minor / open elective / audit)
   to default the calculator's `included` switch.
3. Tell apart a published "no grades yet" from a failed sync (per-source status,
   requirement #8) so the empty state can say which it is.
4. Document the `month_year` format and whether `semester` on a re-attempt row
   is the original semester. The attempt resolution depends on both.
5. Per user spec F/Ab count as 0 points until cleared; add a test checking the
   computed fallback against real portal CGPA values.

## Decisions (per user spec)

- F and Ab count with 0 points (and their credits) in SGPA/CGPA until the course
  is cleared; a cleared attempt replaces them (formula 1).
- No E grade exists. Pass needs aggregate ≥ 50; there is no separate end-sem minimum.

## Pitfalls — do not replicate

- Computing the fallback CGPA and the planner's "current credits" from **all rows'
  credits**. That counts failed attempts *and* their re-attempts twice and
  inflates `C_now`. Use counted attempts and credits earned.
- Using the portal SGPA list for the CGPA weights while taking the credits from a
  different set of rows. The two get out of step when a semester is missing from
  the list.
- Turning "required SGPA < 0" (target already secured) into the same "not
  achievable" message as "> 10". They mean opposite things.
- Finding current-semester credits by **fuzzy name matching** (substring either
  way, first match wins) against a separate credits list. "Data Structures" then
  matches "Data Structures Lab". Match by code.
- Excluding courses by code pattern (code ending in "M" or starting with "OE").
  This drops real core courses whose codes happen to end in M.
- A grade-distribution order with F before E, and "Ab" left out of the chart
  while it still counts as a failure elsewhere.
- Unknown grades quietly mapped to 0 points. They lower the GPA without the user
  seeing why.
- A separate caching layer, cache keys and a refresh trigger inside the feature,
  plus cache-or-fetch on mount. Per user spec, sastrakit owns all of that.
- A combination search whose upgrade loop always bumps the *first* upgradable
  course and stops after a fixed iteration count. Results depend on input order
  and can miss valid combinations.
- Persisting the calculator with a 500 ms debounce that can write the initial
  empty state over the cache before it has loaded. Load first, then save on change.
