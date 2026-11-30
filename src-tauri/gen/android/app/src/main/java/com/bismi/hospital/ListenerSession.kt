package com.bismi.hospital

import android.content.Context
import org.json.JSONObject
import java.io.File

/**
 * The signed-in session, read from the files tauri-plugin-store already writes
 * (`client.json`, `session.json`), so the token is never stored twice and a
 * logout in the app takes effect here.
 */
data class ListenerSession(val serverUrl: String, val token: String) {
  companion object {
    fun read(context: Context): ListenerSession? {
      val server = value(context, "client.json", "server.url")
      val token = value(context, "session.json", "bch.session.token")
      return if (server.isEmpty() || token.isEmpty()) null else ListenerSession(server, token)
    }

    private fun value(context: Context, file: String, key: String): String = try {
      JSONObject(File(context.dataDir, file).readText()).optString(key)
    } catch (_: Exception) {
      "" // not signed in yet, or caught mid-write: callers retry
    }
  }
}

/** Highest notification id already shown for this session, for catch-up after a gap. */
class SeenNotifications(context: Context, session: ListenerSession) {
  private val prefs = context.getSharedPreferences("staff_call_listener", Context.MODE_PRIVATE)
  private val sessionKey = session.token.hashCode()
  private val shown = HashSet<Long>()

  /** Null on the first connect of a session: whatever is unread then is old news. */
  val lastId: Long?
    get() = if (prefs.getInt("session", 0) == sessionKey) prefs.getLong("last_id", 0) else null

  /** False when this notification was already shown. */
  fun claim(id: Long): Boolean {
    if (!shown.add(id)) return false
    remember(id)
    return true
  }

  fun remember(id: Long) {
    prefs.edit()
      .putInt("session", sessionKey)
      .putLong("last_id", maxOf(id, lastId ?: 0))
      .apply()
  }
}
