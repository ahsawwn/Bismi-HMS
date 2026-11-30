package com.bismi.hospital

import android.content.Context
import android.util.Log
import org.json.JSONArray
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import java.text.SimpleDateFormat
import java.util.Locale
import java.util.TimeZone
import kotlin.concurrent.thread

/** Keeps `GET /api/events` open on its own thread, reconnecting until stopped. */
class NotificationStreamClient(
  private val context: Context,
  val session: ListenerSession,
  private val onPush: (kind: String, call: StaffCall, ring: Boolean) -> Unit,
  private val onSignedOut: () -> Unit,
) {
  private val seen = SeenNotifications(context, session)
  private val gate = Object()
  @Volatile private var stopped = false
  @Volatile private var connection: HttpURLConnection? = null
  private var backoffMs = MIN_BACKOFF_MS

  fun start() {
    thread(name = "staff-call-stream") { while (!stopped) runOnce() }
  }

  fun stop() {
    stopped = true
    retryNow()
    connection?.let { open -> thread { open.disconnect() } }
  }

  /** The network came back: skip the rest of the wait. */
  fun retryNow() = synchronized(gate) {
    backoffMs = MIN_BACKOFF_MS
    gate.notifyAll()
  }

  private fun runOnce() {
    try {
      val open = request("/api/events", READ_TIMEOUT_MS).also { connection = it }
      open.setRequestProperty("Accept", "text/event-stream")
      when (val status = open.responseCode) {
        200 -> read(open)
        401 -> return signedOut()
        else -> Log.w(TAG, "Stream refused: HTTP $status")
      }
    } catch (ex: Exception) {
      if (!stopped) Log.w(TAG, "Stream dropped: ${ex.message}")
    } finally {
      connection?.disconnect()
      connection = null
    }
    if (!stopped) pause()
  }

  private fun read(open: HttpURLConnection) {
    var event = ""
    open.inputStream.bufferedReader().forEachLine { line ->
      when {
        line.startsWith("event:") -> event = line.substring(6).trim()
        line.startsWith("data:") -> handle(event, line.substring(5).trim())
      }
    }
  }

  private fun handle(event: String, data: String) {
    when (event) {
      "ready" -> {
        Log.i(TAG, "Stream connected")
        backoffMs = MIN_BACKOFF_MS
        catchUp()
      }
      "resync" -> catchUp()
      "notification" -> {
        val json = JSONObject(data)
        push(json, json.getLong("notificationId"), ring = true)
      }
    }
  }

  /** Shows what arrived while disconnected; only a fresh staff call still rings. */
  private fun catchUp() {
    val open = request("/api/notifications?limit=20", REQUEST_TIMEOUT_MS)
    val rows = try {
      if (open.responseCode != 200) return
      JSONArray(open.inputStream.bufferedReader().readText())
    } finally {
      open.disconnect()
    }
    val items = (0 until rows.length()).map { rows.getJSONObject(it) }.sortedBy { it.getLong("id") }
    val since = seen.lastId ?: return seen.remember(items.lastOrNull()?.getLong("id") ?: 0)
    items.filter { it.isNull("readAt") && it.getLong("id") > since }
      .forEach { push(it, it.getLong("id"), ring = isFresh(it.getString("createdAt"))) }
  }

  private fun push(json: JSONObject, id: Long, ring: Boolean) {
    if (stopped || !seen.claim(id)) return
    val call = StaffCall(
      id, json.getString("title"), json.getString("body"), session.serverUrl, session.token
    )
    onPush(json.getString("kind"), call, ring)
  }

  private fun signedOut() {
    if (stopped) return
    stopped = true
    onSignedOut()
  }

  private fun request(path: String, readTimeoutMs: Int) =
    (URL(session.serverUrl + path).openConnection() as HttpURLConnection).apply {
      connectTimeout = REQUEST_TIMEOUT_MS
      readTimeout = readTimeoutMs
      setRequestProperty("Authorization", "Bearer ${session.token}")
    }

  private fun pause() = synchronized(gate) {
    val wait = backoffMs
    backoffMs = minOf(backoffMs * 2, MAX_BACKOFF_MS)
    gate.wait(wait)
  }

  private fun isFresh(createdAt: String): Boolean = try {
    val format = SimpleDateFormat("yyyy-MM-dd HH:mm:ss", Locale.US)
    format.timeZone = TimeZone.getTimeZone("UTC")
    val created = format.parse(createdAt)
    created != null && System.currentTimeMillis() - created.time < FRESH_MS
  } catch (_: Exception) {
    false
  }

  private companion object {
    const val TAG = "StaffCallStream"
    const val REQUEST_TIMEOUT_MS = 10_000
    /** Three missed 15 s keep-alives mean the connection is dead. */
    const val READ_TIMEOUT_MS = 45_000
    const val MIN_BACKOFF_MS = 2_000L
    const val MAX_BACKOFF_MS = 30_000L
    const val FRESH_MS = 120_000L
  }
}
