# Captcha auto-solve on Android (bundling ONNX Runtime)

The portal captcha is solved on the device by sastrakit's `captcha` crate. It
runs the ddddocr ONNX model through [`ort`](https://ort.pyke.io). sastrakit
builds `ort` with **`load-dynamic`**. The model is compiled in, but the ONNX
Runtime engine (`libonnxruntime.so` / `onnxruntime.dll`) is loaded **at run
time** from the device.

If the library can't be found, `ort` panics. `solve_captcha` in `src/core/captcha.rs`
catches that panic, and the app falls back to manual entry. The status reads
"Enter the captcha shown below." and logcat shows
`captcha OCR unavailable: ONNX Runtime could not be loaded`.

Before this change the APK never contained the library, so auto-solve could
not work on phones.

## How it's bundled

```text
just ort-android ─► .ort/android/arm64-v8a/libonnxruntime.so   (ORT 1.32.0, from Maven Central)
                          │
build.rs (target_os = android) ─► cargo:rustc-link-arg=<that path>
                          │
dx: write_frameworks copies every *.so link arg ─► jniLibs/arm64-v8a/ ─► APK lib/arm64-v8a/
                          │
at run time: ort dlopen("libonnxruntime.so") ─► found in the app's native lib dir ✔
```

- **Source.** The official `com.microsoft.onnxruntime:onnxruntime-android`
  AAR, version **1.32.0**, verified by SHA-256. Only `jni/<abi>/libonnxruntime.so`
  is used. The library links only to Android system libraries (`libc`, `libm`,
  `libdl`, `liblog`, `libandroid`), so no `libc++_shared.so` is needed. Its
  SONAME is `libonnxruntime.so`, the exact name `ort` asks for.
- **Compatibility.** `ort 2.0.0-rc.15` needs ONNX Runtime API ≥ 17
  (ORT ≥ 1.17). 1.32.0 is the same version `just ort` uses on desktop.
- **Packaging.** dioxus-cli 0.7's `write_frameworks` (in
  `packages/cli/src/build/request.rs`) copies any linker argument ending in
  `.so` into `jniLibs/<abi>/`. Linker response files (`@file`) are expanded,
  so this also works on Windows. `build.rs` passing the path as a link arg is
  all it takes.
- **Cost.** About +35 MB uncompressed for arm64 (it's compressed inside the
  APK).

## Setup (once per machine)

**Windows (PowerShell or cmd, from the repo root):**

```bat
powershell -ExecutionPolicy Bypass -File tools\fetch-ort-android.ps1
```

(or `just ort-android` if you have `just` installed)

**Linux / macOS / WSL:**

```bash
just ort-android
```

Then rebuild the APK and install it:

```bat
dx build --android --target aarch64-linux-android
"%ANDROID_HOME%\platform-tools\adb.exe" install -r target\dx\opennet\debug\android\app\app\build\outputs\apk\debug\app-debug.apk
```

If the library is missing, the Android build prints a cargo warning
(`ONNX Runtime for Android not found at …`) and the APK still works with
manual captcha entry.

To use your own build of the library, set `ORT_ANDROID_LIB=/path/to/libonnxruntime.so`
before building.

## Verify on the phone

```bat
:: is the library in the APK?
"%ANDROID_HOME%\build-tools\<ver>\aapt.exe" list target\dx\opennet\debug\android\app\app\build\outputs\apk\debug\app-debug.apk | findstr onnx
:: expected: lib/arm64-v8a/libonnxruntime.so

:: watch the captcha log while opening the login screen
"%ANDROID_HOME%\platform-tools\adb.exe" logcat | findstr /i "captcha ddddocr onnx"
```

In the app, the status reads **"Captcha automatically recognized. Verify
before signing in."** and the captcha field is pre-filled.

## Troubleshooting

| Symptom | Fix |
|---|---|
| Build warning "ONNX Runtime for Android not found" | Run the fetch script, then rebuild. |
| `Failed to symlink framework into bundle` (Windows, debug builds) | dx symlinks frameworks in debug builds, and Windows only allows that with **Developer Mode** on (Settings → System → For developers) or an admin shell. Release builds (`dx build --android --release …`) copy instead. |
| Still manual entry, and logcat shows `Failed to load ONNX Runtime dylib` | The library isn't in the APK. Check with `aapt list` (above). Make sure you rebuilt after fetching. |
| Text is recognised but often wrong | That's model accuracy, not packaging. Report it in sastrakit (task 03 tracks an accuracy test set). |
| Building for another ABI | Add it to `$Abis` in the script (or `abis="arm64-v8a x86_64"` for the just recipe). `build.rs` maps the target arch to the folder. |

## Caveats

- **Release builds use `panic = "abort"`**, so `catch_unwind` can't stop the
  `ort` panic there. A release APK **without** the bundled library would crash
  on the login screen instead of falling back. Always fetch the library before
  a release build. The proper fix is for sastrakit to check that the library
  exists (or use `ort::init_from`) and return an error instead of panicking.
- The library version and SHA-256 are pinned in two places: the `ort-android`
  recipe in the `justfile` and `tools/fetch-ort-android.ps1`. Update both
  together.
- Longer term, sastrakit task 03 looks at a pure-Rust runtime (`tract`) that
  would remove the native library entirely.
