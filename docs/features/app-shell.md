# App shell + design system

Status: shell live. `main.rs` launches `AppRoot`. Done: theme (palettes, tokens, Light/Dark/Auto saved to a file), router + `AppShell`, `TabBar`, `TopBar`, `Screen`, toasts, `OfflineBanner`, `CrashScreen`, `back_nav`, and the primitives Text, Icon, Stack, Grid, Card, Section, SectionHeader, ListRow, Button, Spinner, EmptyState, Banner, Toast, plus `ThemeModePicker`. Every route renders a placeholder from `src/screens.rs` until its feature lands.
Auth redirect is wired (`auth::logic::session_redirect` in `AppShell`); TextField, Sheet and ConfirmDialog are implemented (no focus trap or scroll lock yet). Not yet: Android back wiring, foreground refresh, `PullRefresh`, and the remaining primitives/patterns (still `todo!()`).
Deviation: the TabBar sits in flow under the screen (flex column) instead of `position: fixed`, so content never needs tab-bar bottom padding.

## Purpose

Everything that every feature shares, defined once:

- **Theme**: semantic colour palettes (light and dark), spacing, radius, type and elevation tokens, emitted as CSS custom properties.
- **Primitives**: a small set of themed components (Card, ListRow, Button, Tabs, Sheet, EmptyState, ...) so feature code never writes inline CSS.
- **Layout / shell**: the root provider stack, the route table, the bottom tab bar, the top bar, the `Screen` scaffold, and shell-wide services: refresh registry, toasts, connectivity, Android back.

The old single-page root (`src/app/`) and the inline-styled helpers (`src/ui/legacy.rs`) have been removed; `ui::layout::AppRoot` is the root.

## User-facing behaviour

- Requirement: one bottom tab bar with **Timetable · Attendance · Home (centre, default) · Map · More**. A tab can be hidden for a student whose data does not support it (for example, attendance for a first-year with no records yet). Its screen is still reachable from **More**.
- Tapping the active tab pops that tab back to its root and scrolls to the top.
- Detail screens (Marks, Grades, Exams, Hostel, Courses, Profile, Updates, Curriculum, Faculty, Calendar, Friends, Settings) are pushed on top of the tab bar. They hide the tab bar and show a Back button in the TopBar. The parent tab stays highlighted when the user returns.
- Android back:
  1. Close an open sheet.
  2. Otherwise pop the history.
  3. Otherwise, from a non-Home tab root, go to Home.
  4. On the Home root, the first press shows the "Press back again to exit" toast. A second press within 2 s exits.
- Appearance: exactly three modes, **Light / Dark / Auto** (Auto follows the OS setting live). There are no other themes, accent presets or special editions. The choice is saved and applied before the first paint, so the wrong theme never flashes.
- Offline: a warning banner, "You're offline — showing saved data", appears in normal flow at the top and pushes content down. Screens keep showing cached data.
- Coming back to the foreground re-runs the registered feature refreshers, throttled to once per 30 s.
- A render crash shows "Something went wrong" with a Retry button instead of a white screen.
- No session → redirect to Login. A blank background is shown meanwhile, never a flash of protected content.

## Data needed

| Data | Source |
|---|---|
| Session present (auth gate) | sastrakit `storage::Storage::get_session()` |
| Tab visibility facts (for example, has attendance) | sastrakit `Storage::get_portal_data()` (`PortalData.attendance`) |
| Theme mode preference | **missing from sastrakit**: `Storage` is in-memory only. Use a small file in the app data dir (`ui/theme/prefs.rs`). |
| Online/offline | **missing from sastrakit**: no connectivity API. Services call `report_network(bool)` after each request. No polling. |
| Foreground/background events | Dioxus mobile / platform lifecycle, not sastrakit. |

## UI tree

