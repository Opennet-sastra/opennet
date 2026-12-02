# Contributing to opennet

Several people build this app at the same time, usually one feature each.
This guide keeps that from turning into merge conflicts.

## Setup

See [Building](README.md#building) for the toolchain. Before your first PR:

```bash
just check    # cargo fmt --check, clippy -D warnings, tests: the same gate as CI
just run      # desktop app (fastest way to see UI changes)
```

Android builds on Windows need **Developer Mode** on (Settings → System →
For developers), or `dx` fails with `os error 1314` while bundling native
libraries.

## Workflow

1. **Claim the work.** Open (or comment on) an issue for the feature or bug
   so two people don't build the same thing. Check its design doc in
   `docs/features/<name>.md` and its row in [FEATURES.md](FEATURES.md).
2. **Branch from the latest `main`.**
   `feat/<feature>` for features, `fix/<what>` for bugs, `docs/<what>`,
   `chore/<what>`. Contributors without write access work in a fork.
3. **Keep the PR to one feature or fix.** Rebase on `main` (don't merge
   `main` into your branch) before asking for review.
4. **Commit messages** follow
   [Conventional Commits](https://www.conventionalcommits.org/), scoped by
   feature: `feat(attendance): bunk planner card`, `fix(map): ...`,
   `docs(timetable): ...`.
5. **Run `just check`** and open a PR using the template. CI must be green.
6. **Update docs in the same PR**: the feature's `docs/features/<name>.md`
   status line and its row in `FEATURES.md`.

## Where your code goes

Each feature owns its folder, `src/features/<name>/`, and only that folder
changes in a normal feature PR (see the layering table in the
[README](README.md#project-layout)). Two features never edit each other's
folders; if you need something from another feature, ask in its issue or
expose a small function from its `logic.rs`.

### Plugging a screen into the app

Every screen is a route (`src/ui/layout/route.rs`) and renders the
component of the same name from `src/screens.rs`, which today holds
placeholders. To ship your screen:

1. Build it in `src/features/<name>/ui/screen.rs` as a `Screen { TopBar … }`
   (copy the shape of a placeholder).
2. In `src/screens.rs`, delete that route's placeholder (a function, or one
   line in the `detail_screens!` list) and re-export yours under the route's
   name:
   ```rust
   pub use crate::features::timetable::ui::TimetableScreen as Timetable;
   ```

That is a two-line change to a shared file, so it rebases cleanly.

### Shared files: small, separate PRs

These files are used by everyone. Change them in their own small PR (or a
clearly separate commit) and say so in the PR description:

| File | Why it's shared |
|---|---|
| `src/ui/**` (theme, primitives, patterns, layout) | the design system every screen uses |
| `src/ui/stylesheet.rs` | every component's CSS is listed here once |
| `src/ui/layout/route.rs`, `src/screens.rs` | the route table |
| `src/features/mod.rs` | feature module list |
| `Cargo.toml` / `Cargo.lock` | dependencies; also bumping the pinned sastrakit commit |
| `.github/`, `justfile`, `build.rs` | build and CI |

If your feature needs a primitive that is still `todo!()` (Sheet, Tabs,
DataTable, ...), implement it in its own PR against the spec in
[docs/features/app-shell.md](docs/features/app-shell.md), then use it.

## UI rules

- Build screens from `crate::ui` primitives. No inline `style:` for colours,
  spacing or radii, and no hex colours outside `src/ui/theme/palette.rs`.
- Every screen must look right in Light, Dark and Auto (switch in
  More → Settings).
- New icons go in `IconName` (`src/ui/primitives/icon.rs`); don't paste SVGs
  into features.
- `src/app/` and `src/ui/legacy.rs` are gone; build on `ui` primitives and the `sastrakit` facade (see `src/features/auth/`: one app-wide handle via `use_auth()`).

## Data and the library

All portal and website data comes from
[sastrakit](https://github.com/Opennet-sastra/sastrakit). If you need data or
behaviour it doesn't have, open an issue or PR there, not here. To work on
both at once, use the `[patch]` section at the bottom of `Cargo.toml` locally,
and never commit it.

**Never commit credentials, session cookies, captcha images or real student
data**, including in tests, logs or screenshots.
