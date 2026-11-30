package com.bismi.hospital

import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import android.util.Log
import androidx.core.app.NotificationManagerCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import java.net.HttpURLConnection
import java.net.URL
import kotlin.concurrent.thread

/**
 * Rings for five seconds on a `staff_call`. Afterwards the notification stays
 * until it is acknowledged or dismissed, so a missed call remains visible.
 */
class StaffCallRingService : Service() {
  private var lastStartId = 0

  override fun onBind(intent: Intent?): IBinder? = null

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    lastStartId = startId
    val call = intent?.let { StaffCall.readFrom(it) }
    when {
      call == null -> stopIfIdle()
      intent?.action == ACTION_RING -> ring(call)
      intent?.action == ACTION_ACKNOWLEDGE -> {
        clear(call)
        thread {
          markRead(call)
          ContextCompat.getMainExecutor(this).execute { stopIfIdle() }
        }
      }
      else -> {
        clear(call)
        stopIfIdle()
      }
    }
    return START_NOT_STICKY
  }

  private fun ring(call: StaffCall) {
    // Keep an earlier call's notification when this one takes the foreground slot.
    ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_DETACH)
    val notification = StaffCallNotifications.ringing(this, call)
    try {
      val type =
        if (Build.VERSION.SDK_INT >= 34) ServiceInfo.FOREGROUND_SERVICE_TYPE_SHORT_SERVICE else 0
      ServiceCompat.startForeground(this, call.androidId, notification, type)
    } catch (ex: IllegalStateException) {
      Log.w(TAG, "Foreground start refused; ringing without it", ex)
      StaffCallNotifications.post(this, call.androidId, notification)
    }
    StaffCallRinger.start(this, call.androidId) {
      ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_DETACH)
      stopIfIdle()
    }
  }

  private fun clear(call: StaffCall) {
    if (StaffCallRinger.ringingId == call.androidId) {
      StaffCallRinger.stop()
      ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_REMOVE)
    }
    NotificationManagerCompat.from(this).cancel(call.androidId)
  }

  /** `stopSelf(startId)` is a no-op if a newer call is already on its way in. */
  private fun stopIfIdle() {
    if (StaffCallRinger.ringingId == null) stopSelf(lastStartId)
  }

  /** On failure the call simply stays unread in the in-app bell. */
  private fun markRead(call: StaffCall) {
    if (call.serverUrl.isEmpty()) return
    try {
      val url = URL("${call.serverUrl}/api/notifications/${call.notificationId}/read")
      val connection = url.openConnection() as HttpURLConnection
      connection.requestMethod = "POST"
      connection.connectTimeout = HTTP_TIMEOUT_MS
      connection.readTimeout = HTTP_TIMEOUT_MS
      connection.setRequestProperty("Authorization", "Bearer ${call.token}")
      connection.doOutput = true
      connection.setFixedLengthStreamingMode(0)
      connection.outputStream.close()
      Log.i(TAG, "Acknowledge ${call.notificationId}: HTTP ${connection.responseCode}")
      connection.disconnect()
    } catch (ex: Exception) {
      Log.w(TAG, "Acknowledge ${call.notificationId} failed", ex)
    }
  }

  companion object {
    /** Base Android notification id; each call adds its own offset. */
    const val STAFF_CALL_RING = 1_000_000
    const val ACTION_RING = "com.bismi.hospital.STAFF_CALL_RING"
    const val ACTION_ACKNOWLEDGE = "com.bismi.hospital.STAFF_CALL_ACKNOWLEDGE"
    const val ACTION_DISMISS = "com.bismi.hospital.STAFF_CALL_DISMISS"
    private const val HTTP_TIMEOUT_MS = 5_000
    private const val TAG = "StaffCallRing"

    /**
     * Android 12+ refuses to start a foreground service while the app is in the
     * background, unless it is exempt from battery optimization. The listener
     * service keeps this process alive then, so ring from it directly.
     */
    fun start(context: Context, call: StaffCall) {
      val intent = call.writeTo(
        Intent(context, StaffCallRingService::class.java).setAction(ACTION_RING)
      )
      try {
        ContextCompat.startForegroundService(context, intent)
      } catch (ex: IllegalStateException) {
        Log.w(TAG, "Background start refused; ringing in process", ex)
        StaffCallNotifications.post(
          context, call.androidId, StaffCallNotifications.ringing(context, call)
        )
        StaffCallRinger.start(context, call.androidId) {}
      }
    }
  }
}
