package dev.dioxus.main

import android.app.AlarmManager
import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Color
import android.net.Uri
import android.os.Bundle
import android.view.View
import android.widget.RemoteViews
import android.widget.RemoteViewsService
import io.github.opennet_sastra.opennet.R
import org.json.JSONObject
import java.util.concurrent.Executors

/** All providers share the :bg worker. A resize affects just that instance's
 * options, while a newer invalidation supersedes in-flight reads of this card. */
abstract class HomeWidget : AppWidgetProvider() {
    companion object {
        private const val REFRESH = "dev.dioxus.main.REFRESH_WIDGETS"
        private val worker = Executors.newSingleThreadExecutor()
        private val latest = mutableMapOf<ComponentName, Any>()

        /** One shared wake-up for every card that changes with the clock. It
         * is inexact on purpose: no permission, and a late delivery just
         * recomputes from the real time before arming the next one. */
        private fun usesClock(context: Context): Boolean {
            val manager = AppWidgetManager.getInstance(context)
            return listOf(ClassWidget::class.java, ListWidget::class.java, MessWidget::class.java)
                .any { manager.getAppWidgetIds(ComponentName(context, it)).isNotEmpty() }
        }

        fun arm(context: Context, atMs: Long?) {
            val alarms = context.getSystemService(AlarmManager::class.java) ?: return
            val wake = PendingIntent.getBroadcast(
                context, 1, Intent(REFRESH).setPackage(context.packageName),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
            val manager = AppWidgetManager.getInstance(context)
            if (atMs == null || !usesClock(context)) {
                alarms.cancel(wake)
            } else {
                alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, maxOf(atMs, System.currentTimeMillis() + 1_000), wake)
            }
        }
    }

    // Stop the shared wake-up once no clock card is left on any home screen.
    override fun onDisabled(context: Context) {
        val app = context.applicationContext
        if (!usesClock(app)) arm(app, null)
    }

    final override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            AppWidgetManager.ACTION_APPWIDGET_UPDATE,
            AppWidgetManager.ACTION_APPWIDGET_OPTIONS_CHANGED,
            AppWidgetManager.ACTION_APPWIDGET_RESTORED,
            Intent.ACTION_BOOT_COMPLETED, Intent.ACTION_MY_PACKAGE_REPLACED,
            Intent.ACTION_TIME_CHANGED, Intent.ACTION_TIMEZONE_CHANGED,
            REFRESH -> refresh(context.applicationContext, intent.getBooleanExtra("clear", false))
            else -> super.onReceive(context, intent)
        }
    }

    private fun refresh(context: Context, clear: Boolean) {
        val manager = AppWidgetManager.getInstance(context)
        val provider = ComponentName(context, javaClass)
        val ids = manager.getAppWidgetIds(provider)
        if (ids.isEmpty()) return
        fun publish(data: JSONObject?) {
            // Collection rows read this same object, so a header and its rows
            // always describe one snapshot.
            HomeSnapshot.current = data
            for (id in ids) {
                val options = manager.getAppWidgetOptions(id)
                manager.updateAppWidget(id, render(context, id, options, data))
            }
            afterPublish(manager, ids)
        }

        val ticket = Any()
        synchronized(latest) {
            latest[provider] = ticket
            // Blank the previous account before waiting for any queued work.
            if (clear) publish(null)
        }
        val pending = goAsync()
        worker.execute {
            try {
                if (synchronized(latest) { latest[provider] !== ticket }) return@execute
                val night = context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK
                // A failed read keeps the last good display. Only an explicit
                // signed-out snapshot, or `clear`, ever blanks a widget.
                val data = try {
                    JSONObject(NativeBg.widgets(context, night == Configuration.UI_MODE_NIGHT_YES))
                } catch (_: Exception) {
                    return@execute
                }
                synchronized(latest) {
                    if (latest[provider] === ticket) {
                        publish(data)
                        arm(context, if (data.has("next_at_ms") && !data.isNull("next_at_ms")) data.getLong("next_at_ms") else null)
                    }
                }
            } finally {
                pending.finish()
            }
        }
    }

    protected abstract fun render(context: Context, id: Int, options: Bundle, data: JSONObject?): RemoteViews

    /** Collection cards reload their rows here. */
    protected open fun afterPublish(manager: AppWidgetManager, ids: IntArray) {}

    /** Card height in portrait, where the launcher reports it as MAX_HEIGHT. */
    protected fun height(options: Bundle): Int =
        options.getInt(AppWidgetManager.OPTION_APPWIDGET_MAX_HEIGHT, 0).takeIf { it > 0 }
            ?: options.getInt(AppWidgetManager.OPTION_APPWIDGET_MIN_HEIGHT, 0).takeIf { it > 0 }
            ?: Int.MAX_VALUE

    /** The look every card with a header shares. */
    protected fun RemoteViews.header(colors: WidgetColors, title: String) {
        setInt(R.id.widget_bg, "setColorFilter", colors.surface)
        setInt(R.id.widget_logo, "setColorFilter", colors.primary)
        setInt(R.id.widget_divider, "setBackgroundColor", colors.border)
        setTextColor(R.id.widget_title, colors.emphasis)
        setTextViewText(R.id.widget_title, title)
    }

    /** Less padding above and below, for a card too short for its content. */
    protected fun RemoteViews.tighten(context: Context) {
        val dp = context.resources.displayMetrics.density
        setViewPadding(R.id.widget_content, (14 * dp).toInt(), (8 * dp).toInt(), (14 * dp).toInt(), (8 * dp).toInt())
    }

    /** Fill a scrolling list from [service]. The data URI keeps the launcher
     * from sharing one adapter between two cards. */
    protected fun RemoteViews.rows(context: Context, id: Int, list: Int, service: Class<*>, tap: String) {
        val intent = Intent(context, service).putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, id)
        intent.data = Uri.parse(intent.toUri(Intent.URI_INTENT_SCHEME))
        setRemoteAdapter(list, intent)
        setPendingIntentTemplate(list, open(context, tap))
    }

    protected fun open(context: Context, destination: String): PendingIntent {
        val intent = Intent(context, MainActivity::class.java)
            .setAction("dev.dioxus.main.OPEN.$destination")
            .putExtra("opennet_widget", destination)
            .addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP)
        return PendingIntent.getActivity(context, 0, intent, PendingIntent.FLAG_IMMUTABLE)
    }
}

