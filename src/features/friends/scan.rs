//! Scanning a friend's QR with the in-app camera (Android `ScanActivity`,
//! through the `OpennetAndroid` bridge in `android/MainActivity.kt`):
//!
//! - JS -> Kotlin: `OpennetAndroid.scanQr()`
//! - Kotlin -> JS: `window.__opennetScan(jsonString)` with
//!   `{"text": "..."}` when a QR was read, otherwise
//!   `{"error": "cancelled" | "no_camera" | "<message>"}`.
//!
//! Elsewhere (desktop) there is no bridge: the screen offers typing the code.

use std::time::Duration;

/// The user may take a while to line the code up.
const TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScanResult {
    Text(String),
    Cancelled,
    /// Camera permission refused.
    NoCamera,
    /// No scanner on this platform.
    Unavailable,
    Failed(String),
}

impl ScanResult {
    fn from_json(json: &str) -> Self {
        let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
        if let Some(t) = v.get("text").and_then(|t| t.as_str()) {
            return Self::Text(t.to_owned());
        }
        match v.get("error").and_then(|e| e.as_str()).unwrap_or("") {
            "cancelled" => Self::Cancelled,
            "no_camera" => Self::NoCamera,
            "unavailable" => Self::Unavailable,
            e => Self::Failed(e.to_owned()),
        }
    }
}

/// Opens the scanner and waits for a code (or the user backing out).
pub async fn scan() -> ScanResult {
    let mut eval = dioxus::prelude::document::eval(
        "const bridge = window.OpennetAndroid;
         if (!bridge || !bridge.scanQr) {
           dioxus.send(JSON.stringify({ error: 'unavailable' }));
         } else {
           const reply = await new Promise((resolve) => {
             window.__opennetScan = resolve;
             try { bridge.scanQr(); }
             catch (e) { resolve(JSON.stringify({ error: String(e) })); }
           });
           window.__opennetScan = null;
           dioxus.send(reply);
         }",
    );
    match tokio::time::timeout(TIMEOUT, eval.recv::<String>()).await {
        Ok(Ok(json)) => ScanResult::from_json(&json),
        Ok(Err(e)) => ScanResult::Failed(format!("{e:?}")),
        Err(_) => ScanResult::Cancelled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies_parse() {
        assert_eq!(
            ScanResult::from_json(r#"{"text":"f1.x"}"#),
            ScanResult::Text("f1.x".into())
        );
        assert_eq!(
            ScanResult::from_json(r#"{"error":"cancelled"}"#),
            ScanResult::Cancelled
        );
        assert_eq!(
            ScanResult::from_json(r#"{"error":"no_camera"}"#),
            ScanResult::NoCamera
        );
        assert_eq!(
            ScanResult::from_json("garbage"),
            ScanResult::Failed(String::new())
        );
    }
}
