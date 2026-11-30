package com.bismi.hospital

import android.app.Notification
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.graphics.Color
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat

object StaffCallNotifications {
  private const val SIGNED_OUT_ID = 3778

  /** Heads-up staff call with Acknowledge / Dismiss; also wakes a locked screen if allowed. */
  fun ringing(context: Context, call: StaffCall): Notification {
    val open = openApp(context, call.androidId)
    // Shown instead of the message when the phone hides lock-screen content.
    val publicVersion = base(context, NotificationChannels.STAFF_CALL_RING)
      .setContentTitle("Staff call")
      .build()
    return base(context, NotificationChannels.STAFF_CALL_RING)
      .setContentTitle(call.title)
      .setContentText(call.body)
      .setStyle(NotificationCompat.BigTextStyle().bigText(call.body))
      .setPriority(NotificationCompat.PRIORITY_HIGH)
      .setCategory(NotificationCompat.CATEGORY_CALL)
      .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
      .setPublicVersion(publicVersion)
      .setVibrate(NotificationChannels.VIBRATION)
      .setLights(Color.RED, 500, 500)
      .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE)
      .setContentIntent(open)
      .setFullScreenIntent(open, true)
      .setDeleteIntent(action(context, call, StaffCallRingService.ACTION_DISMISS))
      .addAction(0, "Acknowledge", action(context, call, StaffCallRingService.ACTION_ACKNOWLEDGE))
      .addAction(0, "Dismiss", action(context, call, StaffCallRingService.ACTION_DISMISS))
      .build()
  }

  /** Every other kind: an ordinary, soundless notification. */
  fun showStandard(context: Context, call: StaffCall) = post(
    context,
    call.androidId,
    base(context, NotificationChannels.STAFF_CALL_SILENT)
      .setContentTitle(call.title)
      .setContentText(call.body)
      .setStyle(NotificationCompat.BigTextStyle().bigText(call.body))
      .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
      .setContentIntent(openApp(context, call.androidId))
      .build(),
  )

  /** The permanent notification Android requires for the background listener. */
  fun listening(context: Context): Notification =
    base(context, NotificationChannels.LISTENER)
      .setContentTitle("Listening for staff calls")
      .setOngoing(true)
      .setShowWhen(false)
      .setContentIntent(openApp(context, 0))
      .build()

  fun showSignedOut(context: Context) = post(
    context,
    SIGNED_OUT_ID,
    base(context, NotificationChannels.STAFF_CALL_SILENT)
      .setContentTitle("Signed out")
      .setContentText("Open the app and sign in to receive staff calls.")
      .setContentIntent(openApp(context, 0))
      .build(),
  )

  fun post(context: Context, androidId: Int, notification: Notification) {
    try {
      NotificationManagerCompat.from(context).notify(androidId, notification)
    } catch (_: SecurityException) {
      // POST_NOTIFICATIONS was refused; the in-app toast and bell still work.
    }
  }

  private fun base(context: Context, channel: String) =
    NotificationCompat.Builder(context, channel)
      .setSmallIcon(R.drawable.ic_stat_bell)
      .setAutoCancel(true)
      .setOnlyAlertOnce(true) // no second buzz when the ring ends and the service detaches

  private fun openApp(context: Context, requestCode: Int): PendingIntent = PendingIntent.getActivity(
    context,
    requestCode,
    Intent(context, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
  )

  private fun action(context: Context, call: StaffCall, action: String): PendingIntent =
    PendingIntent.getService(
      context,
      call.androidId,
      call.writeTo(Intent(context, StaffCallRingService::class.java).setAction(action)),
      PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
    )
}
