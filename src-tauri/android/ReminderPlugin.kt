package id.masrudex.desktop

import android.app.*
import android.content.*
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.provider.Settings
import app.tauri.annotation.*
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin
import org.json.JSONArray

private const val CHANNEL = "agenda"
private const val PERMISSION = "android.permission.POST_NOTIFICATIONS"

private object Agenda {
    fun manager(c: Context): NotificationManager {
        val nm = c.getSystemService(NotificationManager::class.java)
        if (Build.VERSION.SDK_INT >= 26 && nm.getNotificationChannel(CHANNEL) == null)
            nm.createNotificationChannel(NotificationChannel(CHANNEL, "Pengingat kuliah", NotificationManager.IMPORTANCE_DEFAULT))
        return nm
    }

    fun enabled(c: Context): Boolean {
        val nm = manager(c)
        return nm.areNotificationsEnabled() && (Build.VERSION.SDK_INT < 26 ||
            nm.getNotificationChannel(CHANNEL)?.importance != NotificationManager.IMPORTANCE_NONE)
    }

    private fun exact(am: AlarmManager) = Build.VERSION.SDK_INT < 31 || am.canScheduleExactAlarms()

    @Suppress("DEPRECATION")
    fun show(c: Context, text: String, id: Int): Boolean {
        if (!enabled(c)) return false
        val launch = c.packageManager.getLaunchIntentForPackage(c.packageName) ?: return false
        val builder = if (Build.VERSION.SDK_INT >= 26) Notification.Builder(c, CHANNEL) else Notification.Builder(c)
        val notification = builder.setSmallIcon(android.R.drawable.ic_popup_reminder)
            .setContentTitle("Mas Rudex").setContentText(text).setVisibility(Notification.VISIBILITY_PRIVATE)
            .setStyle(Notification.BigTextStyle().bigText(text)).setAutoCancel(true)
            .setContentIntent(PendingIntent.getActivity(c, 0, launch, PendingIntent.FLAG_IMMUTABLE))
            .build()
        return try { manager(c).notify(id, notification); true } catch (_: SecurityException) { false }
    }

    // Keep one immutable wake-up, never one alarm per task. The receiver runs
    // without starting the WebView. Re-read state on delivery to ignore stale intents.
    @Synchronized
    fun update(c: Context, replacement: JSONArray? = null): Map<String, Any> {
        val prefs = c.getSharedPreferences("agenda", Context.MODE_PRIVATE)
        val items = replacement ?: JSONArray(prefs.getString("queue", "[]") ?: "[]")
        val am = c.getSystemService(AlarmManager::class.java)
        val alarm = PendingIntent.getBroadcast(c, 0, Intent(c, AgendaReceiver::class.java), PendingIntent.FLAG_IMMUTABLE)
        val enabled = enabled(c)
        val now = System.currentTimeMillis()
        var due = 0
        while (due < items.length() && items.getJSONObject(due).getLong("at") * 1000 <= now) due++
        val future = if (due == 0) items else JSONArray().apply {
            for (i in due until items.length()) put(items.getJSONObject(i))
        }
        val queue = future.toString()
        if (queue != prefs.getString("queue", null)) {
            check(prefs.edit().putString("queue", queue).commit())
        }
        var precise = exact(am)
        if (!enabled || future.length() == 0) {
            am.cancel(alarm)
        } else {
            val time = future.getJSONObject(0).getLong("at") * 1000
            if (precise) try {
                am.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, time, alarm)
            } catch (_: SecurityException) { precise = false }
            if (!precise) am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, time, alarm)
        }
        if (enabled && due > 0) {
            val last = items.getJSONObject(due - 1)
            val at = last.getLong("at")
            if (now - at * 1000 < 3600000) {
                val message = if (due == 1) last.getString("text") else "$due pengingat telah tiba. Buka Mas Rudex."
                show(c, message, at.toInt())
            }
        }
        return mapOf("enabled" to enabled, "exact" to precise, "scheduled" to if (enabled) future.length() else 0, "total" to future.length())
    }
}

class AgendaReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val token = goAsync()
        Thread {
            try { Agenda.update(context.applicationContext) }
            catch (_: Exception) { /* The next app sync rebuilds the queue from SQLite. */ }
            finally { token.finish() }
        }.start()
    }
}

@TauriPlugin(permissions = [Permission(strings = [PERMISSION], alias = "post")])
class ReminderPlugin(private val host: Activity) : Plugin(host) {
    @Command
    fun schedule(invoke: Invoke) {
        Thread {
            try { invoke.resolveObject(Agenda.update(host, invoke.getArgs().getJSONArray("alarms"))) }
            catch (_: Exception) { invoke.reject("Jadwal Android belum tersimpan.") }
        }.start()
    }

    @Command
    fun test(invoke: Invoke) {
        if (Build.VERSION.SDK_INT >= 33 && host.checkSelfPermission(PERMISSION) != PackageManager.PERMISSION_GRANTED)
            requestPermissionForAlias("post", invoke, "afterPermission")
        else afterPermission(invoke)
    }

    @PermissionCallback
    fun afterPermission(invoke: Invoke) {
        invoke.resolveObject(Agenda.show(host, "Pengingat Mas Rudex aktif.", 0))
    }

    @Command
    fun settings(invoke: Invoke) {
        val intent = when {
            !Agenda.enabled(host) && Build.VERSION.SDK_INT >= 26 ->
                Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, host.packageName)
            Build.VERSION.SDK_INT >= 31 ->
                Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM, Uri.parse("package:" + host.packageName))
            else -> Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:" + host.packageName))
        }
        try { host.startActivity(intent); invoke.resolveObject(true) }
        catch (_: ActivityNotFoundException) { invoke.resolveObject(false) }
    }
}