```
AppRoot
├─ GlobalStyles                      (one <style>: base + theme vars + every primitive's CSS)
└─ ThemeProvider                     (root div data-theme="auto|light|dark")
   └─ ErrorBoundary → CrashScreen
      └─ [contexts: session, RefreshRegistry, ToastHandle, Connectivity]
         └─ Router<Route>
            ├─ Login                 (outside shell)
            ├─ NotFound              (EmptyState + "Go home")
            └─ AppShell (layout)
               ├─ OfflineBanner      (Banner, Warning, only when offline)
               ├─ Outlet<Route>
               │  └─ <Feature>Screen
               │     └─ Screen
               │        ├─ header: TopBar { title, subtitle?, back?, actions? }
               │        └─ body (scroll, pull-to-refresh)
               │           ├─ Section { title, action? }
               │           │  └─ Card → ListRow* / StatTile* / ...
               │           └─ Sheet (when open)
               ├─ TabBar (tab roots only)
               │  └─ TabBarItem × visible tabs
               └─ ToastHost → Toast
```

## States (shell-level conventions every feature follows)

| State | Render |
|---|---|
| First load, layout known | `Skeleton` blocks shaped like the final cards and rows |
| First load, layout unknown / blocking action | `Spinner { centered }` |
| Background refresh with cached data | Keep the content. `TopBar.subtitle` = "Updating…". No spinner over the content. |
| Empty | `EmptyState { tone: Neutral, icon, title, message }` |
| Error, no cache | `EmptyState { tone: Danger, action_label: "Retry" }` |
| Error, cache present | Cached content + `Banner { tone: Warning, "Couldn't refresh" }` |
| Offline | Shell `OfflineBanner`. Features show cached data and do not show errors. |
| Session expired | `Banner { tone: Danger, action_label: "Log in" }` → `Route::Login` |

## Interactions

- Tab press → `AppTab::root()`. Re-pressing the active tab → pop to root and scroll to top.
- TopBar Back → router pop.
- Pull-to-refresh on `Screen { on_refresh }` → usually `use_refresh().refresh(KEY)`.
- `use_toast().show(msg, tone)` for transient confirmations ("Saved", "Up to date").
- Settings renders `ThemeModePicker` (Light · Dark · Auto) → `use_theme().set(mode)`.
- Sheets close on scrim tap, close button, or back, unless `dismissible: false`.
- Requirement: when stored portal credentials stop working (password changed), the shell shows `ConfirmDialog { title: "Credentials changed", confirm_label: "Log out", destructive, dismissible: false }`. Confirming clears the sastrakit session and goes to `Route::Login`.

## Theme tokens

- Colours are semantic roles only: `bg, surface, surface_alt, primary, on_primary, text, text_secondary, text_muted, border, success, warning, danger, info, scrim`. They are emitted as `--c-*` vars.
- Dark is the default palette on `:root`. Light overrides apply under `[data-theme=light]`, and under `@media (prefers-color-scheme: light)` for `[data-theme=auto]`.
- `on_primary` is chosen for contrast when the palette is defined. It is never computed at runtime from luminance.
- Scales (one each, no aliases):
  - `Space`: Xs 4, Sm 8, Md 12, Lg 16, Xl 24, Xxl 32.
  - `Radius`: Sm 6, Md 12, Lg 20, Full.
  - `FontSize`: Xs 11, Sm 13, Md 15, Lg 18, Xl 22, Display 32.
  - `FontWeight`: 400 to 700.
  - `Elevation`: None, Low, High.
- `Tone` (Neutral, Primary, Success, Warning, Danger, Info) is the only colour knob primitives take.
- Safe-area insets come from `env(safe-area-inset-*)` in the base CSS. Inputs are at least 16px to prevent webview zoom on focus.
- Requirement: no theme beyond Light, Dark and Auto. Never patch tokens at runtime.

## Layout spec

All numbers are tokens (`Space::*`, `Radius::*`, `FontSize::*`) or `theme::metrics` constants. Features never use raw px.

Reference scales:
- `Space`: Xs 4 · Sm 8 · Md 12 · Lg 16 · Xl 24 · Xxl 32.
- `Radius`: Sm 6 · Md 12 · Lg 20 · Full.
- `FontSize`: Xs 11 · Sm 13 · Md 15 · Lg 18 · Xl 22 · Display 32.

### Screen anatomy (top → bottom)

