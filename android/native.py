""""Add the phone-only parts (mic, background Live, floating island) to the generated Gradle project."""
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
    perms = "".join(f'<uses-permission android:name="android.permission.{n}" />\\n    ' for n in names)
    service = ('    <service android:name=".KiraService" android:exported="false" '
               'android:foregroundServiceType="microphone|mediaPlayback" />\\n    </application>')
    xml, count = re.subn(r"<application\\b", lambda m: perms + m.group(0), xml, count=1)
    assert count == 1 and "</application>" in xml, "unexpected AndroidManifest.xml"
    manifest.write_text(xml.replace("</application>", service))

activity = next(main.rglob("MainActivity.kt"))
source = activity.read_text()
if "KiraActivity()" not in source:
    source, count = re.subn(r"\\bTauriActivity\\(\\)", "KiraActivity()", source)
    assert count == 1, "MainActivity no longer extends TauriActivity"
    activity.write_text(source)
shutil.copy(here / "KiraNative.kt", activity.parent)

# KiraNative.kt already renders the island cat through CatView. Do not patch
# its layout using a stale source anchor: the old mutation expected
# addView(it, params), while the current implementation uses addView(row, params).
