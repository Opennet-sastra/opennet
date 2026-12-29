# Contributing to opennet

Thanks for helping. Bug reports, fixes and new screens are all welcome.

## Setup

See [Building from source](README.md#building-from-source). Then:

```bash
just check    # fmt, clippy -D warnings, tests: the same gate as CI
just run      # desktop app, the fastest way to see UI changes
```

The real campus map is private data. Without it the app builds with a small
sample map (campus outline only) and the map tests are skipped. Everything
else works the same.

Android builds on Windows need **Developer Mode** on, or `dx` fails with
`os error 1314`.

## Workflow

1. **Open or comment on an issue** first, so two people don't build the same
   thing.
2. **Branch from `master`**: `feat/<feature>`, `fix/<what>`, `docs/<what>`,
   `chore/<what>`. Without write access, work in a fork.
3. **One feature or fix per PR.** Rebase on `master` before review.
4. **Commit messages** follow
   [Conventional Commits](https://www.conventionalcommits.org/), scoped by
   feature: `feat(attendance): bunk planner card`, `fix(map): ...`.
5. **`just check` passes** and CI is green.
6. **A checklist appears on your pull request** ([docs/pr-check.md](docs/pr-check.md)).
   ⛔ needs a fix or an explanation; 🔒 and 🟡 only tell the maintainer where to look.

## Where code goes

Each feature owns `src/features/<name>/`, split by concern (see the
[README](README.md#project-layout)). Features don't edit each other's folders.

Every screen is a route in `src/ui/layout/route.rs` that renders a component
from `src/screens.rs`. To add one, build it in `src/features/<name>/ui/` and
add its route and a two-line wrapper in `src/screens.rs`.

Shared files, changed in their own small PR or clearly separate commit:

| File | Why it's shared |
|---|---|
| `src/ui/**` | the design system every screen uses |
| `src/ui/layout/route.rs`, `src/screens.rs` | the route table |
| `Cargo.toml` / `Cargo.lock` | dependencies and the pinned sastrakit commit |
| `.github/`, `justfile`, `build.rs`, `android/` | build, CI and the Android bridge |

## UI rules

- Build screens from `crate::ui` primitives. No hex colours outside
  `src/ui/theme/palette.rs`.
- Every screen must look right in Light, Dark and Auto.
- New icons go in `IconName` (`src/ui/primitives/icon.rs`).

## Data and the library

All portal and website data comes from
[sastrakit](https://github.com/Opennet-sastra/sastrakit). If you need data or
behaviour it doesn't have, open an issue or PR there. To work on both at
once, use the `[patch]` section at the bottom of `Cargo.toml` locally and
never commit it.

**Never commit credentials, session cookies, captcha images or real student
data**, including in tests, logs or screenshots.
