# Releasing

The Release workflow (`.github/workflows/release.yml`) builds the Android APK,
the Windows installer and the Linux `.deb` on GitHub's machines and publishes
them as a GitHub Release.

## Making a release

1. Bump `version` in `Cargo.toml` (for example `0.1.0` → `0.2.0`) in your PR.
2. Merge the PR to `master`.

That's all. On every push to `master` the workflow checks whether a `v<version>`
tag exists. If it does not, it builds all three platforms, creates the tag and
publishes the release with auto-generated notes. Pushes that don't change the
version do nothing (the run finishes in a few seconds).

Other ways to start it:

- **Push a tag** `v<version>` that matches `Cargo.toml` (`git tag v0.2.0 && git push origin v0.2.0`).
- **Actions tab → Release → Run workflow.** Builds everything. If the version
  is new it also publishes; otherwise the files are attached to the run as
  artifacts, which is handy for testing a build without releasing it.

Every release is marked as the latest release (never a pre-release), so the
permanent download links below always point at it.

## Maintainer workflow (private dev repo)

Day-to-day work happens in a private dev repository; the public repo only
receives one squashed commit per release.

```text
feature branch ──PR (squash)──► dev main ──just publish──► public master ──► Release
```

1. Branch from `main`, commit, push, open a PR in the dev repo. CI runs on it.
2. Squash-merge into `main`, so `main` keeps one clean commit per change.
3. `just build-all` runs the Release workflow on the dev repo for the current
   branch: a `.dev` APK, the Windows installer and the Linux `.deb`, attached to
   the run (or to a private release there when the version is new).
4. To release: bump `version` in `Cargo.toml` on `main`, push, wait for CI,
   then `just publish` (`--dry-run` first if you like). It checks that `main`
   is clean, pushed and green, that the version is new, that no private file is
   in the tree, and that nothing landed on public `master` since the last
   publish (a merged outside PR: cherry-pick it into `main` first). Then it
   pushes one commit, `opennet v<version>`, listing the changes and crediting
   every author with `Co-authored-by`, and tags the dev commit
   `published/v<version>`. The public Release workflow does the rest.

Remotes in the dev clone: `origin` = the dev repo, `upstream` = the public
repo.

## What gets published

Each file is attached twice: with the version in its name, and under a name
that never changes, which is what download buttons should link to.

| Stable name | Contents |
|---|---|
| `opennet-android-arm64.apk` | Signed release build for ARM64 phones (also `opennet-vX.Y.Z-android-arm64.apk`). |
| `opennet-windows-x86_64-setup.exe` | NSIS installer: per-user install (no admin), Start menu entry, uninstaller; installs WebView2 if the PC lacks it. |
| `opennet-linux-amd64.deb` | Debian/Ubuntu package with a menu entry; `apt` installs `libwebkit2gtk-4.1` with it. |
| `SHA256SUMS.txt` | Checksums of every file. |

Permanent links (always the newest release):

```text
https://github.com/Opennet-sastra/opennet/releases/latest/download/opennet-android-arm64.apk
https://github.com/Opennet-sastra/opennet/releases/latest/download/opennet-windows-x86_64-setup.exe
https://github.com/Opennet-sastra/opennet/releases/latest/download/opennet-linux-amd64.deb
```

## Supabase variables (required)

The calendar and mess screens read data from Supabase. The project URL and
anon key are compiled into the app (`option_env!("SUPABASE_URL")`,
`option_env!("SUPABASE_ANON_KEY")`), so the workflow needs them at build time.
Builds without them fail in the "Decide whether to release" job.
Local builds get both from `.cargo/config.toml`; variables set in the environment override it.

Both values are public: every table has row-level security with a
select-only policy, so the anon key can read but never write. Store them as
plain **variables**, not secrets: **Settings → Secrets and variables →
Actions → Variables → New repository variable**.

| Variable | Value |
|---|---|
| `SUPABASE_URL` | `https://bxvjxstnsjuizsieqeuu.supabase.co` |
| `SUPABASE_ANON_KEY` | Supabase dashboard → Project Settings → API Keys → `anon` (legacy) |

Or with the GitHub CLI:

```bash
gh variable set SUPABASE_URL --repo Opennet-sastra/opennet --body https://bxvjxstnsjuizsieqeuu.supabase.co
gh variable set SUPABASE_ANON_KEY --repo Opennet-sastra/opennet --body '<anon key>'
```

For local builds, export the same two variables in your shell before
`just run` or `just apk`. Without them the app still builds, and the
calendar and mess screens report that Supabase is not configured.