| Zone | Size | Notes |
|---|---|---|
| Status bar | `env(safe-area-inset-top)` | Painted with `bg`. The TopBar's top padding absorbs it. |
| OfflineBanner | ~28px, in flow | Only when offline. Pushes everything down. |
| TopBar | `TOP_BAR_H` 56 + top inset | Sticky. `surface` fill when scrolled, `bg` at rest, 1px `border` on scroll. |
| Content | flex 1, scrolls | Horizontal padding `Space::Lg` 16. Top padding `Space::Md` 12. Bottom padding = `TAB_BAR_H` 60 + bottom inset + `Space::Xl` 24 on tab roots, or bottom inset + `Space::Xl` on detail screens. |
| TabBar | `TAB_BAR_H` 60 + bottom inset | Tab roots only. Fixed, `surface`, 1px top `border`. Icon 22 + caption `FontSize::Xs` 11. |

- Max content width: `CONTENT_MAX_W` 640, centred. The TopBar and TabBar stay full-bleed.
- Landscape and side insets: content padding = `max(Space::Lg, env(safe-area-inset-left/right))`.
- Full-bleed screens (map) use `Screen { scroll: false, padded: false }`. Overlays then handle insets themselves.

### Spacing usage rules

| Between | Token |
|---|---|
| Icon ↔ label inside a control; badge ↔ text | `Xs` 4 |
| Lines inside a card (title ↔ subtitle); chip ↔ chip | `Sm` 8 |
| Items in a Stack inside a card; card ↔ card in a list; tiles in a Grid | `Md` 12 |
| Card inner padding; screen gutter; SectionHeader ↔ its body (`Sm` 8 when the header is Label-sized) | `Lg` 16 |
| Section ↔ section | `Xl` 24 |
| Top of an EmptyState block; before footers | `Xxl` 32 |

- Margins never stack. Parents set gaps (Stack/Grid `gap`), and children have no outer margin.
- Odd values (5px, 10px, 14px) are forbidden. If a value seems needed, add a token.

### Grid / stack rules

- Vertical flow is a `Stack` with `gap`. Rows of controls are `Stack { axis: Horizontal, align: Center }`.
- Equal tiles use `Grid`:
  - Stat tiles: 3 columns on phones; 2 when values are long (₹ amounts).
  - Link tiles: `min_col_w` 96 (3–4 columns).
  - Week grid: DataTable compact.
- At most 3 stat tiles per row. At most 2 buttons side by side; with 3 or more actions, use an ActionMenu.
- Horizontal scrolling is allowed only inside Tabs, ChipRow and DataTable. The page never scrolls sideways.

### List density

| Density | Row height | Use |
|---|---|---|
| Comfortable | `ROW_H` 56 | Title + subtitle, leading icon 36 circle. Default for menus and settings. |
| Compact | `ROW_H_COMPACT` 44 | Single line, key/value (`KeyValueList dense`), sheet pickers. |
| Table | `TABLE_ROW_H` 44 / compact 36 | DataTable. Cell padding `Sm` horizontal. |

- Rows in a card have 1px `border` dividers inset by `Lg` (they start at the text, not under the leading icon).
- There is no divider after the last row.

### Card anatomy

- Fill `surface`, radius `Radius::Md` 12, padding `Lg` 16, elevation `None` in dark mode and `Low` in light mode.
- Order inside: SectionHeader-style title row (Heading `Lg` 18 or Label `Xs` 11) → body (`Md` 12 gaps) → optional action row, right-aligned, `Sm` 8 gap, separated by `Md`.
- A pressable card gets a pressed state (`surface_alt`) and a trailing chevron, or is the summary of an `ExpandableCard`. There are no nested pressable areas, except buttons in an expanded detail.
- No cards inside cards. Use a `KeyValueList`/`ListRow` group or `surface_alt` blocks instead.

### Typography hierarchy per level

| Level | Element | Variant |
|---|---|---|
| Screen | TopBar title | `Title` (Xl 22 / bold). Subtitle `Caption` (Sm 13). |
| Section | SectionHeader | `Label` (Xs 11, uppercase, +0.06em tracking, `text_secondary`). `large` → `Heading` (Lg 18 / semibold) for the first section of a hero screen. |
| Card | Card title | `Heading` (Lg 18). Within dense cards: `Body` semibold. |
| Row | ListRow title / subtitle | `Body` (Md 15) / `Caption` (Sm 13). |
| Data | Big numbers | `Display` 32 bold, tabular figures. Table numbers use tabular figures and `ColAlign::End`. |
| Meta | Timestamps, hints | `Caption` muted. |

