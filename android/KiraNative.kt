package com.kira.app

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import android.graphics.PixelFormat
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.provider.Settings
import android.text.TextUtils
import android.util.DisplayMetrics
import android.view.Gravity
import android.view.View
import android.view.WindowManager
import android.webkit.JavascriptInterface
import android.webkit.WebView
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast

/** MainActivity extends this: mic permission, and the bridge the UI reports Live through. */
abstract class KiraActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    val wanted = mutableListOf(Manifest.permission.RECORD_AUDIO)
    if (Build.VERSION.SDK_INT >= 33) wanted.add(Manifest.permission.POST_NOTIFICATIONS)
    requestPermissions(wanted.toTypedArray(), 71)
  }

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    webView.addJavascriptInterface(object {
      @JavascriptInterface
      fun live(on: Boolean) { runOnUiThread { setLive(on) } }

      @JavascriptInterface
      fun reply(text: String) { runOnUiThread { KiraService.reply(text) } }
    }, "KiraAndroid")
  }

  override fun onStart() {
    super.onStart()
    KiraService.appAway(false)
  }

  override fun onStop() {
    super.onStop()
    KiraService.appAway(true)
  }

  private fun setLive(on: Boolean) {
    val service = Intent(this, KiraService::class.java)
    if (!on) {
      stopService(service)
      return
    }
    if (checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) return
    runCatching { startForegroundService(service) }
    askForOverlayOnce()
  }

  private fun askForOverlayOnce() {
    val prefs = getSharedPreferences("kira_native", MODE_PRIVATE)
    if (Settings.canDrawOverlays(this) || prefs.getBoolean("overlayAsked", false)) return
    prefs.edit().putBoolean("overlayAsked", true).apply()
    Toast.makeText(this, "برای آیلند، «نمایش روی برنامه‌های دیگر» را روشن کنید", Toast.LENGTH_LONG).show()
    runCatching { startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName"))) }
  }
}

/** Keeps Live running in the background and shows the island over other apps. */
class KiraService : Service() {
  companion object {
    private var current: KiraService? = null
    private var away = false
    private var latest = ""

    private val tag = Regex("\\[\\[(at|box):\\s*([\\d\\s,]+)\\]\\]")

    fun reply(value: String) {
      latest = value.replace(Regex("\\[\\[[^\\]]*\\]\\]"), "").trim()
      current?.show(spot(value))
    }

    /** [[at:x,y]] or [[box:x1,y1,x2,y2]] in thousandths of the screen, as on desktop. */
    private fun spot(value: String): IntArray? {
      val match = tag.find(value) ?: return null
      val n = match.groupValues[2].split(",").mapNotNull { it.trim().toIntOrNull() }
      if (n.any { it !in 0..1000 }) return null
      if (match.groupValues[1] == "at") return if (n.size == 2) intArrayOf(n[0], n[1], n[0], n[1]) else null
      return if (n.size == 4 && n[2] > n[0] && n[3] > n[1]) n.toIntArray() else null
    }

    fun appAway(value: Boolean) {
      away = value
      current?.render()
    }
  }

  private var island: LinearLayout? = null
  private var label: TextView? = null
  private var mark: View? = null
  private val main = Handler(Looper.getMainLooper())
  private val clearText = Runnable { latest = ""; render() }
  private val clearMark = Runnable { removeMark() }

  override fun onBind(intent: Intent?): IBinder? = null

