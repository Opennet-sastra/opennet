# Releasing

The Release workflow (`.github/workflows/release.yml`) builds the Android APK,
the Windows zip and the Linux tarball on GitHub's machines and publishes them
as a GitHub Release.

**Status:** working. `v0.1.0` was published on 2026-12-02 (no Supabase config,
debug-key APK). `v0.1.1` (2026-12-03) is the first release with the Supabase
variables and the release signing key set on the org repo. `v0.1.2`
(2026-12-03) drops ONNX Runtime (captcha OCR on `tract`) and ships the Sage
redesign. `v0.1.3` (2026-12-04) syncs the hostel log only when its screen
opens, fetches results (grades, SGPA, CGPA) once per semester, and adds a
temporary per-resource sync timing to the Sync status screen. `v0.1.4`
(2026-12-05) adds the remaining screens, the mess menu card, friends'
timetables, the bunk planner and the Blue colour theme.

## Making a release

1. Bump `version` in `Cargo.toml` (for example `0.1.0` → `0.2.0`) in your PR.
2. Merge the PR to `main`.

That's all. On every push to `main` the workflow checks whether a `v<version>`
tag exists. If it does not, it builds all three platforms, creates the tag and
publishes the release with auto-generated notes. Pushes that don't change the
version do nothing (the run finishes in a few seconds).

Other ways to start it:

- **Push a tag** `v<version>` that matches `Cargo.toml` (`git tag v0.2.0 && git push origin v0.2.0`).
- **Actions tab → Release → Run workflow.** Builds everything. If the version
  is new it also publishes; otherwise the files are attached to the run as
  artifacts, which is handy for testing a build without releasing it.

Versions starting with `0.` are marked as pre-releases.

## What gets published

| File | Contents |
|---|---|
| `opennet-vX.Y.Z-android-arm64.apk` | Release build for ARM64 phones. |
| `opennet-vX.Y.Z-windows-x86_64-setup.exe` | NSIS installer: per-user install (no admin), Start menu entry, uninstaller; installs WebView2 if the PC lacks it. |
| `opennet-vX.Y.Z-windows-x86_64.zip` | Portable `opennet.exe` (plus `WebView2Loader.dll` if needed). |
| `opennet-vX.Y.Z-linux-x86_64.tar.gz` | `opennet`. Needs `libwebkit2gtk-4.1` installed. |
| `SHA256SUMS.txt` | Checksums of the above. |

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

## Versions of the tools used

The workflow pins the Dioxus CLI (`DX_VERSION`, must equal `dioxus` in
`Cargo.toml`) and the NDK (`NDK_VERSION`). Update them at the top of the
workflow.