- Body line-height 1.45. Headings 1.25.
- At most 2 weights per card.
- Text must stay readable at 130% system font scale. Rows grow, and they never clip.

### Sheet / dialog anatomy

- **Bottom sheet**:
  - Radius `Lg` 20 on the top corners; grab handle `SHEET_HANDLE_W` 36×4 with `Sm` top margin.
  - Header: title `Heading` + close button, height 56.
  - Body padding `Lg` and scrolls; max height `SHEET_MAX_VH` 90vh.
  - Optional footer pinned, padding `Lg` + bottom inset, top `border`.
  - Scrim `scrim`. It enters with a 200 ms slide-up and drops to a fade under reduced motion.
- **Dialog (`ConfirmDialog`, `Sheet { placement: Center }`)**:
  - Width `min(100% - 2×Xl, DIALOG_MAX_W 360)`, radius `Lg`, padding `Xl` 24.
  - Title `Heading`, message `Body` `text_secondary`, `Lg` gap.
  - Buttons right-aligned with `Sm` gap, confirm last. They stack full-width when either label is over ~14 chars.
- Only one overlay at a time. Opening a sheet from a sheet replaces it; nothing stacks.

### Toast placement

- Bottom-centre. Bottom = `TAB_BAR_H` + bottom inset + `TOAST_OFFSET` 12 on tab roots; bottom inset + `Lg` on detail screens.
- Max width 90% / 420px, radius `Full`, padding `Sm`×`Lg`.
- One at a time, 2.5 s, tap to dismiss. Never covers a Fab: it shifts up by `FAB_SIZE` + `Md` when a Fab is mounted.

### Loading / empty / error placement

- Use `AsyncView` per data source, not per screen, so one failed source does not blank the whole screen.
- **Loading**: Skeletons occupy the exact slots of the final content (same card sizes). A centred `Spinner` is reserved for blocking actions (login, captcha) and appears in the middle of the content area, never over the TopBar.
- **Empty / error (screen-level)**: `EmptyState` vertically centred in the remaining content area with `Xxl` top padding, max width 320, and an action button below at `Lg`.
- **Empty / error (card-level)**: compact EmptyState inside the card (icon 32, no Xxl padding).
- **Stale / offline**: a Banner directly under the TopBar, above the first section. Content stays visible.

### Touch targets

- Minimum `TOUCH_MIN` 44×44 for every pressable thing. Visual size may be smaller (Chip 32, icon button glyph 20) with the hit area expanded by padding.
- At least `Sm` 8 between adjacent targets.
- Fab `FAB_SIZE` 56, placed right `Lg`, bottom `TAB_BAR_H` + inset + `Lg`.

### Dark-mode rules

- Dark is the base palette. Light overrides it under `data-theme=light`, or `auto` with the OS set to light.
- Elevation in dark mode = a lighter surface (`surface` → `surface_alt`), not shadows. Shadows are `Low`/`High` in light mode only.
- Never pure black or pure white backgrounds or text. `bg` and `text` are off-black and off-white.
- Status colours use separate dark and light values tuned for at least 4.5:1 text contrast on `surface`. Tinted backgrounds (Badge, Banner) are the tone at 15% alpha in dark and 12% in light.
- Images and avatars get a 1px `border` in dark mode so they do not bleed into `bg`.
- Every colour comes from `--c-*` variables. A screen must look correct in all three modes with no per-mode code in features.

## Component catalogue

