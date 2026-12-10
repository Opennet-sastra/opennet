# R8 rules for opennet's own Android code (Dioxus.toml: android.proguard_rules).

# The JavaScript bridge is only called from the WebView by name: keep it.
-keepclassmembers class dev.dioxus.main.MainActivity$Bridge {
    @android.webkit.JavascriptInterface <methods>;
}

# Credential Manager finds its Play Services provider by reflection.
-if class androidx.credentials.CredentialManager
-keep class androidx.credentials.playservices.** { *; }
-keep class com.google.android.libraries.identity.googleid.** { *; }

# Background jobs call into Rust by JNI name (Java_dev_dioxus_main_NativeBg_run).
-keep class dev.dioxus.main.NativeBg { native <methods>; }
