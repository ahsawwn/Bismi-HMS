package com.bismi.hospital

import android.content.Intent

/** One notification pushed by the server, carried between components as intent extras. */
data class StaffCall(
  val notificationId: Long,
  val title: String,
  val body: String,
  val serverUrl: String,
  val token: String,
) {
  /** Separate Android id per call, so a second call never replaces an unanswered one. */
  val androidId: Int
    get() = StaffCallRingService.STAFF_CALL_RING + (notificationId % 100_000).toInt()

  fun writeTo(intent: Intent): Intent = intent
    .putExtra("notification_id", notificationId)
    .putExtra("title", title)
    .putExtra("body", body)
    .putExtra("server_url", serverUrl)
    .putExtra("token", token)

  companion object {
    fun readFrom(intent: Intent) = StaffCall(
      intent.getLongExtra("notification_id", 0),
      intent.getStringExtra("title").orEmpty(),
      intent.getStringExtra("body").orEmpty(),
      intent.getStringExtra("server_url").orEmpty(),
      intent.getStringExtra("token").orEmpty(),
    )
  }
}
