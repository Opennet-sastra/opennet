package dev.dioxus.main

import android.app.AlarmManager
import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.Typeface
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.util.SizeF
import android.util.TypedValue
import android.view.View
import android.widget.RemoteViews
import android.widget.RemoteViewsService
import io.github.opennet_sastra.opennet.R
import org.json.JSONObject
import java.util.concurrent.Executors
import kotlin.math.cos
import kotlin.math.min
import kotlin.math.sin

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
                manager.updateAppWidget(id, views(context, id, options, data))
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

    /** The space one copy of a card gets, in dp. [tw] and [th] shrink as the
     * phone's text size grows, so layouts chosen by them always fit their text. */
    protected class Room(val w: Int, val h: Int, scale: Float) {
        val tw = (w / maxOf(1f, scale)).toInt()
        val th = (h / maxOf(1f, scale)).toInt()
    }

    protected abstract fun render(context: Context, id: Int, room: Room, data: JSONObject?): RemoteViews

    /** One layout per size the launcher may show this card at (portrait,
     * landscape, folded, unfolded). It picks between them without asking us. */
    private fun views(context: Context, id: Int, options: Bundle, data: JSONObject?): RemoteViews {
        val scale = context.resources.configuration.fontScale
        // No card is ever this small; a bitmap for a zero-sized one would crash.
        fun at(w: Int, h: Int) = render(context, id, Room(maxOf(w, 80), maxOf(h, 60), scale), data)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            @Suppress("DEPRECATION")
            val sizes = options.getParcelableArrayList<SizeF>(AppWidgetManager.OPTION_APPWIDGET_SIZES).orEmpty()
            // RemoteViews takes at most 16 sizes.
            if (sizes.isNotEmpty()) {
                return RemoteViews(sizes.take(16).associateWith { at(it.width.toInt(), it.height.toInt()) })
            }
        }
        fun side(name: String) = options.getInt(name, 0).takeIf { it > 0 } ?: 180
        // Before Android 12: portrait is the narrow, tall end of the range.
        return RemoteViews(
            at(side(AppWidgetManager.OPTION_APPWIDGET_MAX_WIDTH), side(AppWidgetManager.OPTION_APPWIDGET_MIN_HEIGHT)),
            at(side(AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH), side(AppWidgetManager.OPTION_APPWIDGET_MAX_HEIGHT)),
        )
    }

    /** Collection cards reload their rows here. */
    protected open fun afterPublish(manager: AppWidgetManager, ids: IntArray) {}

    protected fun RemoteViews.show(view: Int, visible: Boolean) =
        setViewVisibility(view, if (visible) View.VISIBLE else View.GONE)

    protected fun RemoteViews.text(view: Int, text: String, color: Int) {
        setTextViewText(view, text)
        setTextColor(view, color)
    }

    /** The surface and mark every card shares. */
    protected fun RemoteViews.base(colors: WidgetColors) {
        setInt(R.id.widget_bg, "setColorFilter", colors.surface)
        setInt(R.id.widget_logo, "setColorFilter", colors.primary)
    }

    /** A scrolling card's heading: what it shows, then a quiet detail, over a
     * hairline. */
    protected fun RemoteViews.heading(colors: WidgetColors, title: String, detail: String) {
        setInt(R.id.widget_divider, "setColorFilter", colors.faint)
        text(R.id.widget_title, title, colors.emphasis)
        text(R.id.widget_sub, detail, colors.secondary)
    }

    /** What a scrolling card says when it has no rows. */
    protected fun RemoteViews.empty(list: Int, colors: WidgetColors, room: Room, emoji: String, title: String, subtitle: String) {
        setEmptyView(list, R.id.widget_empty)
        setTextViewText(R.id.widget_empty_emoji, emoji)
        text(R.id.widget_empty_title, title, colors.text)
        text(R.id.widget_empty_subtitle, subtitle, colors.secondary)
        show(R.id.widget_empty_emoji, room.th >= 150)
        show(R.id.widget_empty_subtitle, subtitle.isNotEmpty())
    }

    /** Less padding above and below, for a card too short for its content. */
    protected fun RemoteViews.tighten(context: Context, sides: Int = 14) {
        val dp = context.resources.displayMetrics.density
        setViewPadding(R.id.widget_content, (sides * dp).toInt(), (8 * dp).toInt(), (sides * dp).toInt(), (8 * dp).toInt())
    }

    /** Fill a scrolling list with [rows].
     *
     * From Android 12 every row travels with the card, so the launcher can
     * scroll without us. Before that it asks [service] for each row, which
     * leaves the list blank whenever the phone has stopped our process. [font]
     * is the pair [rows] was made with. */
    protected fun RemoteViews.rows(
        context: Context, id: Int, list: Int, data: JSONObject?, font: String, rows: Rows<*>, service: Class<*>, tap: String, vararg flags: Pair<String, Boolean>,
    ) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            val items = RemoteViews.RemoteCollectionItems.Builder().setHasStableIds(false).setViewTypeCount(Rows.VIEW_TYPES)
            rows.all(data).forEachIndexed { at, row -> items.addItem(at.toLong(), row) }
            setRemoteAdapter(list, items.build())
        } else {
            val intent = Intent(context, service).putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, id)
            for ((name, value) in flags) intent.putExtra(name, value)
            // A new font is a new adapter: the launcher caches row view types.
            intent.putExtra(Rows.FONT, font)
            // The data URI, which carries the flags and font too, keeps the launcher
            // from sharing one adapter between two cards or between two sizes
            // that show different rows.
            intent.data = Uri.parse(intent.toUri(Intent.URI_INTENT_SCHEME))
            setRemoteAdapter(list, intent)
        }
        setPendingIntentTemplate(list, open(context, tap))
    }

    /** Has the launcher ask for rows again. Not needed when they came with the card. */
    protected fun reload(manager: AppWidgetManager, ids: IntArray, list: Int) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) manager.notifyAppWidgetViewDataChanged(ids, list)
    }

    protected fun open(context: Context, destination: String): PendingIntent {
        val intent = Intent(context, AppActivity::class.java)
            .setAction("dev.dioxus.main.OPEN.$destination")
            .putExtra("opennet_widget", destination)
            .addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP)
        return PendingIntent.getActivity(context, 0, intent, PendingIntent.FLAG_IMMUTABLE)
    }
}