## Campus map (one-time setup)

The real map is private (`Opennet-sastra/opennet-map`). Every release job runs
`tools/fetch-map.sh` with the `MAP_DEPLOY_KEY` secret, and the workflow sets
`OPENNET_REQUIRE_MAP=1` so a release fails instead of shipping the sample map.

```bash
ssh-keygen -t ed25519 -N "" -C "opennet CI map read" -f map_key
gh repo deploy-key add map_key.pub -R Opennet-sastra/opennet-map -t "opennet CI (read-only)"
gh secret set MAP_DEPLOY_KEY -R Opennet-sastra/opennet < map_key
rm map_key map_key.pub
```

## Android signing (one-time setup)

Android only installs an update over an existing app if both are signed with
the same key. Without a release key, every CI build is signed with a new
throwaway debug key, and users must uninstall the old version first (losing
their saved data). Set up a key once:

```bash
keytool -genkeypair -v -keystore opennet-release.jks -alias opennet \
  -keyalg RSA -keysize 4096 -validity 10000
base64 -w0 opennet-release.jks > opennet-release.jks.b64   # macOS: base64 -i opennet-release.jks
```

On Windows, `keytool` ships with Android Studio
(`"C:\Program Files\Android\Android Studio\jbr\bin\keytool.exe"`), and
PowerShell can encode the file with
`[Convert]::ToBase64String([IO.File]::ReadAllBytes("opennet-release.jks")) > opennet-release.jks.b64`.

Then in the GitHub repo: **Settings → Secrets and variables → Actions → New
repository secret**, and add:

| Secret | Value |
|---|---|
| `ANDROID_KEYSTORE_BASE64` | contents of `opennet-release.jks.b64` |
| `ANDROID_KEYSTORE_PASSWORD` | the keystore password you typed |
| `ANDROID_KEY_ALIAS` | `opennet` |
| `ANDROID_KEY_PASSWORD` | the key password (same as the keystore password if you pressed Enter) |

**Back up `opennet-release.jks` and its password somewhere safe and never
commit it.** If it is lost, no future release can update installed copies.

## Windows installer

The installer is built by `dx bundle` from the `[bundle]` section of
`Dioxus.toml` (identifier, publisher, icons in `assets/icons/`). It only
builds on Windows. To make one locally, with the Dioxus CLI installed
(`cargo binstall dioxus-cli@0.7.10`):

```powershell
# NSIS installer (what releases ship)
dx bundle --platform desktop --release --package-types nsis
# MSI installer, if you need one
dx bundle --platform desktop --release --package-types msi
```

The installer lands in `target\dx\opennet\bundle\windows\nsis\` as
`Opennet_<version>_x64-setup.exe`. Release builds open no
console window (`windows_subsystem` in `src/main.rs`); debug builds
(`just run`) keep it for logs.

Keep both identifiers as they are. `[android] identifier` is the package
name every released APK has used; `[bundle] identifier` keys the Windows
install, so changing it makes the next installer install a second copy
instead of upgrading.

## Android packaging

`dx build --android --release` alone gives a Gradle *debug* build (debuggable,
no R8), the Dioxus template launcher icon and `versionCode` 1, because dx
0.7.10 only runs Gradle's release build when a keystore is configured in
`Dioxus.toml` and ignores the Android `icon` setting. The Release workflow
therefore runs `tools/android-release.sh` after `dx build`: it copies our
icons from `android/res/` into the generated Gradle project, sets
`versionCode` to `major*10000 + minor*100 + patch`, declares the background
receivers and job service in the manifest (dx 0.7 cannot add `<application>`
children; see `src/background/`), runs `assembleRelease`
(R8 with wry's and `android/opennet-rules.pro`'s keep rules) and zip-aligns
the APK, which the workflow then signs and checks (it fails if the APK is
debuggable).

## Dev builds from a fork

When the Release workflow runs on a fork (any repository other than
`Opennet-sastra/opennet`), the APK is built as `com.example.Opennet.dev`
instead of `com.example.Opennet`. It installs next to the production app
rather than clashing with it. Both show as "Opennet" in the launcher (dx
names the app after the crate). Local `dx build` keeps the production name.

Google sign-in in a dev build needs its own Android OAuth client in Google
Cloud (package `com.example.Opennet.dev` + the fork's signing SHA-1);
until then the native account sheet fails there.

## Versions of the tools used

The workflow pins the Dioxus CLI (`DX_VERSION`, must equal `dioxus` in
`Cargo.toml`) and the NDK (`NDK_VERSION`). Update them at the top of the
workflow.
