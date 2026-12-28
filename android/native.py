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
queries = root.find("queries")
if queries is None:
    queries = ET.Element("queries")
    root.insert(0, queries)
intent = ET.SubElement(queries, "intent")
ET.SubElement(intent, "action", {android + "name": "android.speech.RecognitionService"})
application = root.find("application")
if application is None:
    raise RuntimeError("AndroidManifest.xml has no application element")

permissions = {
    "RECORD_AUDIO", "CAMERA",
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
camera_feature = root.find("uses-feature[@android:name='android.hardware.camera.any']", {"android": ANDROID_NS})
if camera_feature is None:
    ET.SubElement(root, "uses-feature", {
        android + "name": "android.hardware.camera.any",
        android + "required": "false",
    })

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
    source, count = re.subn(r"\bTauriActivity\(\)", "KiraActivity()", source, count=1)
    if count != 1:
        raise RuntimeError("MainActivity no longer extends TauriActivity")
    activity.write_text(source, encoding="utf-8")
shutil.copy(here / "KiraNative.kt", activity.parent / "KiraNative.kt")

# The Tauri Android Gradle template reads version metadata from tauri.properties.
# Keep the generated versionCode monotonic without relying on a checked-in generated directory.
properties = app_dir / "tauri.properties"
property_lines = properties.read_text(encoding="utf-8").splitlines() if properties.exists() else []
version_key = "tauri.android.versionCode"
current_code = 0
for line in property_lines:
    stripped = line.strip()
    if stripped.startswith(version_key + "="):
        raw = stripped.split("=", 1)[1].strip()
        if raw.isdigit():
            current_code = int(raw)
        break

build_number = int(os.environ.get("ANDROID_BUILD_NUMBER", "0") or 0)
version_code = max(int(time.time()) + build_number, current_code + 1)
if not 1 <= version_code <= 2_100_000_000:
    raise RuntimeError(f"Android versionCode is out of range: {version_code}")

updated = False
for index, line in enumerate(property_lines):
    if line.strip().startswith(version_key + "="):
        property_lines[index] = f"{version_key}={version_code}"
        updated = True
        break
if not updated:
    property_lines.append(f"{version_key}={version_code}")
properties.write_text("\n".join(property_lines).rstrip() + "\n", encoding="utf-8")
print(f"[Android] Manifest patched; versionCode={version_code}")
