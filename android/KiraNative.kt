package com.kira.app

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import android.graphics.PixelFormat
import android.graphics.drawable.GradientDrawable
import android.hardware.camera2.CameraCaptureSession
import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CameraDevice
import android.hardware.camera2.CameraManager
import android.hardware.camera2.CaptureRequest
import android.hardware.camera2.TotalCaptureResult
import android.hardware.camera2.CaptureFailure
import android.hardware.camera2.CameraMetadata
import android.graphics.ImageFormat
import android.media.ImageReader
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.HandlerThread
import android.os.IBinder
import android.os.Looper
import android.os.SystemClock
import android.provider.Settings
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import android.text.TextUtils
import android.util.DisplayMetrics
import android.util.Base64
import android.util.Size
import android.view.Gravity
import android.view.View
import android.view.WindowManager
import android.webkit.JavascriptInterface
import android.webkit.WebView
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import org.json.JSONObject
import java.util.Locale
import kotlin.math.roundToInt

/** MainActivity extends this: permissions and the bridge used by the Android UI. */
abstract class KiraActivity : TauriActivity() {
  private var speechRecognizer: SpeechRecognizer? = null
  private var speechWebView: WebView? = null
  private var cameraThread: HandlerThread? = null
  private var cameraHandler: Handler? = null
  private var cameraReader: ImageReader? = null
  private var cameraDevice: CameraDevice? = null
  private var cameraSession: CameraCaptureSession? = null
  private var cameraActive = false
  private var lastCameraFrameAt = 0L
  private var speechLanguage = ""
  private var pendingLiveStart = false
  private var overlaySettingsOpen = false

