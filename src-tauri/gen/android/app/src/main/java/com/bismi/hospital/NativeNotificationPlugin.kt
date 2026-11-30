package com.bismi.hospital

import android.annotation.SuppressLint
import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.PowerManager
import android.provider.Settings
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
class SetListenerArgs {
  var enabled: Boolean = false
}

/**
 * Native half of the Rust `set_notification_listener` command (registered from
 * `src-tauri/src/native_notifications.rs`): on at sign-in, off at sign-out.
 */
@TauriPlugin
class NativeNotificationPlugin(private val activity: Activity) : Plugin(activity) {
  @Command
  fun setListener(invoke: Invoke) {
    try {
      val enabled = invoke.parseArgs(SetListenerArgs::class.java).enabled
      val app = activity.applicationContext
      activity.runOnUiThread {
        if (enabled) {
          NotificationStreamService.start(app)
          askBatteryExemption()
        } else {
          NotificationStreamService.stop(app)
        }
      }
      invoke.resolve(JSObject().put("listening", enabled))
    } catch (ex: Exception) {
      invoke.reject(ex.message ?: "Could not change the notification listener")
    }
  }

  /**
   * Asked at most daily until allowed: without it some phones (Infinix XOS)
   * freeze the whole app in the background, foreground service included.
   * The APK is sideloaded, so Play's policy on this intent does not apply.
   */
  @SuppressLint("BatteryLife")
  private fun askBatteryExemption() {
    val power = activity.getSystemService(PowerManager::class.java)
    if (power.isIgnoringBatteryOptimizations(activity.packageName)) return
    val prefs = activity.getSharedPreferences("battery_exemption", Context.MODE_PRIVATE)
    val now = System.currentTimeMillis()
    if (now - prefs.getLong("asked_at", 0) < ASK_INTERVAL_MS) return
    prefs.edit().putLong("asked_at", now).apply()
    try {
      val uri = Uri.parse("package:${activity.packageName}")
      activity.startActivity(Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, uri))
    } catch (_: ActivityNotFoundException) {
      // No such screen on this device (some Chromebooks); nothing to ask.
    }
  }

  private companion object {
    const val ASK_INTERVAL_MS = 24 * 60 * 60 * 1000L
  }
}
