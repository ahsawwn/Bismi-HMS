package com.bismi.hospital

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat

/**
 * No `enableEdgeToEdge()`: with targetSdk 34 the system bars keep their own
 * space, so the SPA's header and bottom nav never sit under the clock or the
 * gesture bar.
 */
class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    NotificationChannels.register(this)
    requestNotificationPermission()
  }

  /** Android 13+ hides every notification until the user allows them. */
  private fun requestNotificationPermission() {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return
    val permission = Manifest.permission.POST_NOTIFICATIONS
    if (ContextCompat.checkSelfPermission(this, permission) == PackageManager.PERMISSION_GRANTED) return
    ActivityCompat.requestPermissions(this, arrayOf(permission), NOTIFICATION_PERMISSION_REQUEST)
  }

  companion object {
    private const val NOTIFICATION_PERMISSION_REQUEST = 3777
  }

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    // Back on the first screen must not finish the activity: Tauri then calls
    // process::exit, which Android aborts ("destroying mutex with owner").
    // Go back in the SPA's history, otherwise park the app like Home does,
    // which also keeps the session alive.
    onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() {
        if (webView.canGoBack()) webView.goBack() else moveTaskToBack(true)
      }
    })
  }
}