/** The layouts and fonts of one font pair, named statically so R8 keeps them.
 * tools/android-stage.sh writes the suffixed layouts. */
class WidgetLayouts(
    val displayFont: Int, val textFont: Int,
    val attendance: Int,
    val attendanceSmall: Int,
    val attendanceWide: Int,
    val classCard: Int,
    val list: Int,
    val listRow: Int,
    val listLine: Int,
    val mess: Int,
    val messWide: Int,
    val messFull: Int,
    val messRow: Int,
) {
    companion object {
        private val urbanist = WidgetLayouts(
            R.font.widget_urbanist_display,
            R.font.widget_urbanist_text,
            R.layout.widget_attendance,
            R.layout.widget_attendance_small,
            R.layout.widget_attendance_wide,
            R.layout.widget_class,
            R.layout.widget_list,
            R.layout.widget_list_row,
            R.layout.widget_list_line,
            R.layout.widget_mess,
            R.layout.widget_mess_wide,
            R.layout.widget_mess_full,
            R.layout.widget_mess_row,
        )

        /** The set for the snapshot's font id. An unknown or missing id, and
         * any phone before API 26, gets the original layouts. */
        fun of(font: String?) = if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) urbanist else when (font) {
            "inter" -> WidgetLayouts(
                R.font.widget_inter_display,
                R.font.widget_inter_text,
                R.layout.widget_attendance_inter,
                R.layout.widget_attendance_small_inter,
                R.layout.widget_attendance_wide_inter,
                R.layout.widget_class_inter,
                R.layout.widget_list_inter,
                R.layout.widget_list_row_inter,
                R.layout.widget_list_line_inter,
                R.layout.widget_mess_inter,
                R.layout.widget_mess_wide_inter,
                R.layout.widget_mess_full_inter,
                R.layout.widget_mess_row_inter,
            )
            "barlow" -> WidgetLayouts(
                R.font.widget_barlow_display,
                R.font.widget_dm_sans_text,
                R.layout.widget_attendance_barlow,
                R.layout.widget_attendance_small_barlow,
                R.layout.widget_attendance_wide_barlow,
                R.layout.widget_class_barlow,
                R.layout.widget_list_barlow,
                R.layout.widget_list_row_barlow,
                R.layout.widget_list_line_barlow,
                R.layout.widget_mess_barlow,
                R.layout.widget_mess_wide_barlow,
                R.layout.widget_mess_full_barlow,
                R.layout.widget_mess_row_barlow,
            )
            "dm_sans" -> WidgetLayouts(
                R.font.widget_dm_sans_display,
                R.font.widget_dm_sans_text,
                R.layout.widget_attendance_dm_sans,
                R.layout.widget_attendance_small_dm_sans,
                R.layout.widget_attendance_wide_dm_sans,
                R.layout.widget_class_dm_sans,
                R.layout.widget_list_dm_sans,
                R.layout.widget_list_row_dm_sans,
                R.layout.widget_list_line_dm_sans,
                R.layout.widget_mess_dm_sans,
                R.layout.widget_mess_wide_dm_sans,
                R.layout.widget_mess_full_dm_sans,
                R.layout.widget_mess_row_dm_sans,
            )
            "manrope" -> WidgetLayouts(
                R.font.widget_manrope_display,
                R.font.widget_manrope_text,
                R.layout.widget_attendance_manrope,
                R.layout.widget_attendance_small_manrope,
                R.layout.widget_attendance_wide_manrope,
                R.layout.widget_class_manrope,
                R.layout.widget_list_manrope,
                R.layout.widget_list_row_manrope,
                R.layout.widget_list_line_manrope,
                R.layout.widget_mess_manrope,
                R.layout.widget_mess_wide_manrope,
                R.layout.widget_mess_full_manrope,
                R.layout.widget_mess_row_manrope,
            )
            "geist" -> WidgetLayouts(
                R.font.widget_geist_display,
                R.font.widget_geist_text,
                R.layout.widget_attendance_geist,
                R.layout.widget_attendance_small_geist,
                R.layout.widget_attendance_wide_geist,
                R.layout.widget_class_geist,
                R.layout.widget_list_geist,
                R.layout.widget_list_row_geist,
                R.layout.widget_list_line_geist,
                R.layout.widget_mess_geist,
                R.layout.widget_mess_wide_geist,
                R.layout.widget_mess_full_geist,
                R.layout.widget_mess_row_geist,
            )
            "space_grotesk" -> WidgetLayouts(
                R.font.widget_space_grotesk_display,
                R.font.widget_space_grotesk_text,
                R.layout.widget_attendance_space_grotesk,
                R.layout.widget_attendance_small_space_grotesk,
                R.layout.widget_attendance_wide_space_grotesk,
                R.layout.widget_class_space_grotesk,
                R.layout.widget_list_space_grotesk,
                R.layout.widget_list_row_space_grotesk,
                R.layout.widget_list_line_space_grotesk,
                R.layout.widget_mess_space_grotesk,
                R.layout.widget_mess_wide_space_grotesk,
                R.layout.widget_mess_full_space_grotesk,
                R.layout.widget_mess_row_space_grotesk,
            )
            "serif" -> WidgetLayouts(
                R.font.widget_serif_display,
                R.font.widget_dm_sans_text,
                R.layout.widget_attendance_serif,
                R.layout.widget_attendance_small_serif,
                R.layout.widget_attendance_wide_serif,
                R.layout.widget_class_serif,
                R.layout.widget_list_serif,
                R.layout.widget_list_row_serif,
                R.layout.widget_list_line_serif,
                R.layout.widget_mess_serif,
                R.layout.widget_mess_wide_serif,
                R.layout.widget_mess_full_serif,
                R.layout.widget_mess_row_serif,
            )
            else -> urbanist
        }
    }
}