  private fun appIntent() = Intent(this, MainActivity::class.java)
    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    getSystemService(NotificationManager::class.java)
      .createNotificationChannel(NotificationChannel("kira_live", "Kira Live", NotificationManager.IMPORTANCE_LOW))
    val note = Notification.Builder(this, "kira_live")
      .setSmallIcon(applicationInfo.icon)
      .setContentTitle("Kira Live")
      .setContentText("گفتگوی زنده روشن است")
      .setContentIntent(PendingIntent.getActivity(this, 0, appIntent(), PendingIntent.FLAG_IMMUTABLE))
      .setOngoing(true)
      .build()
    val started = runCatching {
      if (Build.VERSION.SDK_INT >= 30) {
        startForeground(1, note, ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE or ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK)
      } else {
        startForeground(1, note)
      }
    }.isSuccess
    if (started) {
      current = this
      render()
    } else {
      stopSelf()
    }
    return START_NOT_STICKY
  }

  private fun show(spot: IntArray?) {
    main.removeCallbacks(clearText)
    main.postDelayed(clearText, 12000)
    render()
    if (spot != null) showMark(spot)
  }

  private fun render() {
    if (!away || !Settings.canDrawOverlays(this)) {
      removeIsland()
      removeMark()
      return
    }
    if (island == null) addIsland()
    label?.text = latest
    label?.visibility = if (latest.isEmpty()) View.GONE else View.VISIBLE
  }

  private fun addIsland() {
    val dp = resources.displayMetrics.density
    val row = LinearLayout(this)
    row.gravity = Gravity.CENTER_VERTICAL
    row.setPadding((16 * dp).toInt(), (8 * dp).toInt(), (16 * dp).toInt(), (8 * dp).toInt())
    row.background = GradientDrawable().apply {
      setColor(0xF0101012.toInt())
      cornerRadius = 24 * dp
      setStroke(dp.toInt(), 0xFFC22E53.toInt())
    }
    row.setOnClickListener { _ -> startActivity(appIntent()) }
    row.addView(CatView(this), LinearLayout.LayoutParams((26 * dp).toInt(), (26 * dp).toInt()))
    val text = TextView(this)
    text.setTextColor(Color.WHITE)
    text.maxLines = 5
    text.ellipsize = TextUtils.TruncateAt.END
    text.maxWidth = (resources.displayMetrics.widthPixels * 0.72).toInt()
    text.setPadding((10 * dp).toInt(), 0, 0, 0)
    row.addView(text)
    val params = WindowManager.LayoutParams(
      WindowManager.LayoutParams.WRAP_CONTENT,
      WindowManager.LayoutParams.WRAP_CONTENT,
      WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
      WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE,
      PixelFormat.TRANSLUCENT,
    )
    params.gravity = Gravity.TOP or Gravity.CENTER_HORIZONTAL
    params.y = (32 * dp).toInt()
    getSystemService(WindowManager::class.java).addView(row, params)
    island = row
    label = text
  }

  private fun showMark(spot: IntArray) {
    removeMark()
    if (!away || !Settings.canDrawOverlays(this)) return
    val windows = getSystemService(WindowManager::class.java)
    val screen = DisplayMetrics()
    @Suppress("DEPRECATION")
    windows.defaultDisplay.getRealMetrics(screen)
    val min = (44 * screen.density).toInt()
    val width = maxOf((spot[2] - spot[0]) * screen.widthPixels / 1000, min)
    val height = maxOf((spot[3] - spot[1]) * screen.heightPixels / 1000, min)
    val view = View(this)
    view.background = GradientDrawable().apply {
      shape = if (spot[2] == spot[0]) GradientDrawable.OVAL else GradientDrawable.RECTANGLE
      cornerRadius = 8 * screen.density
      setStroke((3 * screen.density).toInt(), 0xFF5CFFD0.toInt())
    }
    val params = WindowManager.LayoutParams(
      width,
      height,
      WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
      WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE or
        WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN or WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS,
      PixelFormat.TRANSLUCENT,
    )
    params.gravity = Gravity.TOP or Gravity.LEFT
    params.x = (spot[0] + spot[2]) * screen.widthPixels / 2000 - width / 2
    params.y = (spot[1] + spot[3]) * screen.heightPixels / 2000 - height / 2
    if (Build.VERSION.SDK_INT >= 28) {
      params.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
    }
    // Android 12+ blocks touches under a more opaque overlay.
    params.alpha = 0.8f
    windows.addView(view, params)
    mark = view
    main.postDelayed(clearMark, 6000)
  }

  private fun removeMark() {
    main.removeCallbacks(clearMark)
    mark?.let { getSystemService(WindowManager::class.java).removeView(it) }
    mark = null
  }

  private fun removeIsland() {
    island?.let { getSystemService(WindowManager::class.java).removeView(it) }
    island = null
    label = null
  }

  override fun onDestroy() {
    current = null
    main.removeCallbacks(clearText)
    removeIsland()
    removeMark()
    super.onDestroy()
  }
}

/** The desktop island cat (24x24 artwork), blinking. */
class CatView(context: Context) : View(context) {
  private var blinking = false
  private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
    color = 0xFFE2839B.toInt()
    strokeWidth = 1.8f
    strokeCap = Paint.Cap.ROUND
    strokeJoin = Paint.Join.ROUND
  }
  private val head = Path().apply {
    moveTo(3f, 11f); lineTo(3f, 3.6f); cubicTo(3f, 2.8f, 3.9f, 2.5f, 4.4f, 3f); lineTo(8.6f, 6.3f)
    cubicTo(10.7f, 5.7f, 13.3f, 5.7f, 15.4f, 6.3f); lineTo(19.6f, 3f); cubicTo(20.1f, 2.5f, 21f, 2.8f, 21f, 3.6f)
    lineTo(21f, 11f); cubicTo(21f, 16.5f, 17.2f, 20.6f, 12f, 20.6f); cubicTo(6.8f, 20.6f, 3f, 16.5f, 3f, 11f); close()
  }
  private val tick = object : Runnable {
    override fun run() {
      blinking = !blinking
      invalidate()
      postDelayed(this, if (blinking) 160L else 3800L)
    }
  }

  override fun onAttachedToWindow() {
    super.onAttachedToWindow()
    postDelayed(tick, 3800L)
  }

  override fun onDetachedFromWindow() {
    removeCallbacks(tick)
    super.onDetachedFromWindow()
  }

  override fun onDraw(canvas: Canvas) {
    canvas.scale(width / 24f, height / 24f)
    paint.style = Paint.Style.STROKE
    canvas.drawPath(head, paint)
    canvas.drawLine(10.2f, 17.8f, 12f, 17.6f, paint)
    canvas.drawLine(12f, 17.6f, 13.8f, 17.8f, paint)
    paint.style = Paint.Style.FILL
    val half = if (blinking) 0.4f else 2.2f
    canvas.drawOval(6.7f, 11.6f - half, 10.1f, 11.6f + half, paint)
    canvas.drawOval(13.9f, 11.6f - half, 17.3f, 11.6f + half, paint)
  }
}
