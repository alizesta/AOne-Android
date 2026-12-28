"""Patch the generated Tauri Android project with Kira's native runtime pieces."""
import os
import pathlib
import re
import shutil
import time
import xml.etree.ElementTree as ET

here = pathlib.Path(__file__).resolve().parent
app_dir = here.parent / "ui/src-tauri/gen/android/app"
main = app_dir / "src/main"
manifest = main / "AndroidManifest.xml"

ANDROID_NS = "http://schemas.android.com/apk/res/android"
ET.register_namespace("android", ANDROID_NS)
android = f"{{{ANDROID_NS}}}"

tree = ET.parse(manifest)
root = tree.getroot()
application = root.find("application")
if application is None:
    raise RuntimeError("AndroidManifest.xml has no application element")

permissions = {
    "RECORD_AUDIO",
    "MODIFY_AUDIO_SETTINGS",
    "FOREGROUND_SERVICE",
    "FOREGROUND_SERVICE_MICROPHONE",
    "FOREGROUND_SERVICE_MEDIA_PLAYBACK",
    "SYSTEM_ALERT_WINDOW",
    "POST_NOTIFICATIONS",
}
existing_permissions = {
    item.get(android + "name", "")
    for item in root.findall("uses-permission")
}
for permission in sorted(permissions - existing_permissions):
    ET.SubElement(root, "uses-permission", {android + "name": f"android.permission.{permission}"})

service_name = ".KiraService"
services = application.findall("service")
if not any(item.get(android + "name") == service_name for item in services):
    ET.SubElement(application, "service", {
        android + "name": service_name,
        android + "exported": "false",
        android + "foregroundServiceType": "microphone|mediaPlayback",
    })

activities = [
    item for item in application.findall("activity")
    if item.get(android + "name", "").rsplit(".", 1)[-1] == "MainActivity"
]
if len(activities) != 1:
    raise RuntimeError(f"Expected one MainActivity in AndroidManifest.xml, found {len(activities)}")
activities[0].set(android + "windowSoftInputMode", "adjustResize")
tree.write(manifest, encoding="utf-8", xml_declaration=True)

activity = next(main.rglob("MainActivity.kt"))
source = activity.read_text(encoding="utf-8")
if "KiraActivity()" not in source:
    source, count = re.subn(r"\\bTauriActivity\\(\\)", "KiraActivity()", source, count=1)
    if count != 1:
        raise RuntimeError("MainActivity no longer extends TauriActivity")
    activity.write_text(source, encoding="utf-8")
shutil.copy(here / "KiraNative.kt", activity.parent / "KiraNative.kt")

# Every CI build gets a strictly increasing versionCode so Android can upgrade
# the installed app without uninstalling it.
gradle = app_dir / "build.gradle.kts"
gradle_source = gradle.read_text(encoding="utf-8")
pattern = re.compile(r"(?m)^(\\s*versionCode\\s*=\\s*)(\\d+)\\s*$")
matches = list(pattern.finditer(gradle_source))
if len(matches) != 1:
    raise RuntimeError(f"Expected one versionCode in {gradle}, found {len(matches)}")
current_code = int(matches[0].group(2))
build_number = int(os.environ.get("ANDROID_BUILD_NUMBER", "0") or 0)
version_code = max(int(time.time()) + build_number, current_code + 1)
if version_code > 2_100_000_000:
    raise RuntimeError(f"Android versionCode is out of range: {version_code}")
gradle_source = pattern.sub(lambda match: f"{match.group(1)}{version_code}", gradle_source, count=1)
gradle.write_text(gradle_source, encoding="utf-8")
print(f"[Android] Manifest patched; versionCode={version_code}")
