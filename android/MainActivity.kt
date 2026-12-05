// opennet's Android activity (Dioxus.toml: application.android_main_activity).
//
// Adds one thing to Dioxus' default activity: a JavaScript bridge,
// `window.OpennetAndroid`, so the Rust app (which talks to the page through
// `document::eval`) can open Google's native account sheet (Credential
// Manager) instead of the browser. No JNI and no unsafe Rust needed.
//
// JS -> Kotlin:  OpennetAndroid.googleSignIn(webClientId, hashedNonce)
// Kotlin -> JS:  window.__opennetGoogle(jsonString)
//   {"idToken": "..."}                 on success
//   {"error": "cancelled" | "no_account" | "<message>"} otherwise

package dev.dioxus.main

import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.credentials.CredentialManager
import androidx.credentials.CustomCredential
import androidx.credentials.GetCredentialRequest
import androidx.credentials.exceptions.GetCredentialCancellationException
import androidx.credentials.exceptions.GetCredentialException
import androidx.credentials.exceptions.NoCredentialException
import com.google.android.libraries.identity.googleid.GetGoogleIdOption
import com.google.android.libraries.identity.googleid.GoogleIdTokenCredential
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import org.json.JSONObject

typealias BuildConfig = com.example.Opennet.BuildConfig

class MainActivity : WryActivity() {
    private val scope = MainScope()
    private var webView: WebView? = null

    override fun onWebViewCreate(webView: WebView) {
        this.webView = webView
        webView.addJavascriptInterface(Bridge(), "OpennetAndroid")
    }

    override fun onDestroy() {
        scope.cancel()
        webView = null
        super.onDestroy()
    }

    private fun reply(result: JSONObject) {
        val json = JSONObject.quote(result.toString())
        runOnUiThread {
            webView?.evaluateJavascript(
                "window.__opennetGoogle && window.__opennetGoogle($json)",
                null,
            )
        }
    }

    inner class Bridge {
        /** Shows Google's account sheet; answers through `window.__opennetGoogle`. */
        @JavascriptInterface
        fun googleSignIn(webClientId: String, hashedNonce: String) {
            scope.launch {
                val option = GetGoogleIdOption.Builder()
                    .setServerClientId(webClientId)
                    .setFilterByAuthorizedAccounts(false)
                    .setAutoSelectEnabled(false)
                    .setNonce(hashedNonce)
                    .build()
                val request = GetCredentialRequest.Builder()
                    .addCredentialOption(option)
                    .build()
                val result = JSONObject()
                try {
                    val response = CredentialManager.create(this@MainActivity)
                        .getCredential(this@MainActivity, request)
                    val credential = response.credential
                    if (credential is CustomCredential &&
                        credential.type == GoogleIdTokenCredential.TYPE_GOOGLE_ID_TOKEN_CREDENTIAL
                    ) {
                        val google = GoogleIdTokenCredential.createFrom(credential.data)
                        result.put("idToken", google.idToken)
                    } else {
                        result.put("error", "Google returned an unexpected credential.")
                    }
                } catch (e: GetCredentialCancellationException) {
                    result.put("error", "cancelled")
                } catch (e: NoCredentialException) {
                    result.put("error", "no_account")
                } catch (e: GetCredentialException) {
                    result.put("error", e.message ?: e.type)
                } catch (e: Exception) {
                    result.put("error", e.message ?: e.javaClass.simpleName)
                }
                reply(result)
            }
        }
    }
}