  private val speechListener = object : RecognitionListener {
    override fun onReadyForSpeech(params: Bundle?) { dispatchSpeech("listening") }
    override fun onBeginningOfSpeech() { dispatchSpeech("listening") }
    override fun onRmsChanged(rmsdB: Float) {}
    override fun onBufferReceived(buffer: ByteArray?) {}
    override fun onEndOfSpeech() { dispatchSpeech("processing") }
    override fun onError(error: Int) {
      releaseSpeechRecognizer()
      dispatchSpeech("error", speechError(error))
    }
    override fun onResults(results: Bundle?) {
      val text = results?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)?.firstOrNull().orEmpty()
      releaseSpeechRecognizer()
      if (text.isBlank()) dispatchSpeech("error", "No speech was recognized.")
      else dispatchSpeech("result", text)
    }
    override fun onPartialResults(partialResults: Bundle?) {
      val text = partialResults?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)?.firstOrNull().orEmpty()
      if (text.isNotBlank()) dispatchSpeech("partial", text)
    }
    override fun onEvent(eventType: Int, params: Bundle?) {}
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    // Keep the page above the keyboard so the composer and bottom tabs stay reachable.
    ViewCompat.setOnApplyWindowInsetsListener(findViewById<View>(android.R.id.content)) { view, insets ->
      view.setPadding(0, 0, 0, insets.getInsets(WindowInsetsCompat.Type.ime()).bottom)
      WindowInsetsCompat.Builder(insets).setInsets(WindowInsetsCompat.Type.ime(), Insets.NONE).build()
    }
    val wanted = mutableListOf(Manifest.permission.RECORD_AUDIO)
    if (Build.VERSION.SDK_INT >= 33) wanted.add(Manifest.permission.POST_NOTIFICATIONS)
    requestPermissions(wanted.toTypedArray(), 71)
  }

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    speechWebView = webView
    KiraService.setStatusListener { type, message -> dispatchLive(type, message) }
    webView.addJavascriptInterface(object {
      @JavascriptInterface
      fun live(on: Boolean) { runOnUiThread { setLive(on) } }

      @JavascriptInterface
      fun reply(text: String) { runOnUiThread { KiraService.reply(text, this@KiraActivity) } }

      @JavascriptInterface
      fun prepareIsland() { runOnUiThread { KiraService.prepare(this@KiraActivity) } }

      @JavascriptInterface
      fun speech(action: String, languageTag: String) {
        runOnUiThread { handleSpeech(action, languageTag) }
      }
      
      @JavascriptInterface
      fun camera(action: String) {
        runOnUiThread { handleCamera(action) }
      }
    }, "KiraAndroid")
  }

  override fun onStart() {
    super.onStart()
    KiraService.appAway(false)
  }

  override fun onResume() {
    super.onResume()
    if (overlaySettingsOpen) {
      overlaySettingsOpen = false
      val granted = Build.VERSION.SDK_INT < 23 || Settings.canDrawOverlays(this)
      KiraService.overlayPermissionChanged(granted)
      dispatchLive(if (granted) "permission_granted" else "permission_denied",
        if (granted) "Island overlay permission is enabled." else "Allow Avan to display over other apps to use Island Mode.")
    }
  }

  override fun onStop() {
    stopSpeechWithoutEvent()
    stopCamera("paused")
    super.onStop()
    KiraService.appAway(true)
  }

  override fun onDestroy() {
    stopSpeechWithoutEvent()
    stopCamera(null)
    speechWebView = null
    KiraService.setStatusListener(null)
    super.onDestroy()
  }

  override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, grantResults: IntArray) {
    super.onRequestPermissionsResult(requestCode, permissions, grantResults)
    if (requestCode == LIVE_PERMISSION_REQUEST) {
      pendingLiveStart = false
      if (grantResults.firstOrNull() == PackageManager.PERMISSION_GRANTED) startLiveService()
      else dispatchLive("permission_denied", "Microphone permission is required for Live Island Mode.")
      return
    }
    if (requestCode == 71) {
      val index = permissions.indexOf(Manifest.permission.RECORD_AUDIO)
      if (index >= 0 && grantResults.getOrNull(index) != PackageManager.PERMISSION_GRANTED)
        dispatchLive("permission_denied", "Microphone permission was denied.")
      return
    }
    if (requestCode == CAMERA_PERMISSION_REQUEST) {
      if (grantResults.firstOrNull() == PackageManager.PERMISSION_GRANTED) {
        dispatchCamera("permission", "granted")
      } else {
        dispatchCamera("permission", "denied", "Camera permission was denied.")
      }
      return
    }
    if (requestCode != SPEECH_PERMISSION_REQUEST) return
    if (grantResults.firstOrNull() == PackageManager.PERMISSION_GRANTED) {
      beginSpeech(speechLanguage)
    } else {
      dispatchSpeech("error", "Microphone permission was denied.")
    }
  }

  private fun handleSpeech(action: String, languageTag: String) {
    when (action) {
      "start" -> { speechLanguage = languageTag; beginSpeech(languageTag) }
      "stop" -> {
        val recognizer = speechRecognizer
        if (recognizer == null) dispatchSpeech("error", "Speech recognition is not active.")
        else runCatching { recognizer.stopListening() }
          .onFailure { dispatchSpeech("error", "Speech recognition could not be stopped.") }
      }
      "cancel" -> {
        stopSpeechWithoutEvent()
        dispatchSpeech("cancelled")
      }
    }
  }

  private fun beginSpeech(languageTag: String) {
    if (checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) {
      requestPermissions(arrayOf(Manifest.permission.RECORD_AUDIO), SPEECH_PERMISSION_REQUEST)
      return
    }
    if (!SpeechRecognizer.isRecognitionAvailable(this)) {
      dispatchSpeech("error", "Speech recognition is not available on this device.")
      return
    }
    releaseSpeechRecognizer()
    val recognizer = runCatching { SpeechRecognizer.createSpeechRecognizer(this) }.getOrElse {
      dispatchSpeech("error", "Speech recognition could not be started.")
      return
    }
    speechRecognizer = recognizer
    recognizer.setRecognitionListener(speechListener)
    val locale = languageTag.takeIf { it.isNotBlank() } ?: Locale.getDefault().toLanguageTag()
    val intent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
      putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
      putExtra(RecognizerIntent.EXTRA_LANGUAGE, locale)
      putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
      putExtra(RecognizerIntent.EXTRA_MAX_RESULTS, 1)
      putExtra(RecognizerIntent.EXTRA_CALLING_PACKAGE, packageName)
    }
    runCatching { recognizer.startListening(intent) }.onFailure {
      releaseSpeechRecognizer()
      dispatchSpeech("error", "Speech recognition could not be started.")
    }
  }

  private fun releaseSpeechRecognizer() {
    val recognizer = speechRecognizer ?: return
    speechRecognizer = null
    runCatching { recognizer.destroy() }
  }

  private fun stopSpeechWithoutEvent() {
    val recognizer = speechRecognizer ?: return
    speechRecognizer = null
    runCatching { recognizer.cancel() }
    runCatching { recognizer.destroy() }
  }

  private fun speechError(error: Int): String = when (error) {
    SpeechRecognizer.ERROR_AUDIO -> "The microphone input failed."
    SpeechRecognizer.ERROR_CLIENT -> "Speech recognition was cancelled."
    SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS -> "Microphone permission is required."
    SpeechRecognizer.ERROR_NETWORK, SpeechRecognizer.ERROR_NETWORK_TIMEOUT -> "The speech service could not reach the network."
    SpeechRecognizer.ERROR_NO_MATCH -> "No speech was recognized."
    SpeechRecognizer.ERROR_RECOGNIZER_BUSY -> "The speech service is busy."
    SpeechRecognizer.ERROR_SERVER -> "The speech service failed."
    SpeechRecognizer.ERROR_SPEECH_TIMEOUT -> "No speech was detected."
    else -> "Speech recognition failed (code $error)."
  }

  private fun dispatchSpeech(type: String, text: String = "") {
    val payload = "{type:${JSONObject.quote(type)},text:${JSONObject.quote(text)}}"
    runOnUiThread {
      speechWebView?.evaluateJavascript(
        "window.dispatchEvent(new CustomEvent('aone-android-speech',{detail:$payload}))",
        null
      )
    }
  }

  private fun handleCamera(action: String) {
    when (action) {
      "permission" -> requestCameraPermission()
      "start" -> startCamera()
      "stop" -> stopCamera("stopped")
    }
  }

  private fun requestCameraPermission() {
    if (!packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY)) {
      dispatchCamera("error", "This device does not have a camera.")
      return
    }
    if (checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) {
      dispatchCamera("permission", "granted")
      return
    }
    requestPermissions(arrayOf(Manifest.permission.CAMERA), CAMERA_PERMISSION_REQUEST)
  }

  private fun startCamera() {
    if (cameraActive) {
      dispatchCamera("started")
      return
    }
    if (checkSelfPermission(Manifest.permission.CAMERA) != PackageManager.PERMISSION_GRANTED) {
      dispatchCamera("error", "Camera permission is required.")
      return
    }
    val manager = getSystemService(CameraManager::class.java)
    val cameraId = runCatching {
      val ids = manager.cameraIdList
      ids.firstOrNull { id ->
        manager.getCameraCharacteristics(id).get(CameraCharacteristics.LENS_FACING) ==
          CameraCharacteristics.LENS_FACING_BACK
      } ?: ids.firstOrNull()
    }.getOrNull()
    if (cameraId == null) {
      dispatchCamera("error", "No usable camera was found.")
      return
    }
    val characteristics = runCatching { manager.getCameraCharacteristics(cameraId) }.getOrNull()
    val map = characteristics?.get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP)
    val size = map?.getOutputSizes(ImageFormat.JPEG)
      ?.filter { it.width <= 640 && it.height <= 480 }
      ?.maxByOrNull { it.width.toLong() * it.height.toLong() }
      ?: map?.getOutputSizes(ImageFormat.JPEG)?.minByOrNull { it.width.toLong() * it.height.toLong() }
    if (size == null) {
      dispatchCamera("error", "The camera does not support JPEG capture.")
      return
    }

    stopCamera(null)
    val thread = HandlerThread("aone-android-camera").apply { start() }
    val handler = Handler(thread.looper)
    val reader = runCatching { ImageReader.newInstance(size.width, size.height, ImageFormat.JPEG, 2) }
      .getOrElse {
        thread.quitSafely()
        dispatchCamera("error", "The camera image reader could not be created.")
        return
      }
    cameraThread = thread
    cameraHandler = handler
    cameraReader = reader
    lastCameraFrameAt = 0L
    reader.setOnImageAvailableListener({ source ->
      val image = runCatching { source.acquireLatestImage() }.getOrNull() ?: return@setOnImageAvailableListener
      try {
        val buffer = image.planes.firstOrNull()?.buffer ?: return@setOnImageAvailableListener
        if (buffer.remaining() > MAX_CAMERA_FRAME_BYTES) return@setOnImageAvailableListener
        val bytes = ByteArray(buffer.remaining())
        buffer.get(bytes)
        val now = SystemClock.elapsedRealtime()
        if (bytes.size >= 4 && now - lastCameraFrameAt >= CAMERA_FRAME_INTERVAL_MS) {
          lastCameraFrameAt = now
          dispatchCameraFrame(bytes)
        }
      } finally {
        image.close()
      }
    }, handler)

    runCatching {
      manager.openCamera(cameraId, object : CameraDevice.StateCallback() {
        override fun onOpened(camera: CameraDevice) {
          if (cameraThread !== thread || isFinishing || isDestroyed) {
            camera.close()
            return
          }
          cameraDevice = camera
          val surface = reader.surface
          runCatching {
            camera.createCaptureSession(listOf(surface), object : CameraCaptureSession.StateCallback() {
              override fun onConfigured(session: CameraCaptureSession) {
                if (cameraDevice !== camera || cameraThread !== thread) {
                  session.close()
                  return
                }
                cameraSession = session
                cameraActive = true
                dispatchCamera("started")
                scheduleCameraCapture(0L)
              }

              override fun onConfigureFailed(session: CameraCaptureSession) {
                session.close()
                dispatchCamera("error", "The camera capture session could not be configured.")
                stopCamera(null)
              }
            }, handler)
          }.onFailure {
            dispatchCamera("error", "The camera capture session could not be created.")
            stopCamera(null)
          }
        }

        override fun onDisconnected(camera: CameraDevice) {
          camera.close()
          if (cameraDevice === camera) cameraDevice = null
          dispatchCamera("error", "The camera was disconnected.")
          stopCamera(null)
        }

        override fun onError(camera: CameraDevice, error: Int) {
          camera.close()
          if (cameraDevice === camera) cameraDevice = null
          dispatchCamera("error", "The camera failed (code $error).")
          stopCamera(null)
        }
      }, handler)
    }.onFailure {
      dispatchCamera("error", "The camera could not be opened.")
      stopCamera(null)
    }
  }

  private val cameraCaptureTask = object : Runnable {
    override fun run() {
      val session = cameraSession ?: return
      val camera = cameraDevice ?: return
      val handler = cameraHandler ?: return
      val request = runCatching {
        camera.createCaptureRequest(CameraDevice.TEMPLATE_STILL_CAPTURE).apply {
          addTarget(cameraReader?.surface ?: return)
          set(CaptureRequest.CONTROL_MODE, CameraMetadata.CONTROL_MODE_AUTO)
          set(CaptureRequest.CONTROL_AE_MODE, CaptureRequest.CONTROL_AE_MODE_ON)
          set(CaptureRequest.JPEG_QUALITY, 78.toByte())
        }.build()
      }.getOrNull()
      if (request == null) {
        dispatchCamera("error", "A camera frame could not be prepared.")
        stopCamera(null)
        return
      }
      runCatching {
        session.capture(request, object : CameraCaptureSession.CaptureCallback() {
          override fun onCaptureCompleted(
            session: CameraCaptureSession,
            request: CaptureRequest,
            result: TotalCaptureResult
          ) {
            scheduleCameraCapture(CAMERA_FRAME_INTERVAL_MS)
          }

          override fun onCaptureFailed(
            session: CameraCaptureSession,
            request: CaptureRequest,
            failure: CaptureFailure
          ) {
            scheduleCameraCapture(CAMERA_RETRY_INTERVAL_MS)
          }
        }, handler)
      }.onFailure {
        dispatchCamera("error", "The camera frame request failed.")
        stopCamera(null)
      }
    }
  }

  private fun scheduleCameraCapture(delayMs: Long) {
    val handler = cameraHandler ?: return
    if (!cameraActive) return
    handler.removeCallbacks(cameraCaptureTask)
    handler.postDelayed(cameraCaptureTask, delayMs)
  }

  private fun stopCamera(event: String?) {
    val wasActive = cameraActive || cameraDevice != null || cameraSession != null || cameraReader != null
    cameraActive = false
    cameraHandler?.removeCallbacks(cameraCaptureTask)
    cameraSession?.let { session ->
      runCatching { session.stopRepeating() }
      runCatching { session.close() }
    }
    cameraSession = null
    cameraDevice?.let { camera -> runCatching { camera.close() } }
    cameraDevice = null
    cameraReader?.let { reader -> runCatching { reader.close() } }
    cameraReader = null
    cameraHandler = null
    cameraThread?.let { thread -> runCatching { thread.quitSafely() } }
    cameraThread = null
    if (wasActive && event != null) dispatchCamera(event)
  }

  private fun dispatchCameraFrame(bytes: ByteArray) {
    if (!cameraActive || bytes.size > MAX_CAMERA_FRAME_BYTES) return
    val encoded = Base64.encodeToString(bytes, Base64.NO_WRAP)
    dispatchCamera("frame", b64 = encoded)
  }

  private fun dispatchCamera(type: String, text: String = "", b64: String = "") {
    val payload = "{type:${JSONObject.quote(type)},text:${JSONObject.quote(text)},b64:${JSONObject.quote(b64)}}"
    runOnUiThread {
      speechWebView?.evaluateJavascript(
        "window.dispatchEvent(new CustomEvent('aone-android-camera',{detail:$payload}))",
        null
      )
    }
  }

  private fun setLive(on: Boolean) {
    if (!on) {
      pendingLiveStart = false
      stopService(Intent(this, KiraService::class.java))
      KiraService.clearReply()
      dispatchLive("stopped")
      return
    }
    if (checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) {
      if (!pendingLiveStart) {
        pendingLiveStart = true
        dispatchLive("permission_required", "Microphone permission is required for Live Island Mode.")
        requestPermissions(arrayOf(Manifest.permission.RECORD_AUDIO), LIVE_PERMISSION_REQUEST)
      }
      return
    }
    startLiveService()
  }

  private fun startLiveService() {
    val service = Intent(this, KiraService::class.java).setAction(KiraService.ACTION_LIVE)
    runCatching {
      if (Build.VERSION.SDK_INT >= 26) startForegroundService(service) else startService(service)
    }.onSuccess {
      dispatchLive("starting")
      askForOverlayPermission()
    }.onFailure {
      dispatchLive("error", "Live Island could not start: " + (it.message ?: "Android rejected the foreground service."))
      Toast.makeText(this, "آیلند آوان اجرا نشد؛ مجوزها و محدودیت‌های پس‌زمینه را بررسی کن.", Toast.LENGTH_LONG).show()
    }
  }

  private fun askForOverlayPermission() {
    if (Build.VERSION.SDK_INT < 23 || Settings.canDrawOverlays(this)) {
      KiraService.overlayPermissionChanged(true)
      return
    }
    if (overlaySettingsOpen) return
    overlaySettingsOpen = true
    dispatchLive("permission_required", "Allow Avan to display over other apps to show Island Mode.")
    runCatching {
      startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName")))
    }.onFailure {
      overlaySettingsOpen = false
      dispatchLive("error", "Android could not open the overlay permission settings.")
    }
  }

  private fun dispatchLive(type: String, text: String = "") {
    val payload = "{type:" + JSONObject.quote(type) + ",text:" + JSONObject.quote(text) + "}"
    runOnUiThread {
      speechWebView?.evaluateJavascript(
        "window.dispatchEvent(new CustomEvent('aone-android-live',{detail:" + payload + "}))",
        null
      )
      if (type == "error" || type == "overlay_error" || type == "permission_required" || type == "permission_denied") {
        Toast.makeText(this, text.ifBlank { "Island Mode needs an Android permission." }, Toast.LENGTH_LONG).show()
      }
    }
  }

  private companion object {
    const val SPEECH_PERMISSION_REQUEST = 72
    const val CAMERA_PERMISSION_REQUEST = 73
    const val LIVE_PERMISSION_REQUEST = 74
    const val MAX_CAMERA_FRAME_BYTES = 4 * 1024 * 1024
    const val CAMERA_FRAME_INTERVAL_MS = 2_000L
    const val CAMERA_RETRY_INTERVAL_MS = 4_000L
  }
}

