package com.bismi.hospital

import android.app.NotificationManager
import android.content.Context
import android.media.AudioAttributes
import android.media.Ringtone
import android.media.RingtoneManager
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper

/**
 * Plays the staff-call tone for at most five seconds. Main thread only.
 * The alarm stream stays audible in vibrate mode, but DND lets alarms through
 * by default, so the tone is skipped whenever any DND filter is on.
 */
object StaffCallRinger {
  private const val RING_MS = 5_000L
  private val handler = Handler(Looper.getMainLooper())
  private var ringtone: Ringtone? = null

  /** Android id of the call that is ringing, or null. */
  var ringingId: Int? = null
    private set

  fun start(context: Context, androidId: Int, onFinished: () -> Unit) {
    stop()
    ringingId = androidId
    if (!isDndOn(context)) ringtone = open(context)?.also { it.play() }
    handler.postDelayed({
      stop()
      onFinished()
    }, RING_MS)
  }

  fun stop() {
    handler.removeCallbacksAndMessages(null)
    ringtone?.stop()
    ringtone = null
    ringingId = null
  }

  private fun isDndOn(context: Context): Boolean {
    val filter = context.getSystemService(NotificationManager::class.java).currentInterruptionFilter
    return filter != NotificationManager.INTERRUPTION_FILTER_ALL &&
      filter != NotificationManager.INTERRUPTION_FILTER_UNKNOWN
  }

  private fun open(context: Context): Ringtone? {
    val app = context.applicationContext
    val bundled = Uri.parse("android.resource://${app.packageName}/${R.raw.staff_call}")
    val fallback = RingtoneManager.getDefaultUri(RingtoneManager.TYPE_NOTIFICATION)
    val tone = RingtoneManager.getRingtone(app, bundled)
      ?: RingtoneManager.getRingtone(app, fallback)
      ?: return null
    tone.audioAttributes = AudioAttributes.Builder()
      .setUsage(AudioAttributes.USAGE_ALARM)
      .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
      .build()
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) tone.isLooping = true
    return tone
  }
}
