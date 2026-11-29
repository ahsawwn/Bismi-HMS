package com.bismi.hospital

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import androidx.core.content.FileProvider
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File

@InvokeArg
class OpenPdfArgs {
  lateinit var path: String
}

/**
 * Native half of the Rust `save_pdf_and_open` command (registered from
 * `src-tauri/src/pdf_viewer.rs`). Wraps a cache file in a FileProvider
 * content:// URI and hands it to the system PDF viewer with ACTION_VIEW,
 * which can then share or save it. tauri-plugin-opener only opens URLs here.
 */
@TauriPlugin
class PdfViewerPlugin(private val activity: Activity) : Plugin(activity) {
  @Command
  fun open(invoke: Invoke) {
    try {
      val args = invoke.parseArgs(OpenPdfArgs::class.java)
      val file = shareable(File(args.path))
      val uri = FileProvider.getUriForFile(activity, "${activity.packageName}.fileprovider", file)
      val view = Intent(Intent.ACTION_VIEW).apply {
        setDataAndType(uri, "application/pdf")
        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
      }
      activity.startActivity(view)
      invoke.resolve(JSObject().put("uri", uri.toString()))
    } catch (ex: ActivityNotFoundException) {
      invoke.reject("No PDF viewer is installed on this device")
    } catch (ex: Exception) {
      invoke.reject(ex.message ?: "Could not open the PDF")
    }
  }

  /** FileProvider only serves cacheDir (file_paths.xml); copy anything else in. */
  private fun shareable(file: File): File {
    val cache = activity.cacheDir.canonicalFile
    if (file.canonicalPath.startsWith(cache.path + File.separator)) return file
    val target = File(File(cache, "pdf").apply { mkdirs() }, file.name)
    file.copyTo(target, overwrite = true)
    return target
  }
}