/** Keeps Live running in the background and shows the island over other apps. */
class KiraService : Service() {
  companion object {
    const val ACTION_LIVE = "com.kira.app.action.LIVE"
    private const val ACTION_REPLY = "com.kira.app.action.ISLAND_REPLY"
    private const val ACTION_PREPARE = "com.kira.app.action.ISLAND_PREPARE"
    private const val EXTRA_REPLY = "island_reply"
    private const val REPLY_LIFETIME_MS = 15_000L

    private var current: KiraService? = null
    private var away = false
    private var latest = ""
    private var statusSink: ((String, String) -> Unit)? = null

    private val tag = Regex("\\[\\[(at|box|px):\\s*([-\\d\\s,]+)\\]\\]")

    fun setStatusListener(listener: ((String, String) -> Unit)?) {
      statusSink = listener
    }

    private fun report(type: String, message: String = "") {
      statusSink?.invoke(type, message)
    }

    private fun cleanReply(value: String): String {
      val clean = value
        .replace(Regex("\\x60{3}[\\s\\S]*?\\x60{3}"), " … ")
        .replace(Regex("[*_#\\x60>]+"), "")
        .replace(Regex("\\s+"), " ")
        .trim()
      return if (clean.length > 200) clean.take(199) + "…" else clean
    }

    fun prepare(context: Context) {
      val active = current
      if (active != null) {
        active.prepareForReply()
        return
      }
      val intent = Intent(context, KiraService::class.java).setAction(ACTION_PREPARE)
      runCatching { context.startService(intent) }
        .onFailure { report("error", "Android could not prepare the reply island: " + (it.message ?: "background service start was rejected.")) }
    }

    fun reply(value: String, context: Context? = null) {
      latest = cleanReply(value.replace(Regex("\\[\\[[^\\]]*\\]\\]"), ""))
      val active = current
      if (active != null) {
        active.show(active.spot(value))
      } else if (context != null) {
        val intent = Intent(context, KiraService::class.java)
          .setAction(ACTION_REPLY)
          .putExtra(EXTRA_REPLY, value)
        runCatching { context.startService(intent) }
          .onFailure { report("error", "Android could not start the reply island: " + (it.message ?: "background service start was rejected.")) }
      }
    }

    fun clearReply() {
      latest = ""
      current?.clearLatest()
    }

    fun overlayPermissionChanged(granted: Boolean) {
      current?.overlayPermissionWarningShown = !granted
      current?.render()
      if (!granted) report("permission_denied", "Island overlay permission is not enabled.")
    }

remove missing helper    fun appAway(value: Boolean) {
      away = value
      current?.render()
    }
  }