| Component | Purpose | Props | Used by |
|---|---|---|---|
| `Text` | All styled text | `variant: Title/Heading/Body/Caption/Label`, `tone`, `muted`, `truncate`, `children` | every feature |
| `Icon` | Inline SVG from one closed `IconName` set | `name`, `size=20`, `tone`, `label?` | Button, ListRow, TabBar, EmptyState, Banner, features |
| `Avatar` | Person image with initials fallback | `name`, `src?`, `size: Sm/Md/Lg` | profile, faculty, friends |
| `Stack` | Flex row/column with token gap | `axis`, `gap: Space`, `align`, `wrap`, `children` | every feature (replaces inline flex) |
| `Card` | Surface container | `variant: Plain/Outlined/Elevated`, `padded=true`, `onclick?`, `children` | every feature |
| `Section` | SectionHeader + body | `title`, `caption?`, `action?: Element`, `children` | home, attendance, marks, more |
| `ListRow` | Menu/list/key-value row | `title`, `subtitle?`, `value?`, `leading?: IconName`, `trailing?: Element`, `chevron?`, `disabled`, `onclick?` | more, settings, profile, hostel, exams, faculty |
| `Button` | Actions, including icon-only | `label?`, `icon?`, `aria_label?`, `variant: Primary/Secondary/Ghost/Danger`, `size: Sm/Md/Lg`, `loading`, `disabled`, `full_width`, `onclick?` | login, sheets, TopBar actions, EmptyState |
| `Tabs` | In-screen single-select (days, semesters, filters) | `items: Vec<TabItem{key,label}>`, `selected`, `onchange(key)`, `variant: Underline/Pill`, `highlight?`, `equal_width` | timetable (days), grades/marks (semester), updates (filters) |
| `TextField` | Labelled controlled input | `label?`, `placeholder?`, `value`, `kind: Text/Password/Number/Date`, `error?`, `helper?`, `disabled`, `oninput`, `onsubmit?` | login, captcha, faculty search, friends |
| `Switch` | Boolean setting | `checked`, `label` (a11y), `disabled`, `onchange(bool)` | settings (via `ListRow.trailing`) |
| `Badge` | Status pill | `label`, `tone`, `icon?`, `solid` | attendance status, exams, updates, timetable "Now" |
| `StatTile` | Big number + label | `value`, `label`, `hint?`, `icon?`, `tone`, `onclick?` | home (CGPA, attendance %), attendance summary, grades |
| `ProgressBar` | Linear % with tick markers | `value 0–100`, `tone=Primary`, `markers: Vec<BarMarker{at,label?}>`, `label?` | attendance per course, semester timeline (CIA ticks), fees |
| `ProgressRing` | Circular % | `value`, `size=64`, `tone`, `children` (centre) | attendance overview, home |
| `Sheet` | Bottom sheet / centred dialog | `open`, `on_close`, `title?`, `placement: Bottom/Center`, `dismissible=true`, `footer?`, `children` | captcha, course detail, settings pickers, confirmations |
| `Toast` | Transient message bubble (visual) | `message`, `tone`, `on_dismiss` | rendered only by `ToastHost`; features call `use_toast()` |
| `Spinner` | Indeterminate loader | `size=24`, `label?`, `centered` | login, blocking actions |
| `Skeleton` | Shimmer placeholder | `width="100%"`, `height=16`, `radius`, `lines=1` | every list or card first load |
| `EmptyState` | Empty, error and not-found block | `icon`, `title`, `message?`, `tone`, `action_label?`, `on_action?` | every feature, NotFound, CrashScreen |
| `Grid` | Equal-column grid | `columns=2`, `min_col_w?`, `gap`, `children` | StatGrid, LinkGrid, week view |
| `SectionHeader` | Title + caption + right action | `title`, `caption?`, `action?`, `large` | Section, GroupedList, sheets |
| `Chip` | Selectable/removable pill | `label`, `icon?`, `selected`, `tone=Primary`, `count?`, `onclick?`, `on_remove?` | ChipRow, timetable day picks, absence tags |
| `Stepper` | Bounded − n + control | `value`, `min`, `max`, `step=1`, `label`, `format?`, `onchange(i32)` | attendance daily hours, recalibrate |
| `SegmentedBar` | Stacked % bar + legend | `segments: Vec<BarSegment{value,tone,label}>`, `height=8`, `legend`, `marker?` | attendance present/OD/absent, bunk plan |
| `CountBadge` | Numeric dot over a child | `count`, `max=9`, `children` | home bell, LinkGrid tiles |
| `Fab` | Floating action button | `icon`, `label`, `extended`, `onclick` | attendance edit actions ("Done") |
| `ConfirmDialog` | Yes/no centred dialog | `open`, `title`, `message`, `confirm_label`, `cancel_label="Cancel"`, `destructive`, `busy`, `dismissible=true`, `hide_cancel`, `on_confirm`, `on_cancel` | "Credentials changed → Log out", reset overrides, discard edits |
| `Banner` | Persistent inline notice | `tone`, `icon?`, `message`, `action_label?`, `on_action?`, `on_close?` | OfflineBanner, stale data, session expired |

