# Settings

Per user spec: the reference holds nothing important in its settings. This doc
only fixes the **structure** (sections, row patterns, file map). We add our own
items later, one line each in `model::sections()`.

## Sections (display order)

| Section | Rows |
|---|---|
| Appearance | `ThemeModePicker` (Auto · Light · Dark) → `use_theme().set(mode)` |
| Account | Profile summary → `Route::Profile`; **Log out** (destructive, confirmed) |
| Notifications | Toggles (e.g. class reminders) |
| Privacy | Toggles (e.g. show me on the campus map) |
| Data & storage | Cache size (info); **Clear cache** (confirmed) |
| About | App version (info); About; Licenses |

## Row patterns (`model::RowKind`)

All rows are `ListRow` inside `Section` → `Card { padded: false }`.

| Kind | Rendering | Behaviour |
|---|---|---|
| `Nav(target)` | `ListRow { chevron }` | Navigate; `NavTarget` → `Route` mapping lives in UI |
| `Toggle(key)` | `ListRow { trailing: Switch }` | Optimistic flip, persist, revert + toast on error |
| `Action(id)` | `ListRow { onclick }` | Destructive → shared `ConfirmDialog { destructive, busy }` |
| `Info(key)` | `ListRow { value }` | Read-only |
| `Custom` | Section file renders it | e.g. `ThemeModePicker` |

## Rules

- **Logout**: one sastrakit call wipes credentials, session and cached data
  (sastrakit requirement #5; see `auth.md`). Then reset UI state and go to
  `Route::Login`. Device prefs and theme **stay**.
- **Clear cache**: drops cached portal/public data, keeps the session. Re-measure
  the size afterwards.
- Prefs are device-level, stored under stable `PrefKey::storage_key()` strings,
  never namespaced per user. Theme persistence belongs to `use_theme()`.
- One `ConfirmDialog` per screen, driven by `SettingsState.pending_confirm`.

## Skeleton

```
src/features/settings/
  mod.rs        re-exports SettingsScreen
  model.rs      SectionId, PrefKey, NavTarget, ActionId, InfoKey, RowKind,
                RowSpec, SectionSpec, sections(), Prefs
  service.rs    load/save prefs, cache_size, clear_cache, logout, app_version
  state.rs      SettingsState, use_settings_state, set_toggle, request/run_action
  ui/
    screen.rs   SettingsScreen: iterates sections(), shared ConfirmDialog
    row.rs      SettingRow: RowKind → ListRow
    appearance.rs account.rs notifications.rs privacy.rs data_storage.rs about.rs
```

Not wired into `main.rs` yet.

## Pitfalls — do not replicate

- Settings screen mixed with marketing pages (team, social links, share,
  feedback form, invite by email). Keep settings to settings.
- Logout fires immediately on tap, without a confirm dialog.
- Toggles stored under ad-hoc string keys, loaded in an effect behind a
  "loaded" flag, then broadcast through a global event bus to other screens.
  Here: one `Prefs` signal, read reactively.
- Theme catalogue and some prefs fetched from a server, with errors logged and
  turned into `null`. Here, theme mode is local, and errors surface as a toast.
- Routes pushed as untyped strings with type casts. Use `Route`.