  private var island: LinearLayout? = null
  private var islandParams: WindowManager.LayoutParams? = null
  private var label: TextView? = null
  private var mark: View? = null
  private var pendingMark: IntArray? = null
  private var overlayPermissionWarningShown = false
  private var liveMode = false
  private val main = Handler(Looper.getMainLooper())
  private val clearText = Runnable { latest = ""; pendingMark = null; removeMark(); render() }
  private val clearMark = Runnable { removeMark(); pendingMark = null; positionIsland(null) }
  private val stopTransient = Runnable { if (!liveMode) stopSelf() }

  override fun onBind(intent: Intent?): IBinder? = null

  private fun appIntent() = Intent(this, MainActivity::class.java)
    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    current = this
    if (intent?.action == ACTION_PREPARE) {
      liveMode = false
      prepareForReply()
      return START_NOT_STICKY
    }
    if (intent?.action == ACTION_REPLY) {
      liveMode = false
      val value = intent.getStringExtra(EXTRA_REPLY).orEmpty()
      latest = cleanReply(value.replace(Regex("\\[\\[[^\\]]*\\]\\]"), ""))
      show(spot(value))
      return START_NOT_STICKY
    }

    if (Build.VERSION.SDK_INT >= 26) {
      getSystemService(NotificationManager::class.java).createNotificationChannel(
        NotificationChannel("kira_live", "Kira Live", NotificationManager.IMPORTANCE_LOW)
      )
    }
    val notificationBuilder = if (Build.VERSION.SDK_INT >= 26) {
      Notification.Builder(this, "kira_live")
    } else {
      Notification.Builder(this).setPriority(Notification.PRIORITY_LOW)
    }
    val note = notificationBuilder
      .setSmallIcon(applicationInfo.icon)
      .setContentTitle("Avan Live")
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
    }
    started.onFailure {
      report("error", "Android refused the Live foreground service: " + (it.message ?: "unknown service error."))
      stopSelf(startId)
    }
    if (started.isSuccess) {
      liveMode = true
      report("started", "Live Island service is running.")
      if (Build.VERSION.SDK_INT >= 23 && !Settings.canDrawOverlays(this)) {
        report("permission_required", "Allow Avan to display over other apps to show Island Mode.")
      }
      render()
    }
    return START_NOT_STICKY
  }

  private fun keepTransientAlive() {
    if (!liveMode) {
      main.removeCallbacks(stopTransient)
      main.postDelayed(stopTransient, REPLY_LIFETIME_MS)
    }
  }

  private fun prepareForReply() {
    main.removeCallbacks(clearText)
    latest = ""
    pendingMark = null
    removeMark()
    render()
    keepTransientAlive()
  }

  private fun show(spot: IntArray?) {
    main.removeCallbacks(clearText)
    main.postDelayed(clearText, (4_000L + latest.length * 50L).coerceAtMost(14_000L))
    keepTransientAlive()
    removeMark()
    pendingMark = spot
    render()
  }

  private fun clearLatest() {
    main.removeCallbacks(clearText)
    latest = ""
    pendingMark = null
    removeMark()
    render()
  }

  private fun spot(value: String): IntArray? {
    val match = tag.find(value) ?: return null
    val values = match.groupValues[2].split(",").map { it.trim().toIntOrNull() ?: return null }
    when (match.groupValues[1]) {
      "at" -> {
        if (values.size != 2 || values.any { it !in 0..1000 }) return null
        return intArrayOf(values[0], values[1], values[0], values[1])
      }
      "box" -> {
        if (values.size != 4 || values.any { it !in 0..1000 }) return null
        if (values[2] <= values[0] || values[3] <= values[1]) return null
        return values.toIntArray()
      }
      "px" -> {
        if (values.size != 4 || values[2] < 0 || values[3] < 0) return null
        val metrics = DisplayMetrics()
        @Suppress("DEPRECATION")
        getSystemService(WindowManager::class.java).defaultDisplay.getRealMetrics(metrics)
        if (metrics.widthPixels <= 0 || metrics.heightPixels <= 0) return null
        val (cx, cy, width, height) = values
        if (cx !in 0..metrics.widthPixels || cy !in 0..metrics.heightPixels) return null
        val x1 = ((cx - width / 2.0) * 1000 / metrics.widthPixels).roundToInt().coerceIn(0, 1000)
        val y1 = ((cy - height / 2.0) * 1000 / metrics.heightPixels).roundToInt().coerceIn(0, 1000)
        val x2 = ((cx + width / 2.0) * 1000 / metrics.widthPixels).roundToInt().coerceIn(0, 1000)
        val y2 = ((cy + height / 2.0) * 1000 / metrics.heightPixels).roundToInt().coerceIn(0, 1000)
        return intArrayOf(x1, y1, x2, y2)
      }
    }
    return null
  }

  private fun render() {
    if (!away || (!liveMode && latest.isBlank())) {
      removeIsland()
      removeMark()
      return
    }
    if (Build.VERSION.SDK_INT >= 23 && !Settings.canDrawOverlays(this)) {
      removeIsland()
      removeMark()
      if (!overlayPermissionWarningShown) {
        overlayPermissionWarningShown = true
        report("permission_required", "برای نمایش آیلند، مجوز «نمایش روی برنامه‌های دیگر» را فعال کن.")
      }
      return
    }
    overlayPermissionWarningShown = false
    if (island == null) addIsland()
    label?.text = latest
    label?.visibility = if (latest.isEmpty()) View.GONE else View.VISIBLE
    val target = pendingMark
    if (target != null && mark == null) showMark(target)
    else if (mark == null) positionIsland(null)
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
      if (Build.VERSION.SDK_INT >= 26) WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY else WindowManager.LayoutParams.TYPE_PHONE,
      WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE,
      PixelFormat.TRANSLUCENT,
    )
    params.gravity = Gravity.TOP or Gravity.LEFT
    val screen = DisplayMetrics()
    @Suppress("DEPRECATION")
    getSystemService(WindowManager::class.java).defaultDisplay.getRealMetrics(screen)
    params.x = (screen.widthPixels - (58 * dp).toInt()).coerceAtLeast(0) / 2
    params.y = (32 * dp).toInt()
    val attached = runCatching {
      getSystemService(WindowManager::class.java).addView(row, params)
    }.onFailure {
      report("overlay_error", "Android could not display the Island overlay: " + (it.message ?: "WindowManager rejected the view."))
    }.isSuccess
    if (!attached) return
    island = row
    islandParams = params
    label = text
    positionIsland(null)
  }

  private fun positionIsland(spot: IntArray?) {
    val view = island ?: return
    val params = islandParams ?: return
    view.post {
      if (island !== view) return@post
      val metrics = DisplayMetrics()
      @Suppress("DEPRECATION")
      getSystemService(WindowManager::class.java).defaultDisplay.getRealMetrics(metrics)
      if (metrics.widthPixels <= 0 || metrics.heightPixels <= 0) return@post
      val width = view.width.takeIf { it > 0 } ?: (58 * resources.displayMetrics.density).toInt()
      val height = view.height.takeIf { it > 0 } ?: (42 * resources.displayMetrics.density).toInt()
      val centerX = if (spot == null) metrics.widthPixels / 2 else
        (spot[0] + spot[2]) * metrics.widthPixels / 2000
      val top = if (spot == null) 0 else spot[1] * metrics.heightPixels / 1000
      val bottom = if (spot == null) 0 else spot[3] * metrics.heightPixels / 1000
      val gap = (24 * resources.displayMetrics.density).toInt()
      params.gravity = Gravity.TOP or Gravity.LEFT
      params.x = (centerX - width / 2).coerceIn(0, (metrics.widthPixels - width).coerceAtLeast(0))
      params.y = if (spot == null) (32 * resources.displayMetrics.density).toInt()
        else if (bottom + gap + height <= metrics.heightPixels) bottom + gap
        else (top - gap - height).coerceAtLeast(0)
      runCatching { getSystemService(WindowManager::class.java).updateViewLayout(view, params) }
        .onFailure { report("overlay_error", "Android could not reposition the Island overlay.") }
    }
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
      if (Build.VERSION.SDK_INT >= 26) WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY else WindowManager.LayoutParams.TYPE_PHONE,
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
    val added = runCatching { windows.addView(view, params) }
      .onFailure { report("overlay_error", "Android could not draw the screen marker: " + (it.message ?: "WindowManager rejected the view.")) }
      .isSuccess
    if (!added) return
    mark = view
    main.postDelayed(clearMark, 10_000L)
    positionIsland(spot)
  }

  private fun removeMark() {
    main.removeCallbacks(clearMark)
    mark?.let { view -> runCatching { getSystemService(WindowManager::class.java).removeView(view) } }
    mark = null
  }

  private fun removeIsland() {
    island?.let { view -> runCatching { getSystemService(WindowManager::class.java).removeView(view) } }
    island = null
    islandParams = null
    label = null
  }

  override fun onConfigurationChanged(newConfig: Configuration) {
    super.onConfigurationChanged(newConfig)
    main.post {
      removeIsland()
      removeMark()
      render()
    }
  }

  override fun onDestroy() {
    if (current === this) current = null
    main.removeCallbacks(clearText)
    main.removeCallbacks(clearMark)
    main.removeCallbacks(stopTransient)
    latest = ""
    removeIsland()
    removeMark()
    if (liveMode) report("stopped")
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