/** The face itself, for measuring text. Before API 26 the cards use the system
 * font, and so does the measure. */
private fun face(context: Context, font: Int): Typeface =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) context.resources.getFont(font) else Typeface.DEFAULT_BOLD

private fun measure(text: String, size: Float, typeface: Typeface) =
    Paint().also { it.typeface = typeface; it.textSize = size }.measureText(text)

/** Theme roles come directly from OpenNet's active Palette. */
class WidgetColors(private val context: Context, private val colors: JSONObject?) {
    private fun color(name: String, fallback: Int) =
        colors?.optString(name)?.takeIf { it.isNotEmpty() }?.let(Color::parseColor) ?: context.getColor(fallback)

    val surface = color("surface", R.color.widget_surface)
    val primary = color("primary", R.color.widget_primary)
    // Text-safe accent for labels; icons and fills keep `primary`.
    // A snapshot without it (an older build) falls back to primary.
    val emphasis = if (colors?.optString("emphasis").isNullOrEmpty()) primary else color("emphasis", R.color.widget_primary)
    val text = color("text", R.color.widget_text)
    val secondary = color("secondary", R.color.widget_text_muted)
    // An older snapshot has no danger colour; the text still says "Below".
    val danger = if (colors?.optString("danger").isNullOrEmpty()) primary else color("danger", R.color.widget_primary)

