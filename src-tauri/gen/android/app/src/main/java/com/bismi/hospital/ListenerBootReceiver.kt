package com.bismi.hospital

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/** Resumes listening after a reboot or an app update, if someone is signed in. */
class ListenerBootReceiver : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) {
    when (intent.action) {
      Intent.ACTION_BOOT_COMPLETED, Intent.ACTION_MY_PACKAGE_REPLACED ->
        NotificationStreamService.start(context)
    }
  }
}
