// build.rs — platform-specific packaging helpers.
//
// - Windows: copy WebView2Loader.dll next to the app binary.
// - Android: bundle ONNX Runtime (libonnxruntime.so) into the APK so captcha
//   auto-solve works on phones. See docs/captcha-onnx-android.md.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("windows") => copy_webview2_loader(),
        Ok("android") => bundle_onnxruntime(),
        _ => {}
    }
}

// ── Android: ONNX Runtime ─────────────────────────────────────────────────────
//
// sastrakit loads ONNX Runtime at run time (`ort` with `load-dynamic`) by
// dlopen-ing "libonnxruntime.so". On Android that only works if the library is
// inside the APK (lib/<abi>/), where the app's linker namespace can see it.
//
// `dx` copies every linker argument that ends in `.so` into
// `jniLibs/<abi>/` (dioxus-cli `write_frameworks`), so passing the library's
// path as a link arg is all it takes to get it packaged.
//
// The library is fetched by `just ort-android` (or tools/fetch-ort-android.ps1)
// into .ort/android/<abi>/; ORT_ANDROID_LIB overrides the path.

fn bundle_onnxruntime() {
    println!("cargo:rerun-if-env-changed=ORT_ANDROID_LIB");

    let lib = match env::var("ORT_ANDROID_LIB") {
        Ok(p) if !p.is_empty() => PathBuf::from(p),
        _ => {
            let Some(abi) = android_abi() else {
                println!("cargo:warning=Unknown Android architecture; captcha auto-solve disabled");
                return;
            };
            let manifest =
                PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
            manifest
                .join(".ort")
                .join("android")
                .join(abi)
                .join("libonnxruntime.so")
        }
    };
    // Re-run when the library appears or changes (cargo re-runs every build
    // while the path does not exist, so dropping the file in is picked up).
    println!("cargo:rerun-if-changed={}", lib.display());

    if !lib.is_file() {
        println!(
            "cargo:warning=ONNX Runtime for Android not found at {}; the APK will fall back to \
             manual captcha entry. Run `just ort-android` (or tools/fetch-ort-android.ps1) first.",
            lib.display()
        );
        return;
    }
    let lib = lib.canonicalize().unwrap_or(lib);
    println!("cargo:rustc-link-arg={}", strip_verbatim(&lib).display());
}

/// Android ABI folder name for the target architecture.
fn android_abi() -> Option<&'static str> {
    Some(match env::var("CARGO_CFG_TARGET_ARCH").ok()?.as_str() {
        "aarch64" => "arm64-v8a",
        "arm" => "armeabi-v7a",
        "x86_64" => "x86_64",
        "x86" => "x86",
        _ => return None,
    })
}

/// `canonicalize` on Windows returns `\\?\D:\...`, which the NDK linker rejects.
fn strip_verbatim(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    s.strip_prefix(r"\\?\")
        .map_or_else(|| p.to_path_buf(), PathBuf::from)
}

// ── Windows: WebView2Loader.dll ──────────────────────────────────────────────
//
// Cargo sets OUT_DIR to something like:
//   target/{profile}/build/opennet-<hash>/out
// The binary lands in target/{profile}/, so we walk up 3 levels from OUT_DIR.
//
// We look for the x64 DLL produced by the webview2-com-sys build script,
// which unpacks it under:
//   target/{profile}/build/webview2-com-sys-<hash>/out/x64/WebView2Loader.dll

fn copy_webview2_loader() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));

    // out_dir = …/target/<profile>/build/opennet-<hash>/out
    // go up 3 → …/target/<profile>/build
    // go up 1 more → …/target/<profile>
    let build_dir = out_dir
        .ancestors()
        .nth(3) // .../target/<profile>/build
        .expect("unexpected OUT_DIR depth");
    let profile_dir = build_dir.parent().expect("build_dir has no parent"); // .../target/<profile>

    let dst = profile_dir.join("WebView2Loader.dll");

    // If already copied, nothing to do.
    if dst.exists() {
        return;
    }

    // Find the first x64 WebView2Loader.dll under the build dir.
    if let Some(src) = find_webview2_dll(build_dir) {
        fs::copy(&src, &dst).unwrap_or_else(|e| {
            eprintln!("cargo:warning=Failed to copy WebView2Loader.dll: {e}");
            0
        });
        println!("cargo:rerun-if-changed={}", src.display());
    } else {
        // The webview2-com-sys build script hasn't run yet (first build).
        // Cargo guarantees dependencies build before dependents, but build
        // scripts within the same package's dependency graph may race.
        // Emit a warning; the NEXT incremental build will succeed because
        // webview2-com-sys will have already unpacked the DLL by then.
        println!(
            "cargo:warning=WebView2Loader.dll not found yet — \
             it will be copied on the next build once webview2-com-sys unpacks it. \
             Use `just run` to launch the app safely."
        );
    }
}

/// Walk `build_dir` looking for `…/x64/WebView2Loader.dll`.
fn find_webview2_dll(build_dir: &Path) -> Option<PathBuf> {
    let read_dir = fs::read_dir(build_dir).ok()?;
    for entry in read_dir.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if !name_str.starts_with("webview2-com-sys") {
            continue;
        }
        let candidate = entry
            .path()
            .join("out")
            .join("x64")
            .join("WebView2Loader.dll");
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}