    /** The accent washed into the surface: the one thing to look at. */
    val tint = over(primary, 0.14f)
    /** The same for neutral shapes: gauge tracks, strips and quiet pills. */
    val faint = over(text, 0.08f)

    /** Row bars: the accent for what is ahead, neutral for breaks and what is
     * done. Only the class that is on gets `primary` in full. */
    val soft = over(primary, 0.45f)
    val quiet = over(text, 0.2f)

    /** The active font pair's layouts. */
    val layouts = WidgetLayouts.of(colors?.optString("font"))

    /** [color] at [alpha] over the surface, as one opaque colour, because a
     * colour filter on an opaque shape would blend with the shape instead. */
    private fun over(color: Int, alpha: Float): Int {
        fun mix(a: Int, b: Int) = (a * alpha + b * (1 - alpha)).toInt()
        return Color.rgb(
            mix(Color.red(color), Color.red(surface)),
            mix(Color.green(color), Color.green(surface)),
            mix(Color.blue(color), Color.blue(surface)),
        )
    }
}

/** Attendance against the student's target. The notch marks the target. */
private class Gauge(private val context: Context, private val colors: WidgetColors, card: JSONObject?) {
    private val dp = context.resources.displayMetrics.density
    private val part = (card?.optDouble("fill", 0.0) ?: 0.0).toFloat().coerceIn(0f, 100f) / 100
    private val target = card?.optInt("target", 0)?.takeIf { it in 1..99 }?.let { it / 100f }
    private val fill = if (card?.optBoolean("below") == true) colors.danger else colors.primary

    private fun paint(color: Int, width: Float, cap: Paint.Cap) = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = width
        strokeCap = cap
        this.color = color
    }

    /** An open ring [radius] dp from its centre to its outer edge. */
    fun ring(radius: Float): Bitmap {
        val r = radius * dp
        val stroke = r * STROKE
        val mid = r - stroke / 2
        val bitmap = Bitmap.createBitmap((2 * r).toInt(), (r * HEIGHT).toInt(), Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bitmap)
        val box = RectF(r - mid, r - mid, r + mid, r + mid)
        canvas.drawArc(box, START, SWEEP, false, paint(colors.faint, stroke, Paint.Cap.ROUND))
        if (part > 0) canvas.drawArc(box, START, SWEEP * part, false, paint(fill, stroke, Paint.Cap.ROUND))
        target?.let {
            val angle = Math.toRadians((START + SWEEP * it).toDouble())
            val (x, y) = cos(angle).toFloat() to sin(angle).toFloat()
            val (inner, outer) = r - stroke - dp to r + dp
            canvas.drawLine(r + inner * x, r + inner * y, r + outer * x, r + outer * y, paint(colors.surface, 2.5f * dp, Paint.Cap.BUTT))
        }
        return bitmap
    }

    /** The same reading as a straight bar, [width] dp long. */
    fun bar(width: Int): Bitmap {
        val stroke = 8 * dp
        val bitmap = Bitmap.createBitmap((width * dp).toInt(), stroke.toInt(), Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bitmap)
        val y = stroke / 2
        val length = bitmap.width - stroke
        canvas.drawLine(y, y, y + length, y, paint(colors.faint, stroke, Paint.Cap.ROUND))
        if (part > 0) canvas.drawLine(y, y, y + length * part, y, paint(fill, stroke, Paint.Cap.ROUND))
        target?.let {
            val x = y + length * it
            canvas.drawLine(x, 0f, x, stroke, paint(colors.surface, 2.5f * dp, Paint.Cap.BUTT))
        }
        return bitmap
    }

    /** The largest size, in pixels, at which [text] is at most [width] dp wide. */
    fun fit(text: String, width: Float, max: Float): Float {
        val one = measure(text, 100f, face(context, colors.layouts.displayFont)) / 100
        return min(max * dp, width * dp / one)
    }

    companion object {
        private const val START = 150f
        private const val SWEEP = 240f
        private const val STROKE = 0.17f
        /** Ring height as a share of its radius: the arc ends below the centre. */
        const val HEIGHT = 1.55f
    }
}

/** A ring with the figure inside; beside its text on a wide card, and a
 * straight bar where a ring would be too small to read. */
