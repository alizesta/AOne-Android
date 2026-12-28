package com.kira.app

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.graphics.Color
import android.graphics.PixelFormat
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.IBinder
import android.provider.Settings
import android.text.TextUtils
import android.view.Gravity
import android.view.WindowManager
import android.webkit.JavascriptInterface
import android.webkit.WebView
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

    fun reply(value: String) {
      latest = value.replace(Regex("\\[\\[[^\\]]*\\]\\]"), "").trim()
      current?.render()
    }

    fun appAway(value: Boolean) {
      away = value
      current?.render()
    }
  }

  private var island: TextView? = null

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

  private fun render() {
    if (!away || !Settings.canDrawOverlays(this)) {
      removeIsland()
      return
    }
    val view = island ?: TextView(this).also {
      val dp = resources.displayMetrics.density
      it.setTextColor(Color.WHITE)
      it.maxLines = 5
      it.ellipsize = TextUtils.TruncateAt.END
      it.maxWidth = (resources.displayMetrics.widthPixels * 0.85).toInt()
      it.setPadding((20 * dp).toInt(), (10 * dp).toInt(), (20 * dp).toInt(), (10 * dp).toInt())
      it.background = GradientDrawable().apply {
        setColor(0xF0101012.toInt())
        cornerRadius = 24 * dp
        setStroke(dp.toInt(), 0xFFC22E53.toInt())
      }
      it.setOnClickListener { _ -> startActivity(appIntent()) }
      val params = WindowManager.LayoutParams(
        WindowManager.LayoutParams.WRAP_CONTENT,
        WindowManager.LayoutParams.WRAP_CONTENT,
        WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
        WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE,
        PixelFormat.TRANSLUCENT,
      )
      params.gravity = Gravity.TOP or Gravity.CENTER_HORIZONTAL
      params.y = (32 * dp).toInt()
      getSystemService(WindowManager::class.java).addView(it, params)
      island = it
    }
    view.text = latest.ifEmpty { "● Kira Live" }
  }

  private fun removeIsland() {
    island?.let { getSystemService(WindowManager::class.java).removeView(it) }
    island = null
  }

  override fun onDestroy() {
    current = null
    removeIsland()
    super.onDestroy()
  }
}
