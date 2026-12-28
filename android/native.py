"""Add the phone-only parts (mic, background Live, floating island) to the generated Gradle project."""
import pathlib
import re
import shutil

here = pathlib.Path(__file__).resolve().parent
main = here.parent / "ui/src-tauri/gen/android/app/src/main"

manifest = main / "AndroidManifest.xml"
xml = manifest.read_text()
if "KiraService" not in xml:
    names = ["RECORD_AUDIO", "MODIFY_AUDIO_SETTINGS", "FOREGROUND_SERVICE", "FOREGROUND_SERVICE_MICROPHONE",
             "FOREGROUND_SERVICE_MEDIA_PLAYBACK", "SYSTEM_ALERT_WINDOW", "POST_NOTIFICATIONS"]
    perms = "".join(f'<uses-permission android:name="android.permission.{n}" />\n    ' for n in names)
    service = ('    <service android:name=".KiraService" android:exported="false" '
               'android:foregroundServiceType="microphone|mediaPlayback" />\n    </application>')
    xml, count = re.subn(r"<application\b", lambda m: perms + m.group(0), xml, count=1)
    assert count == 1 and "</application>" in xml, "unexpected AndroidManifest.xml"
    manifest.write_text(xml.replace("</application>", service))

activity = next(main.rglob("MainActivity.kt"))
source = activity.read_text()
if "KiraActivity()" not in source:
    source, count = re.subn(r"\bTauriActivity\(\)", "KiraActivity()", source)
    assert count == 1, "MainActivity no longer extends TauriActivity"
    activity.write_text(source)
shutil.copy(here / "KiraNative.kt", activity.parent)

# The island's cat, same outline as the desktop one (CompanionWindow.jsx).
STROKE = 'android:strokeColor="#e2839b" android:strokeWidth="1.8" android:strokeLineCap="round" android:strokeLineJoin="round"'
FILL = 'android:fillColor="#e2839b"'
paths = [
    ("M3,11V3.6c0,-0.8 0.9,-1.1 1.4,-0.6L8.6,6.3c2.1,-0.6 4.7,-0.6 6.8,0L19.6,3c0.5,-0.5 1.4,-0.2 1.4,0.6V11c0,5.5 -3.8,9.6 -9,9.6S3,16.5 3,11z", STROKE),
    ("M7.1,11.6a1.2,1.5 0,1 0,2.4 0a1.2,1.5 0,1 0,-2.4 0zM14.5,11.6a1.2,1.5 0,1 0,2.4 0a1.2,1.5 0,1 0,-2.4 0z", FILL),
    ("M11.2,15.6h1.6l-0.8,0.9z", FILL),
    ("M10.2,17.8c0.7,0.5 1.3,0.4 1.8,-0.2c0.5,0.6 1.1,0.7 1.8,0.2", STROKE),
]
drawable = main / "res/drawable"
drawable.mkdir(parents=True, exist_ok=True)
(drawable / "kira_cat.xml").write_text(
    '<vector xmlns:android="http://schemas.android.com/apk/res/android" android:width="28dp" '
    'android:height="28dp" android:viewportWidth="24" android:viewportHeight="24">'
    + "".join(f'<path android:pathData="{d}" {style} />' for d, style in paths) + "</vector>")

native = activity.parent / "KiraNative.kt"
code = native.read_text()
anchor = "      getSystemService(WindowManager::class.java).addView(it, params)\n"
assert anchor in code, "the island layout moved in KiraNative.kt"
native.write_text(code.replace(anchor,
    "      it.setCompoundDrawablesRelativeWithIntrinsicBounds(R.drawable.kira_cat, 0, 0, 0)\n"
    "      it.compoundDrawablePadding = (10 * dp).toInt()\n"
    "      it.gravity = Gravity.CENTER_VERTICAL\n" + anchor))
