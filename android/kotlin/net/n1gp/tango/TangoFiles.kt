// (android.app.Fragment is deprecated and still in every Android: it hears an activity's result without more of
// AndroidX.)
@file:Suppress("DEPRECATION", "OVERRIDE_DEPRECATION")

package net.n1gp.tango

import android.app.Activity
import android.app.Fragment
import android.content.ActivityNotFoundException
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.provider.OpenableColumns
import android.util.Log
import androidx.core.content.FileProvider
import java.io.File
import java.io.IOException

/**
 * What the app asks of Android (tango/src/phone/android.rs calls the companion's functions, and hears `read` and
 * `done`): the system's file picker and save dialog, each started by a fragment that hears its result; the clipboard;
 * and a web page.
 */
class TangoFiles : Fragment() {
    /** The picker's request; or, with a [source], the file to save. */
    private var request = 0L
    private var source: String? = null

    companion object {
        private const val TAG = "tango"

        /** One of the files picked. */
        @JvmStatic external fun read(request: Long, name: String, bytes: ByteArray)

        /** Every file picked was read; or none was picked. */
        @JvmStatic external fun done(request: Long)

        @JvmStatic
        fun open(activity: Activity, request: Long) = start(activity, request, null)

        /** The file at [source] saved where the player says, then removed. */
        @JvmStatic
        fun save(activity: Activity, source: String) = start(activity, 0, source)

        @JvmStatic
        fun copyText(activity: Activity, text: String) = copy(activity) { ClipData.newPlainText("Tango", text) }

        @JvmStatic
        fun copyImage(activity: Activity, file: String) = copy(activity) {
            val uri = FileProvider.getUriForFile(activity, "${activity.packageName}.files", File(file))
            ClipData.newUri(activity.contentResolver, "Tango", uri)
        }

        @JvmStatic
        fun openUrl(activity: Activity, url: String) = activity.runOnUiThread {
            try {
                activity.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
            } catch (e: ActivityNotFoundException) {
                Log.w(TAG, "opening $url: $e")
            }
        }

        private fun copy(activity: Activity, clip: () -> ClipData) = activity.runOnUiThread {
            (activity.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager).setPrimaryClip(clip())
        }

        private fun start(activity: Activity, request: Long, source: String?) = activity.runOnUiThread {
            val fragment = TangoFiles()
            fragment.request = request
            fragment.source = source
            activity.fragmentManager.beginTransaction().add(fragment, "tango-files-$request").commitAllowingStateLoss()
        }

        private fun nameOf(context: Context, uri: Uri): String {
            context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { rows ->
                if (rows.moveToFirst()) rows.getString(0)?.let { return it }
            }
            return uri.lastPathSegment ?: ""
        }
    }

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        // (Made again with the activity: the system's dialog is up already, and its result comes here.)
        if (state != null) {
            request = state.getLong("request")
            source = state.getString("source")
            return
        }
        val saving = source
        val intent = if (saving == null) {
            Intent(Intent.ACTION_OPEN_DOCUMENT).putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true).setType("*/*")
        } else {
            Intent(Intent.ACTION_CREATE_DOCUMENT).putExtra(Intent.EXTRA_TITLE, File(saving).name)
                .setType(if (saving.endsWith(".mp4")) "video/mp4" else "application/octet-stream")
        }
        startActivityForResult(intent.addCategory(Intent.CATEGORY_OPENABLE), 0)
    }

    override fun onSaveInstanceState(state: Bundle) {
        super.onSaveInstanceState(state)
        state.putLong("request", request)
        state.putString("source", source)
    }

    override fun onActivityResult(code: Int, result: Int, data: Intent?) {
        val context = activity.applicationContext
        fragmentManager.beginTransaction().remove(this).commitAllowingStateLoss()
        val many = data?.clipData
        val chosen = when {
            result != Activity.RESULT_OK -> emptyList()
            many != null -> List(many.itemCount) { many.getItemAt(it).uri }
            else -> listOfNotNull(data?.data)
        }
        val (request, source) = request to source
        Thread({
            if (source == null) open(context, request, chosen) else save(context, File(source), chosen.firstOrNull())
        }, "tango-files").start()
    }

    private fun open(context: Context, request: Long, chosen: List<Uri>) {
        for (uri in chosen) {
            try {
                val bytes = context.contentResolver.openInputStream(uri)?.use { it.readBytes() }
                if (bytes != null) read(request, nameOf(context, uri), bytes)
            } catch (e: IOException) {
                Log.w(TAG, "reading $uri: $e")
            }
        }
        done(request)
    }

    private fun save(context: Context, from: File, to: Uri?) {
        try {
            if (to != null) {
                context.contentResolver.openOutputStream(to)?.use { out -> from.inputStream().use { it.copyTo(out) } }
            }
        } catch (e: IOException) {
            Log.w(TAG, "saving $from: $e")
        }
        from.delete()
    }
}
