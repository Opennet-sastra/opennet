// opennet's Android activity (Dioxus.toml: application.android_main_activity).
//
// Adds one thing to Dioxus' default activity: a JavaScript bridge,
// `window.OpennetAndroid`, that the Rust app reaches through
// `document::eval`. No JNI and no unsafe Rust needed.
//
// Google's native account sheet (Credential Manager) instead of the browser:
//   JS -> Kotlin:  OpennetAndroid.googleSignIn(webClientId, hashedNonce)
//   Kotlin -> JS:  window.__opennetGoogle(jsonString)
//     {"idToken": "..."}                 on success
//     {"error": "cancelled" | "no_account" | "<message>"} otherwise
//
// Syllabus PDFs (the WebView cannot show PDFs; Android's PdfRenderer can):
//   OpennetAndroid.pdfPageCount(path) -> page count, or -1
//   OpennetAndroid.pdfPage(path, index, widthPx) -> "data:image/jpeg;base64,..." or ""
//   Only files inside the app's own data folder are opened.

package dev.dioxus.main

import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.pdf.PdfRenderer
import android.os.ParcelFileDescriptor
import android.util.Base64
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.credentials.CredentialManager
import androidx.credentials.CustomCredential
import androidx.credentials.GetCredentialRequest
import androidx.credentials.exceptions.GetCredentialCancellationException
import androidx.credentials.exceptions.GetCredentialException
import androidx.credentials.exceptions.NoCredentialException
import com.google.android.libraries.identity.googleid.GetSignInWithGoogleOption
import com.google.android.libraries.identity.googleid.GoogleIdTokenCredential
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.io.File

// Must match [android] identifier in Dioxus.toml (dx's generated Kotlin uses
// BuildConfig from this package). Fork builds rewrite both; see release.yml.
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

    /** Opens `path` only if it lies inside this app's data folder. */
    private fun <T> withPdf(path: String, block: (PdfRenderer) -> T): T? {
        val file = File(path).canonicalFile
        val root = (filesDir.parentFile ?: filesDir).canonicalFile
        if (!file.path.startsWith(root.path + File.separator) || !file.isFile) return null
        return synchronized(pdfLock) {
            try {
                ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY).use { fd ->
                    PdfRenderer(fd).use(block)
                }
            } catch (e: Exception) {
                null
            }
        }
    }

    private val pdfLock = Any()

    inner class Bridge {
        /** Number of pages, or -1 if the file cannot be read. */
        @JavascriptInterface
        fun pdfPageCount(path: String): Int = withPdf(path) { it.pageCount } ?: -1

        /** One page as a JPEG data URL `width` pixels wide, or "" on failure. */
        @JavascriptInterface
        fun pdfPage(path: String, index: Int, width: Int): String = withPdf(path) { pdf ->
            if (index !in 0 until pdf.pageCount) return@withPdf ""
            pdf.openPage(index).use { page ->
                val w = width.coerceIn(200, 2400)
                val h = (w.toLong() * page.height / page.width.coerceAtLeast(1)).toInt().coerceIn(1, 6000)
                val bitmap = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
                try {
                    bitmap.eraseColor(Color.WHITE)
                    page.render(bitmap, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
                    val out = ByteArrayOutputStream()
                    bitmap.compress(Bitmap.CompressFormat.JPEG, 88, out)
                    "data:image/jpeg;base64," + Base64.encodeToString(out.toByteArray(), Base64.NO_WRAP)
                } finally {
                    bitmap.recycle()
                }
            }
        } ?: ""

        /** Shows Google's account sheet; answers through `window.__opennetGoogle`. */
        @JavascriptInterface
        fun googleSignIn(webClientId: String, hashedNonce: String) {
            scope.launch {
                // The "Sign in with Google" button flow: always shows the
                // account picker (and lets the user add an account), unlike
                // GetGoogleIdOption, which answers "no credentials" whenever
                // One Tap has nothing to suggest.
                val option = GetSignInWithGoogleOption.Builder(webClientId)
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