class AttendanceWidget : HomeWidget() {
    override fun render(context: Context, id: Int, room: Room, data: JSONObject?): RemoteViews {
        val colors = WidgetColors(context, data?.optJSONObject("colors"))
        val card = data?.optJSONObject("attendance")
        val signedIn = data?.optBoolean("signed_in") == true
        val gauge = Gauge(context, colors, card)
        val percent = card?.getString("percent")?.takeIf { it != "-" } ?: "—"
        // Two lines of text and the heading take this much of a tall card.
        val scale = room.h.toFloat() / maxOf(1, room.th)
        val tall = min((room.w - 28) / 2f, (room.h - 34 - 54 * scale) / Gauge.HEIGHT)
        val beside = min(room.w * 0.24f, (room.h - 28) / Gauge.HEIGHT)
        val wide = room.tw >= 230 && room.th >= 110 && beside >= tall * 0.8f
        val radius = if (wide) beside else tall
        val small = radius < 44
        val layout = when {
            small -> colors.layouts.attendanceSmall
            wide -> colors.layouts.attendanceWide
            else -> colors.layouts.attendance
        }
        val absent = when (val hours = card?.getInt("absent")) {
            null -> if (signedIn) "Open the app to sync" else "Open the app to sign in"
            0 -> if (percent == "—") "No classes yet" else "0 hours absent"
            1 -> "1 hour absent"
            else -> "$hours hours absent"
        }
        val below = card?.optBoolean("below") == true
        return RemoteViews(context.packageName, layout).apply {
            setOnClickPendingIntent(R.id.widget_root, open(context, "attendance"))
            base(colors)
            text(R.id.widget_title, "Attendance", colors.emphasis)
            text(R.id.widget_percent, percent, colors.text)
            // Falling short is said in words too, never by colour alone.
            val short = "Below ${card?.optInt("target")}%"
            val line = when {
                below && !small && wide -> short
                below -> "$short · ${card?.getInt("absent")} h" + if (room.tw < 190) "" else " absent"
                percent != "—" && (room.tw < 130 || wide && room.tw - 2 * radius * room.tw / room.w < 170) -> "${card?.getInt("absent")} h absent"
                else -> absent
            }
            text(R.id.widget_absent, line, if (small) colors.secondary else colors.text)
            if (small) {
                val width = room.w - 28
                setImageViewBitmap(R.id.widget_gauge, gauge.bar(width))
                setTextViewTextSize(R.id.widget_percent, TypedValue.COMPLEX_UNIT_PX, gauge.fit(percent, width.toFloat(), 32f))
                if (room.th < 122) tighten(context)
                show(R.id.widget_header, room.th >= 108)
            } else {
                setImageViewBitmap(R.id.widget_gauge, gauge.ring(radius))
                setTextViewTextSize(R.id.widget_percent, TypedValue.COMPLEX_UNIT_PX, gauge.fit(percent, radius * 1.42f, radius * 0.5f))
                // The arc's centre sits below the middle of its open box.
                val drop = (radius * 0.45f * context.resources.displayMetrics.density).toInt()
                setViewPadding(R.id.widget_percent, 0, drop, 0, 0)
                val updated = card?.getString("updated").orEmpty()
                text(R.id.widget_updated, if (below && wide) "$absent\n$updated" else updated, colors.secondary)
            }
        }
    }
}