/** Theme roles come directly from OpenNet's active Palette. */
class WidgetColors(private val context: Context, private val colors: JSONObject?) {
    private fun color(name: String, fallback: Int) =
        colors?.optString(name)?.takeIf { it.isNotEmpty() }?.let(Color::parseColor) ?: context.getColor(fallback)

    val surface = color("surface", R.color.widget_surface)
    val primary = color("primary", R.color.widget_primary)
    // Text-safe accent for titles and figures; icons and fills keep `primary`.
    // A snapshot without it (an older build) falls back to primary.
    val emphasis = if (colors?.optString("emphasis").isNullOrEmpty()) primary else color("emphasis", R.color.widget_primary)
    val text = color("text", R.color.widget_text)
    val muted = color("muted", R.color.widget_text_muted)
    val secondary = color("secondary", R.color.widget_text_muted)
    val border = color("border", R.color.widget_border)
}

class AttendanceWidget : HomeWidget() {
    private companion object {
        /** Below this height (dp, at normal text size) the figure shrinks to fit. */
        const val FULL_HEIGHT = 172
    }

    override fun render(context: Context, id: Int, options: Bundle, data: JSONObject?): RemoteViews {
        val small = options.getInt(AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH, 180) < 180
        val room = height(options) / maxOf(1f, context.resources.configuration.fontScale)
        val layout = when {
            small -> R.layout.widget_attendance_small
            room < FULL_HEIGHT -> R.layout.widget_attendance_short
            else -> R.layout.widget_attendance
        }
        val colors = WidgetColors(context, data?.optJSONObject("colors"))
        val card = data?.optJSONObject("attendance")
        val signedIn = data?.optBoolean("signed_in") == true
        return RemoteViews(context.packageName, layout).apply {
            setOnClickPendingIntent(R.id.widget_root, open(context, "attendance"))
            setTextColor(R.id.widget_updated, colors.secondary)
            setTextViewText(R.id.widget_percent, card?.getString("percent") ?: "—")
            setTextViewText(R.id.widget_updated, when {
                !signedIn -> "Tap to open app"
                card == null -> "Tap to sync"
                else -> card.getString("updated")
            })
            if (small) {
                setInt(R.id.widget_bg, "setColorFilter", colors.surface)
                setTextColor(R.id.widget_title, colors.secondary)
                setTextColor(R.id.widget_percent, colors.emphasis)
            } else {
                header(colors, "ATTENDANCE")
                if (room < 130) tighten(context)
                setViewVisibility(R.id.widget_updated, if (room < 110) View.GONE else View.VISIBLE)
                setInt(R.id.widget_icon, "setColorFilter", colors.primary)
                setTextColor(R.id.widget_percent, colors.text)
                setTextColor(R.id.widget_absent, colors.secondary)
                setTextViewText(R.id.widget_absent, when (val absent = card?.getInt("absent")) {
                    null -> if (signedIn) "Open app to sync" else "Login required"
                    1 -> "1 hour absent"
                    else -> "$absent hours absent"
                })
            }
        }
    }
}

