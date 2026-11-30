package com.bismi.hospital

import android.app.ActivityManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.ConnectivityManager
import android.net.Network
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import android.util.Log
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat

/**
 * Listens for pushes while the app is closed. Runs in the `:calls` process, so
 * it outlives the WebView: Tauri exits its process when the activity goes away.
 * Some phones freeze it anyway (docs/android-setup.md, "Staff calls"); no
 * wakelock prevents that, so calls missed meanwhile come from the catch-up.
 */
class NotificationStreamService : Service() {
  private val main = Handler(Looper.getMainLooper())
  private var client: NotificationStreamClient? = null
  private var networkCallback: ConnectivityManager.NetworkCallback? = null

  override fun onBind(intent: Intent?): IBinder? = null

  override fun onCreate() {
    super.onCreate()
    NotificationChannels.register(this)
    val callback = object : ConnectivityManager.NetworkCallback() {
      override fun onAvailable(network: Network) {
        main.post { client?.retryNow() }
      }
    }
    getSystemService(ConnectivityManager::class.java).registerDefaultNetworkCallback(callback)
    networkCallback = callback
  }

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    try {
      val type = if (Build.VERSION.SDK_INT >= 29) ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC else 0
      ServiceCompat.startForeground(this, LISTENER_ID, StaffCallNotifications.listening(this), type)
    } catch (ex: IllegalStateException) {
      Log.w(TAG, "Foreground start refused", ex)
      stopSelf()
      return START_NOT_STICKY
    }
    val session = ListenerSession.read(this)
    if (session == null) {
      stopSelf()
      return START_NOT_STICKY
    }
    if (client?.session != session) {
      client?.stop()
      client = NotificationStreamClient(this, session, ::show, ::signedOut).also { it.start() }
    }
    return START_STICKY
  }

  override fun onDestroy() {
    client?.stop()
    networkCallback?.let { getSystemService(ConnectivityManager::class.java).unregisterNetworkCallback(it) }
    super.onDestroy()
  }

  private fun show(kind: String, call: StaffCall, ring: Boolean) {
    // Keep the CPU up for the hand-over and the whole ring.
    getSystemService(PowerManager::class.java)
      .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "bismi:staff-call")
      .acquire(WAKE_MS)
    main.post {
      when {
        kind == "staff_call" && ring -> StaffCallRingService.start(this, call)
        kind == "staff_call" || !appOnScreen() -> StaffCallNotifications.showStandard(this, call)
        // else: the open app shows its own toast
      }
    }
  }

  private fun signedOut() {
    main.post {
      StaffCallNotifications.showSignedOut(this)
      stopSelf()
    }
  }

  private fun appOnScreen(): Boolean =
    getSystemService(ActivityManager::class.java).runningAppProcesses.orEmpty().any {
      it.processName == packageName &&
        it.importance <= ActivityManager.RunningAppProcessInfo.IMPORTANCE_FOREGROUND
    }

  companion object {
    private const val TAG = "StaffCallStream"
    private const val LISTENER_ID = 3777
    private const val WAKE_MS = 15_000L

    fun start(context: Context) {
      if (ListenerSession.read(context) == null) return
      try {
        ContextCompat.startForegroundService(
          context, Intent(context, NotificationStreamService::class.java)
        )
      } catch (ex: IllegalStateException) {
        Log.w(TAG, "Cannot start from the background; starts when the app opens", ex)
      }
    }

    fun stop(context: Context) {
      context.stopService(Intent(context, NotificationStreamService::class.java))
    }
  }
}
