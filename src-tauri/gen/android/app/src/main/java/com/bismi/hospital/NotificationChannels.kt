package com.bismi.hospital

import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.graphics.Color
import android.os.Build

/** Channel settings are frozen once created on a phone; change the id to change them. */
object NotificationChannels {
  const val STAFF_CALL_RING = "staff_call_ring"
  const val STAFF_CALL_SILENT = "staff_call_silent"
  const val LISTENER = "listener"

  /** About five seconds, matching the ring. */
  val VIBRATION = longArrayOf(0, 800, 450, 800, 450, 800, 450, 800)

  fun register(context: Context) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
    val ring = NotificationChannel(
      STAFF_CALL_RING, "Staff calls", NotificationManager.IMPORTANCE_HIGH
    ).apply {
      description = "Rings for 5 seconds when a doctor calls you"
      setSound(null, null) // StaffCallRinger plays the tone
      enableVibration(true)
      vibrationPattern = VIBRATION
      enableLights(true)
      lightColor = Color.RED
    }
    val silent = NotificationChannel(
      STAFF_CALL_SILENT, "Other notifications", NotificationManager.IMPORTANCE_DEFAULT
    ).apply {
      description = "Roster changes, reminders and other messages"
      setSound(null, null)
    }
    val listener = NotificationChannel(
      LISTENER, "Background connection", NotificationManager.IMPORTANCE_LOW
    ).apply {
      description = "Keeps this phone reachable while the app is closed"
      setShowBadge(false)
    }
    context.getSystemService(NotificationManager::class.java)
      .createNotificationChannels(listOf(ring, silent, listener))
  }
}