class ClassWidget : HomeWidget() {
    private fun RemoteViews.show(view: Int, visible: Boolean) =
        setViewVisibility(view, if (visible) View.VISIBLE else View.GONE)

    override fun render(context: Context, id: Int, options: Bundle, data: JSONObject?): RemoteViews {
        val colors = WidgetColors(context, data?.optJSONObject("colors"))
        val card = data?.optJSONObject("timetable")
        val signedIn = data?.optBoolean("signed_in") == true
        val venue = card?.getString("venue").orEmpty()
        val next = card?.getString("next").orEmpty()
        // Everything fits from 170 dp. A shorter card gives up, in order: the
        // title's second line, some padding, the next class, the divider, the room.
        val room = height(options) / maxOf(1f, context.resources.configuration.fontScale)
        return RemoteViews(context.packageName, R.layout.widget_class).apply {
            setOnClickPendingIntent(R.id.widget_root, open(context, "timetable"))
            header(colors, card?.getString("header") ?: "TIMETABLE")
            setInt(R.id.widget_icon, "setColorFilter", colors.primary)
            setInt(R.id.widget_time_icon, "setColorFilter", colors.primary)
            setInt(R.id.widget_venue_icon, "setColorFilter", colors.primary)
            setTextColor(R.id.widget_class, when (card?.getString("tone")) {
                "accent" -> colors.emphasis
                "quiet" -> colors.secondary
                else -> colors.text
            })
            for (line in intArrayOf(R.id.widget_time, R.id.widget_venue, R.id.widget_next)) {
                setTextColor(line, colors.secondary)
            }
            setTextViewText(R.id.widget_class, card?.getString("title") ?: if (signedIn) "No Data" else "Login Required")
            setTextViewText(R.id.widget_time, card?.getString("time") ?: if (signedIn) "Open app to sync" else "Open app to sign in")
            setTextViewText(R.id.widget_venue, venue)
            setTextViewText(R.id.widget_next, next)
            setInt(R.id.widget_class, "setMaxLines", if (room >= 170) 2 else 1)
            if (room < 150) tighten(context)
            show(R.id.widget_next, next.isNotEmpty() && room >= 134)
            show(R.id.widget_divider, room >= 119)
            show(R.id.widget_venue_row, venue.isNotEmpty() && room >= 98)
        }
    }
}

/** The last display-only snapshot, shared by providers and list services. Both
 * run in :bg. It is replaced, or cleared on an account change, with every
 * publish; a service that finds it empty reads a fresh one itself. */
object HomeSnapshot {
    @Volatile var current: JSONObject? = null

    fun load(context: Context): JSONObject? = current ?: try {
        val night = context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK
        JSONObject(NativeBg.widgets(context, night == Configuration.UI_MODE_NIGHT_YES))
    } catch (_: Exception) {
        null
    }
}

class ListWidget : HomeWidget() {
    override fun render(context: Context, id: Int, options: Bundle, data: JSONObject?): RemoteViews {
        val colors = WidgetColors(context, data?.optJSONObject("colors"))
        val card = data?.optJSONObject("list")
        val signedIn = data?.optBoolean("signed_in") == true
        val (emoji, title, subtitle) = when {
            card != null -> card.optJSONObject("empty").let {
                listOf(it?.getString("emoji").orEmpty(), it?.getString("title").orEmpty(), it?.getString("subtitle").orEmpty())
            }
            !signedIn -> listOf("\uD83D\uDD12", "Not logged in", "Open app to sign in")
            else -> listOf("\uD83D\uDCC5", "No timetable yet", "Open app to sync")
        }
        return RemoteViews(context.packageName, R.layout.widget_list).apply {
            setOnClickPendingIntent(R.id.widget_root, open(context, "timetable"))
            header(colors, card?.getString("header") ?: if (signedIn) "TIMETABLE" else "Login Required")
            rows(context, id, R.id.widget_list, ListService::class.java, "timetable")
            setEmptyView(R.id.widget_list, R.id.widget_empty)
            setTextColor(R.id.widget_empty_title, colors.text)
            setTextColor(R.id.widget_empty_subtitle, colors.secondary)
            setTextViewText(R.id.widget_empty_emoji, emoji)
            setTextViewText(R.id.widget_empty_title, title)
            setTextViewText(R.id.widget_empty_subtitle, subtitle)
        }
    }

    override fun afterPublish(manager: AppWidgetManager, ids: IntArray) {
        manager.notifyAppWidgetViewDataChanged(ids, R.id.widget_list)
    }
}

