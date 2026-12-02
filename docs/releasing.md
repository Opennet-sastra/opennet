# Releasing

The Release workflow (`.github/workflows/release.yml`) builds the Android APK,
the Windows zip and the Linux tarball on GitHub's machines and publishes them
as a GitHub Release.

**Status:** set up; the first release happens when the version in
`Cargo.toml` changes on `main`.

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
| `opennet-vX.Y.Z-android-arm64.apk` | Release build for ARM64 phones, with ONNX Runtime inside. |
| `opennet-vX.Y.Z-windows-x86_64.zip` | `opennet.exe` plus `onnxruntime.dll` (and `WebView2Loader.dll` if needed). |
| `opennet-vX.Y.Z-linux-x86_64.tar.gz` | `opennet` plus `libonnxruntime.so`. Needs `libwebkit2gtk-4.1` installed. |
| `SHA256SUMS.txt` | Checksums of the above. |

The ONNX Runtime library has to stay next to the executable: that is where
`sastrakit-captcha` looks for it.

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

## Versions of the tools used

The workflow pins the Dioxus CLI (`DX_VERSION`, must equal `dioxus` in
`Cargo.toml`), the NDK (`NDK_VERSION`) and ONNX Runtime (`ORT_*`, with
SHA-256 checksums). Update them at the top of the workflow, and keep the ONNX
Runtime version in sync with the `justfile` and `tools/fetch-ort-android.ps1`.