Patterns (`src/ui/patterns/`: composed from primitives, found repeated across the home, attendance and timetable skeletons):

| Component | Purpose | Props | Used by |
|---|---|---|---|
| `AsyncView` | Loading/empty/error/stale/content switch | `phase: LoadPhase{Loading,Empty,Failed{message},Ready{stale?}}`, `loading`, `empty`, `on_retry?`, `children` | every screen and data card |
| `DataTable` | Table with sticky column and group headers, row tones, expandable rows, responsive compact mode, skeleton rows (`patterns/data_table/`: model, rows, logic, measure, header, body, table). Rows render in the given order. Sorting is controlled by the caller. | **Data:** `columns: Vec<Column{key,title,align: Start/Center/End,width: Auto/Px(n)/Flex{min},sortable,hide_when_compact}>`; `rows: Vec<TableRow{key,cells: Vec<Cell>,tone: RowTone}>` **or** `groups: Vec<RowGroup{key,label,caption?,tone,rows}>`; `RowTone`: Normal/Dimmed/Highlight/Accent; `sticky_group_headers=true`; `render_group_header?: Callback<RowGroup,Element>`; `render_cell?: Callback<CellCtx{row_key,column,compact},Element>` (overrides built-in `cells`). **Layout:** `compact?: bool` (forced; `None` = auto from the table's own measured width vs `compact_below`, default 480); `on_width?(f64)`; `dense` (36px rows); `sticky_header=true`; `sticky_first_column`; `striped`. **Behaviour:** `sort?: SortState` + `on_sort?(col_key)`; `expanded: Vec<row_key>` + `on_row_click?(row_key)` + `render_expanded?: Callback<row_key,Element>`; `scroll_to?: row_key`; `loading_rows: usize`; `empty?`; `caption?` | exam schedule, marks, grades, fee breakdown, timetable week grid (dense) |
| `StatGrid` | Grid of StatTiles | `items: Vec<StatItem>`, `columns=3`, `loading`, `onselect?` | home stat row, attendance summary, grades |
| `KeyValueList` | Card of label → value rows | `items: Vec<KeyValue{label,value,tone,copyable}>`, `title?`, `dense=true` | profile, hostel, streak detail, portal vs adjusted numbers |
| `ChipRow` | Scrolling/wrapping chip selector | `options: Vec<ChipOption>`, `selected: Vec<String>`, `multi`, `allow_none`, `wrap`, `onchange`, `on_add?` | attendance filters + reason tags, updates filters |
| `GroupedList` | List with sticky group headers | `gap=Lg`, `empty?`, `children` | attendance hour-wise days, absent dates, updates, grades by semester |
| `DateHeader` | Date + Today badge + note + summary | `title`, `today`, `note?`, `summary?`, `sticky`, `onclick?` | hour-wise day cards, timetable day note, calendar |
| `ExpandableCard` | Summary card with collapsible detail | `summary: Element`, `expanded?`, `ontoggle?`, `chevron=true`, `children` | attendance course row, day card, exam detail |
| `ActionMenu` | Overflow menu as a bottom sheet | `open`, `on_close`, `title?`, `items: Vec<MenuItem{key,label,icon?,checked?,destructive,disabled}>`, `onselect` | timetable menu, attendance action menu, home menu |
| `LinkGrid` | Icon + label navigation tiles | `tiles: Vec<LinkTile{key,label,icon,count?}>`, `onselect`, `as_list` | home quick links, More tab |
| `ThemeModePicker` | Light · Dark · Auto control | none | settings |

Layout components:

| Component | Purpose | Props | Used by |
|---|---|---|---|
| `AppRoot` | Provider stack + router | none | `main` |
| `AppShell` | Router layout: offline banner, outlet, tab bar, toasts, auth gate, back, foreground refresh | none | `Route` layout |
| `PullRefresh` | Pull-to-refresh scroll container | `on_refresh`, `refreshing`, `children` | `Screen`, long sheet bodies |
| `Screen` | Per-screen scaffold | `header?`, `scroll=true`, `padded=true`, `on_refresh?`, `refreshing`, `children` | every feature screen |
| `TopBar` | Screen header | `title`, `subtitle?`, `back`, `leading?`, `actions?` | every feature screen |
| `TabBar` | Bottom navigation | `tabs: Vec<AppTab>`, `active?`, `onselect(AppTab)` | `AppShell` |
| `OfflineBanner` | Offline notice | none (reads `Connectivity`) | `AppShell` |
| `ToastHost` | Renders the toast queue | none | `AppShell` |
| `CrashScreen` | ErrorBoundary fallback | `error`, `on_retry` | `AppRoot` |

Hooks and services: `use_theme()`, `use_toast()`, `use_refresh()`, `use_online()`, `report_network(bool)`, `back_nav::resolve_back(..)` (pure), `AppTab` + `TabVisibility::visible_tabs()` (pure), `Route::{requires_session, tab, is_tab_root}`.

Deliberately not provided (compose instead):

- **Divider**: `Card { padded: false }` gives `ListRow` dividers.
- **SummaryRow**: use `StatGrid`.
- **Dropdown / Select**: use `Sheet` with `ListRow`s.
- **Checkbox / Radio**: use `Switch`, `Chip`/`ChipRow`, or `Tabs { variant: Pill }`.
- **Marquee text**: use `Text { truncate }`.
- **Animated counters**: none.
- **Feature-specific cards** (course, meal, schedule): these live in the feature's own `ui/`, built from Card + Text + Badge + ProgressBar.

Onboarding: a first-run walkthrough is not part of the shell. If one is wanted, a generic pattern is enough: a dismissible `Sheet` sequence keyed by a "seen" flag in prefs. Do not use a bespoke overlay engine.

## File map

```
src/ui/
├─ mod.rs                 module doc, rules, re-exports
├─ stylesheet.rs          BASE_CSS, full_stylesheet(), GlobalStyles
├─ theme/
│  ├─ mod.rs
│  ├─ palette.rs          Palette {roles}, light(), dark(), Tone
│  ├─ tokens.rs           Space, Radius, FontSize, FontWeight, Elevation
│  ├─ css.rs              palette_vars, token_vars, theme_css
│  ├─ provider.rs         ThemeMode {Auto, Light, Dark}, ThemeHandle, ThemeProvider, use_theme
│  ├─ metrics.rs          fixed layout px (bar heights, row heights, max width, touch min)
│  └─ prefs.rs            load_mode / save_mode (file-backed)
├─ primitives/
│  ├─ mod.rs              catalogue + re-exports
│  ├─ text.rs icon.rs avatar.rs count_badge.rs
│  ├─ stack.rs grid.rs card.rs section.rs section_header.rs list_row.rs
│  ├─ button.rs fab.rs chip.rs tabs.rs text_field.rs switch.rs stepper.rs
│  ├─ badge.rs stat_tile.rs progress_bar.rs progress_ring.rs segmented_bar.rs
│  ├─ sheet.rs confirm_dialog.rs toast.rs
│  └─ spinner.rs skeleton.rs empty_state.rs banner.rs
├─ patterns/
│  ├─ mod.rs              catalogue + re-exports
│  ├─ async_view.rs stat_grid.rs key_value_list.rs chip_row.rs
│  ├─ grouped_list.rs date_header.rs expandable_card.rs
│  ├─ action_menu.rs link_grid.rs theme_mode_picker.rs
│  └─ data_table/         mod.rs, model.rs (Column/Cell/TableRow/Sort), logic.rs (sort, grid template),
│                         header.rs (TableHeader), table.rs (DataTable)
└─ layout/
   ├─ mod.rs              shell tree doc + re-exports
   ├─ root.rs             AppRoot
   ├─ route.rs            Route (Routable) + requires_session/tab/is_tab_root
   ├─ app_tab.rs          AppTab, TabVisibility
   ├─ shell.rs            AppShell
   ├─ tab_bar.rs          TabBar, TabBarItem
   ├─ top_bar.rs          TopBar
   ├─ screen.rs           Screen
   ├─ back_nav.rs         BackAction, resolve_back
   ├─ refresh.rs          RefreshRegistry, use_refresh
   ├─ toast_host.rs       ToastHandle, use_toast, ToastHost
   ├─ offline_banner.rs   Connectivity, use_online, report_network, OfflineBanner
   ├─ pull_refresh.rs     PullRefresh, PULL_THRESHOLD, pull_offset
   └─ crash_screen.rs     CrashScreen
```

Wiring notes:

- Add `features = ["mobile", "router"]` to `dioxus` in `Cargo.toml`.
- Import each feature's screen component into `route.rs` under its variant name.
- Replace `App` in `main.rs` with `AppRoot`.
- `Sheet` must register itself in a small "open overlays" counter (in `AppShell` context) so `resolve_back` can see `overlay_open`.
- Each file's `pub(crate) const CSS` must be listed in `stylesheet::full_stylesheet()`.

## Pitfalls — do not replicate

1. **Three competing token sets plus two theme contexts.** The reference keeps one palette in `constants`, another in the component library, and a server-driven theme context, and bridges them with a "ThemeBridge". Theme changes are propagated by **mutating module-level colour objects in place** (`Object.assign` on exported constants) so that non-reactive imports pick them up. That makes colours stale-until-rerender and order-dependent. Here there is one `Palette`, CSS variables, and one context.
2. **Hard-coded colours everywhere.** There are about 1,000 hex literals in components, and fallback defaults (`isLight ? "#1a1a1a" : "#FFF"`) are copy-pasted about five times inside one provider. The crash screen and the screen wrapper also hard-code a dark background that ignores the theme. Rule here: no hex outside `palette.rs`.
3. **Duplicated scales with aliases.** `xs`/`xsmall`, `sm`/`small`, `borderRadius` nested inside `spacing` and `fontSizes`, and two different type scales (body 14 vs 16). Here there is one enum per scale.
4. **Navigation policy scattered in the tab layout.** Auth redirects, hostel and day-scholar detection from three cache keys, analytics, widget sync, a cache-warming "refresh handler" registration, and a 50-line hard-coded hardware-back switch over route-segment strings all live in the tab layout. More than ten hidden routes are registered as tabs with `href: null` just to keep them inside the tab navigator. Here, tab membership is the `Route` enum plus `Route::tab()`. Back handling is one pure function. Visibility facts come from data, not cache-key sniffing.
5. **Visibility by user-type string compare.** Freshers get Calendar and Map instead of Attendance (`userType === "BTMTI" || loginSource === ...`). This is checked separately in several places with inverted `href` ternaries that are easy to get wrong. Derive `TabVisibility` once.
6. **Error boundaries that do nothing.** One boundary returns `children` in both branches, so it re-renders the crashing tree. The root fallback uses fixed colours and only logs the error.
7. **Offline banner overlapping layout.** An absolutely positioned banner plus a magic-number spacer (`22`) tuned to the font. Render it in normal flow instead.
8. **Refresh registry over-engineering.** Pending-key sets, in-flight maps, a manual active counter, and verbose perf logging for every refresh. Also, foreground refresh is triggered from **two** places (root visibility handler and tab-layout AppState listener) with different throttles. Keep one trigger in `AppShell` with one throttle.
9. **Component library sprawl.** 30 "parts", including feature cards (Course, Meal, Schedule) in the shared library. Two dropdown components exist and neither is used. A SyncToast exists alongside a separate GlassToast. There are three loaders/counters, an unused screen wrapper, a 13-variant `Text` (h1–h6 + body1/2 + heading/subheading…), `Badge` and `Pill` with near-identical roles, and a `Tabs` component with ten custom colour override props. The catalogue above dedupes these.
10. **Novelty theme coupled into primitives.** A themed "special edition" is wired into the theme provider, Avatar (mask overlays), sound effects and the header. Primitives must stay content-agnostic. Avoid this entirely.
11. **Root-layout side effects.** One-off migration flags (`is_update_x_y_z` keyed by app version), web-only console-warning monkey-patching, and zoom-prevention listeners all live in the root component. Keep migrations in a storage service and zoom rules in CSS.
12. **Luminance-computed `onPrimary` at runtime**, while `primaryDark`/`primaryLight` silently fall back to `primary`. Define contrast pairs in the palette instead.