/** The meal being served, from the campus clock, as a scrolling list of
 * dishes. From 280 dp wide they run in two columns. */
class MessWidget : HomeWidget() {
    override fun render(context: Context, id: Int, options: Bundle, data: JSONObject?): RemoteViews {
        val colors = WidgetColors(context, data?.optJSONObject("colors"))
        val card = data?.optJSONObject("mess")
        val signedIn = data?.optBoolean("signed_in") == true
        val wide = options.getInt(AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH, 180) >= 280
        val tap = card?.getString("tap") ?: "home"
        return RemoteViews(context.packageName, if (wide) R.layout.widget_mess_wide else R.layout.widget_mess).apply {
            setOnClickPendingIntent(R.id.widget_root, open(context, tap))
            header(colors, card?.getString("title")?.uppercase() ?: if (signedIn) "MESS MENU" else "Login Required")
            setInt(R.id.widget_icon, "setColorFilter", colors.primary)
            rows(context, id, R.id.widget_items, MessService::class.java, tap)
        }
    }

    override fun afterPublish(manager: AppWidgetManager, ids: IntArray) {
        manager.notifyAppWidgetViewDataChanged(ids, R.id.widget_items)
    }
}

class ListService : RemoteViewsService() {
    override fun onGetViewFactory(intent: Intent): RemoteViewsFactory = ListRows(applicationContext)
}

class MessService : RemoteViewsService() {
    override fun onGetViewFactory(intent: Intent): RemoteViewsFactory = MessRows(applicationContext)
}

/** Rows and colors of a scrolling card, always from one snapshot. */
private abstract class Rows<T>(protected val context: Context) : RemoteViewsService.RemoteViewsFactory {
    private var rows = emptyList<T>()
    private var colors = WidgetColors(context, null)

    protected abstract fun read(data: JSONObject?): List<T>
    protected abstract fun view(row: T, colors: WidgetColors): RemoteViews

    override fun onCreate() {}

    // Runs off the main thread.
    override fun onDataSetChanged() {
        val data = HomeSnapshot.load(context)
        rows = read(data)
        colors = WidgetColors(context, data?.optJSONObject("colors"))
    }

    override fun getCount() = rows.size
    override fun getViewAt(position: Int): RemoteViews? = rows.getOrNull(position)?.let { view(it, colors) }
    override fun getLoadingView(): RemoteViews? = null
    override fun getViewTypeCount() = 1
    override fun getItemId(position: Int) = position.toLong()
    override fun hasStableIds() = false
    override fun onDestroy() {}
}

private class ListRows(context: Context) : Rows<JSONObject>(context) {
    override fun read(data: JSONObject?): List<JSONObject> {
        val rows = data?.optJSONObject("list")?.optJSONArray("rows") ?: return emptyList()
        return List(rows.length()) { rows.getJSONObject(it) }
    }

    override fun view(row: JSONObject, colors: WidgetColors) =
        RemoteViews(context.packageName, R.layout.widget_list_row).apply {
            setInt(R.id.row_accent, "setColorFilter", colors.primary)
            setTextViewText(R.id.row_start, row.getString("start"))
            setTextViewText(R.id.row_end, row.getString("end"))
            setTextViewText(R.id.row_title, row.getString("title"))
            setTextViewText(R.id.row_detail, row.getString("detail"))
            setTextColor(R.id.row_start, colors.text)
            setTextColor(R.id.row_end, colors.secondary)
            setTextColor(R.id.row_title, colors.text)
            setTextColor(R.id.row_detail, colors.secondary)
            setOnClickFillInIntent(R.id.row_root, Intent())
        }
}

/** One dish per row, then the day's special. A card without a menu says why
 * in a single row. */
private class MessRows(context: Context) : Rows<String>(context) {
    override fun read(data: JSONObject?): List<String> {
        val card = data?.optJSONObject("mess")
            ?: return listOf(if (data?.optBoolean("signed_in") == true) "Open app to load the menu" else "Open app to sign in")
        val items = card.getJSONArray("items")
        if (items.length() == 0) return listOf(card.getString("message"))
        val special = card.getString("special")
        return List(items.length()) { items.getString(it) } + listOf(special).filter { it.isNotEmpty() }
    }

    override fun view(row: String, colors: WidgetColors) =
        RemoteViews(context.packageName, R.layout.widget_mess_row).apply {
            // The accent at 40% opacity.
            setInt(R.id.row_accent, "setColorFilter", (colors.primary and 0x00FFFFFF) or 0x66000000)
            setTextViewText(R.id.row_title, row)
            setTextColor(R.id.row_title, colors.text)
            setOnClickFillInIntent(R.id.row_root, Intent())
        }
}
