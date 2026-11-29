package com.bismi.hospital

import android.webkit.WebView
import androidx.activity.OnBackPressedCallback

/**
 * No `enableEdgeToEdge()`: with targetSdk 34 the system bars keep their own
 * space, so the SPA's header and bottom nav never sit under the clock or the
 * gesture bar.
 */
class MainActivity : TauriActivity() {
  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    // Back on the first screen must not finish the activity: Tauri then calls
    // process::exit, which Android aborts ("destroying mutex with owner").
    // Go back in the SPA's history, otherwise park the app like Home does,
    // which also keeps the session and the background listener alive.
    onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() {
        if (webView.canGoBack()) webView.goBack() else moveTaskToBack(true)
      }
    })
  }
}
