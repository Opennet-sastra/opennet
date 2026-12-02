//! Captcha OCR wrapper: on-device solve with a manual-entry fallback.

use sastrakit_legacy::SyncService;

/// Run on-device captcha OCR, falling back to manual entry if it fails.
///
/// `ort` panics (rather than returning an error) when the ONNX Runtime shared
/// library cannot be loaded, so contain that here instead of taking the whole
/// app down. Returns the recognised text (if any) and debug info for the UI.
pub fn solve_captcha(svc: &SyncService, data_uri: &str) -> (Option<String>, String) {
    let solved = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        svc.try_solve_captcha_debug(data_uri)
    }));
    if let Ok(ocr) = solved {
        (ocr.text, ocr.debug_info)
    } else {
        log::warn!(
            "captcha OCR unavailable: ONNX Runtime could not be loaded \
             (desktop: set ORT_DYLIB_PATH or run `just ort`; \
             Android: run `just ort-android` and rebuild the APK)"
        );
        (None, "OCR unavailable: ONNX Runtime not found".to_string())
    }
}
