// build.rs — map data and platform-specific packaging helpers.
//
// - Campus map: embed the real `assets/map/campus.geojson` (private data,
//   fetched by `tools/fetch-map.sh`) or, without it, the small public sample.
// - Windows: copy WebView2Loader.dll next to the app binary.
//
// The captcha solver needs nothing here: sastrakit runs its model on `tract`,
// compiled into the binary, so no native ML library is packaged.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    campus_map();
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        copy_webview2_loader();
    }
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

// ── Campus map ───────────────────────────────────────────────────────────────
//
// The real map lives in a private repository and is not in git here. Builds
// with it get `cfg(real_map)` (which turns on the map tests); builds without
// it embed the sample (campus outline only) so anyone can build and run the
// app. Releases set OPENNET_REQUIRE_MAP=1 so they can never ship the sample.

fn campus_map() {
    println!("cargo::rustc-check-cfg=cfg(real_map)");
    println!("cargo:rerun-if-env-changed=OPENNET_REQUIRE_MAP");
    let real = Path::new("assets/map/campus.geojson");
    let sample = Path::new("assets/map/campus.sample.geojson");
    println!("cargo:rerun-if-changed={}", real.display());
    println!("cargo:rerun-if-changed={}", sample.display());
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("campus.geojson");
    if real.is_file() {
        fs::copy(real, &out).expect("copy campus.geojson");
        println!("cargo:rustc-cfg=real_map");
    } else {
        assert!(
            env::var("OPENNET_REQUIRE_MAP").as_deref() != Ok("1"),
            "assets/map/campus.geojson is missing; run tools/fetch-map.sh"
        );
        println!(
            "cargo:warning=assets/map/campus.geojson not found: using the sample map (run tools/fetch-map.sh for the real one)"
        );
        fs::copy(sample, &out).expect("copy campus.sample.geojson");
    }
}