class ClassWidget : HomeWidget() {
    override fun render(context: Context, id: Int, room: Room, data: JSONObject?): RemoteViews {
        val colors = WidgetColors(context, data?.optJSONObject("colors"))
        val card = data?.optJSONObject("timetable")
        val signedIn = data?.optBoolean("signed_in") == true
        fun field(name: String) = card?.optString(name).orEmpty()
        val (time, venue, next) = listOf(field("time"), field("venue"), field("next"))
        val label = field("label")
        val title = card?.getString("title") ?: if (signedIn) "No timetable yet" else "Not signed in"
        val note = if (card != null) field("note") else if (signedIn) "Open the app to sync" else "Open the app to sign in"

        // Inside the padding, the pill, one title line and one detail line need
        // 75 dp of text height. What is left goes, in order, to the room, the
        // next class, then a second title line.
        val big = room.tw >= 230 && room.th >= 210
        fun inside(padding: Int) = ((room.h - padding) * room.th / maxOf(1, room.h)) - (if (big) 81 else 75)
        val tight = inside(28) < 0
        var left = inside(if (tight) 16 else 28)
        val header = left >= 0
        if (!header) left += 26
        fun take(dp: Int, wanted: Boolean = true) = (wanted && left >= dp).also { if (it) left -= dp }
        // A name too long for one line goes before a room too long for its own.
        val size = if (big) 24 else if (room.tw < 200) 17 else 20
        val long = measure(title, size.toFloat(), face(context, colors.layouts.displayFont)) > room.tw - 28
        val body = face(context, colors.layouts.textFont)
        // 52 dp is the two icons and their gaps.
        val beside = venue.isNotEmpty() && time.isNotEmpty() && measure(time, 13f, body) + measure(venue, 13f, body) + 52 <= room.tw - 28
        val below = take(20, venue.isNotEmpty() && !beside && !(long && time.isNotEmpty() && room.tw in 200 until 300))
        // With no line of its own, a long room is cut short rather than lost.
        val side = beside || (venue.isNotEmpty() && !below && room.tw >= 200)
        // On a narrow card the time goes above the name, so neither is cut.
        val stacked = room.tw < 300
        val strip = take(if (stacked) 52 else 40, next.isNotEmpty())
        val line = !strip && take(20, next.isNotEmpty())
        val lines = if (take(if (big) 30 else 24)) 2 else 1

        return RemoteViews(context.packageName, colors.layouts.classCard).apply {
            setOnClickPendingIntent(R.id.widget_root, open(context, "timetable"))
            base(colors)
            if (tight) tighten(context)
            show(R.id.widget_header, header)
            show(R.id.widget_pill, label.isNotEmpty())
            // Only a class that is on, or about to be, gets the accent.
            val live = label == "Now" || label == "Up next"
            setInt(R.id.widget_pill_bg, "setColorFilter", if (live) colors.tint else colors.faint)
            text(R.id.widget_label, label, if (live) colors.emphasis else colors.secondary)
            text(R.id.widget_title, if (room.tw < 190 && label.isNotEmpty()) "" else field("header").ifEmpty { "Timetable" }, colors.secondary)
            text(R.id.widget_class, title, colors.text)
            setTextViewTextSize(R.id.widget_class, TypedValue.COMPLEX_UNIT_SP, size.toFloat())
            setInt(R.id.widget_class, "setMaxLines", lines)
            for (icon in intArrayOf(R.id.widget_time_icon, R.id.widget_side_icon, R.id.widget_venue_icon)) {
                setInt(icon, "setColorFilter", colors.primary)
            }
            show(R.id.widget_time_row, time.isNotEmpty())
            show(R.id.widget_side_row, side)
            show(R.id.widget_venue_row, below)
            show(R.id.widget_note, note.isNotEmpty())
            text(R.id.widget_time, time, colors.secondary)
            text(R.id.widget_side, venue, colors.secondary)
            text(R.id.widget_venue, venue, colors.secondary)
            text(R.id.widget_note, note, colors.secondary)
            show(R.id.widget_strip, strip)
            show(R.id.widget_line, line)
            setInt(R.id.widget_strip_bg, "setColorFilter", colors.faint)
            show(R.id.widget_next_top, stacked)
            show(R.id.widget_next_label, !stacked)
            show(R.id.widget_next_at, !stacked)
            text(R.id.widget_next_top, "Next · ${field("next_at")}", colors.secondary)
            setTextColor(R.id.widget_next_label, colors.secondary)
            text(R.id.widget_next, next, colors.text)
            text(R.id.widget_next_at, field("next_at"), colors.secondary)
            text(R.id.widget_line, "Next: $next, ${field("next_at")}", colors.secondary)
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
    override fun render(context: Context, id: Int, room: Room, data: JSONObject?): RemoteViews {
        val colors = WidgetColors(context, data?.optJSONObject("colors"))
        val card = data?.optJSONObject("list")
        val signedIn = data?.optBoolean("signed_in") == true
        val (emoji, title, subtitle) = when {
            card != null -> card.optJSONObject("empty").let {
                listOf(it?.getString("emoji").orEmpty(), it?.getString("title").orEmpty(), it?.getString("subtitle").orEmpty())
            }
            !signedIn -> listOf("\uD83D\uDD12", "Not signed in", "Open the app to sign in")
            else -> listOf("\uD83D\uDCC5", "No timetable yet", "Open the app to sync")
        }
        return RemoteViews(context.packageName, colors.layouts.list).apply {
            setOnClickPendingIntent(R.id.widget_root, open(context, "timetable"))
            base(colors)
            heading(colors, card?.getString("day") ?: "Timetable", if (room.tw < 200) "" else card?.getString("header").orEmpty())
            if (room.th < 150) tighten(context, 8)
            val short = room.th < 280
            val narrow = room.tw < 200
            val font = data?.optJSONObject("colors")?.optString("font").orEmpty()
            rows(
                context, id, R.id.widget_list, data, font, ListRows(context, font, short, narrow), ListService::class.java, "timetable",
                Rows.SHORT to short, Rows.NARROW to narrow,
            )
            empty(R.id.widget_list, colors, room, emoji, title, subtitle)
        }
    }

    override fun afterPublish(manager: AppWidgetManager, ids: IntArray) {
        reload(manager, ids, R.id.widget_list)
    }
}

/** The meal being served, from the campus clock, as a scrolling list of
 * dishes in one to three columns. */
class MessWidget : HomeWidget() {
    override fun render(context: Context, id: Int, room: Room, data: JSONObject?): RemoteViews {
        val colors = WidgetColors(context, data?.optJSONObject("colors"))
        val card = data?.optJSONObject("mess")
        val signedIn = data?.optBoolean("signed_in") == true
        val tap = card?.getString("tap") ?: "home"
        val layout = when {
            room.tw >= 400 -> colors.layouts.messFull
            room.tw >= 280 -> colors.layouts.messWide
            else -> colors.layouts.mess
        }
        val special = card?.getString("special").orEmpty()
        val served = (card?.getJSONArray("items")?.length() ?: 0) > 0
        // A strip of its own when there is height for it, else the last row.
        val strip = served && special.isNotEmpty() && room.th >= 170 && room.tw >= 170
        return RemoteViews(context.packageName, layout).apply {
            setOnClickPendingIntent(R.id.widget_root, open(context, tap))
            base(colors)
            heading(colors, card?.getString("title") ?: "Mess menu", if (room.tw < 220) "" else card?.optString("place").orEmpty())
            setInt(R.id.widget_icon, "setColorFilter", colors.primary)
            if (room.th < 130) tighten(context)
            val font = data?.optJSONObject("colors")?.optString("font").orEmpty()
            rows(
                context, id, R.id.widget_items, data, font, MessRows(context, font, !strip), MessService::class.java, tap,
                Rows.SPECIAL to !strip,
            )
            show(R.id.widget_strip, strip)
            setInt(R.id.widget_strip_bg, "setColorFilter", colors.tint)
            text(R.id.widget_special, special, colors.text)
            val message = when {
                card != null -> card.getString("message")
                signedIn -> "Open the app to load the menu"
                else -> "Open the app to sign in"
            }
            empty(R.id.widget_items, colors, room, "\uD83C\uDF7D\uFE0F", message, "")
        }
    }

    override fun afterPublish(manager: AppWidgetManager, ids: IntArray) {
        reload(manager, ids, R.id.widget_items)
    }
}

class ListService : RemoteViewsService() {
    override fun onGetViewFactory(intent: Intent): RemoteViewsFactory = ListRows(
        applicationContext, intent.getStringExtra(Rows.FONT),
        intent.getBooleanExtra(Rows.SHORT, false), intent.getBooleanExtra(Rows.NARROW, false),
    )
}

class MessService : RemoteViewsService() {
    override fun onGetViewFactory(intent: Intent): RemoteViewsFactory =
        MessRows(applicationContext, intent.getStringExtra(Rows.FONT), intent.getBooleanExtra(Rows.SPECIAL, false))
}

/** Rows and colors of a scrolling card, always from one snapshot. [all] makes
 * them at once (Android 12 on); the rest serves them one by one before that. */
abstract class Rows<T>(protected val context: Context, font: String?) : RemoteViewsService.RemoteViewsFactory {
    // Fixed for the adapter's life, so its row view types never change.
    protected val layouts = WidgetLayouts.of(font)
    private var rows = emptyList<T>()
    private var colors = WidgetColors(context, null)
    private var seen: JSONObject? = null

    companion object {
        /** Finished classes are left out: the card cannot show the whole day. */
        const val SHORT = "short"
        /** The time moves under the title. */
        const val NARROW = "narrow"
        /** The day's special is a row, not a strip on the card. */
        const val SPECIAL = "special"
        /** The adapter's font pair. */
        const val FONT = "font"
        /** Different row layouts one list may mix. */
        const val VIEW_TYPES = 2
    }

    protected abstract fun read(data: JSONObject?): List<T>
    protected abstract fun view(row: T, colors: WidgetColors): RemoteViews

    fun all(data: JSONObject?): List<RemoteViews> {
        val colors = WidgetColors(context, data?.optJSONObject("colors"))
        return read(data).map { view(it, colors) }
    }

    override fun onCreate() {}

    // Runs off the main thread.
    override fun onDataSetChanged() {
        seen = HomeSnapshot.current
        // A failed read keeps the rows on screen, like the rest of the card.
        val data = HomeSnapshot.load(context) ?: return
        rows = read(data)
        colors = WidgetColors(context, data.optJSONObject("colors"))
    }

    // Only the size on screen is told of new data. One the launcher comes back
    // to, after a rotation or a fold, finds out here before it shows old rows.
    override fun getCount(): Int {
        if (seen !== HomeSnapshot.current) onDataSetChanged()
        return rows.size
    }

    override fun getViewAt(position: Int): RemoteViews? = rows.getOrNull(position)?.let { view(it, colors) }
    override fun getLoadingView(): RemoteViews? = null
    override fun getViewTypeCount() = VIEW_TYPES
    override fun getItemId(position: Int) = position.toLong()
    override fun hasStableIds() = false
    override fun onDestroy() {}
}

private class ListRows(context: Context, font: String?, private val short: Boolean, private val narrow: Boolean) :
    Rows<JSONObject>(context, font) {
    override fun read(data: JSONObject?): List<JSONObject> {
        val rows = data?.optJSONObject("list")?.optJSONArray("rows") ?: return emptyList()
        val all = List(rows.length()) { rows.getJSONObject(it) }
        // Once the day is over, the whole of it is all there is to show.
        return if (short) all.filter { it.optString("state") != "past" }.ifEmpty { all } else all
    }

    override fun view(row: JSONObject, colors: WidgetColors): RemoteViews {
        val state = row.optString("state")
        val now = state == "now"
        // Finished classes and breaks fold to one quiet line.
        val line = state == "past" || row.optBoolean("pause")
        val (start, detail) = row.getString("start") to row.getString("detail")
        return RemoteViews(context.packageName, if (line) layouts.listLine else layouts.listRow).apply {
            setInt(R.id.row_accent, "setColorFilter", if (now) colors.primary else if (line) colors.quiet else colors.soft)
            setTextViewText(R.id.row_start, start)
            setTextViewText(R.id.row_title, row.getString("title"))
            setTextColor(R.id.row_start, if (line && !now) colors.secondary else colors.text)
            setTextColor(R.id.row_title, if (line && !now) colors.secondary else colors.text)
            val tag = (now || state == "past") && !(narrow && !line)
            setViewVisibility(R.id.row_now, if (tag) View.VISIBLE else View.GONE)
            setTextViewText(R.id.row_now, if (now) "Now" else "Done")
            setTextColor(R.id.row_now, if (now) colors.emphasis else colors.secondary)
            if (!line) {
                setViewVisibility(R.id.row_times, if (narrow) View.GONE else View.VISIBLE)
                setTextViewText(R.id.row_end, row.getString("end"))
                setTextColor(R.id.row_end, colors.secondary)
                val under = if (narrow) listOf(if (now) "Now" else start, detail).filter { it.isNotEmpty() }.joinToString(" · ") else detail
                setTextViewText(R.id.row_detail, under)
                setTextColor(R.id.row_detail, colors.secondary)
                setViewVisibility(R.id.row_detail, if (under.isEmpty()) View.GONE else View.VISIBLE)
                setInt(R.id.row_title, "setMaxLines", if (narrow) 2 else 1)
            }
            setOnClickFillInIntent(R.id.row_root, Intent())
        }
    }
}

/** One dish per row. */
private class MessRows(context: Context, font: String?, private val withSpecial: Boolean) : Rows<String>(context, font) {
    override fun read(data: JSONObject?): List<String> {
        val card = data?.optJSONObject("mess") ?: return emptyList()
        val items = card.getJSONArray("items")
        if (items.length() == 0) return emptyList()
        val special = if (withSpecial) card.getString("special") else ""
        return List(items.length()) { items.getString(it) } + listOf(special).filter { it.isNotEmpty() }
    }

    override fun view(row: String, colors: WidgetColors) =
        RemoteViews(context.packageName, layouts.messRow).apply {
            setInt(R.id.row_accent, "setColorFilter", colors.soft)
            setTextViewText(R.id.row_title, row)
            setTextColor(R.id.row_title, colors.text)
            setOnClickFillInIntent(R.id.row_root, Intent())
        }
}
