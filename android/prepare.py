"""Turn the mirrored desktop Tauri crate into an Android one, in the CI checkout only."""
import json
import pathlib
import re
import shutil

tauri = pathlib.Path("ui/src-tauri")
# Install the Android-only speech bridge into the mirrored UI build, not the desktop source.
speech_source = pathlib.Path("android/android-speech.js")
speech_target = pathlib.Path("ui/src/android-speech.js")
shutil.copy(speech_source, speech_target)
entry = pathlib.Path("ui/src/main.jsx")
entry_source = entry.read_text()
speech_import = 'import { installAndroidSpeech } from "./android-speech.js";'
mobile_import = 'import { installMobileShell } from "./mobile.js";'
if speech_import not in entry_source:
    if mobile_import not in entry_source:
        raise RuntimeError("The Android UI entry no longer imports installMobileShell")
    entry_source = entry_source.replace(mobile_import, mobile_import + "\\n" + speech_import, 1)
speech_call = "  installAndroidSpeech();"
mobile_call = "  installMobileShell();"
if speech_call not in entry_source:
    if mobile_call not in entry_source:
        raise RuntimeError("The Android UI entry no longer installs the mobile shell")
    entry_source = entry_source.replace(mobile_call, mobile_call + "\\n" + speech_call, 1)
entry.write_text(entry_source)

shutil.copy("android/lib.rs", tauri / "src/lib.rs")
shutil.copy("android/keystore.rs", tauri / "src/keystore.rs")

cargo = (tauri / "Cargo.toml").read_text()
cargo = cargo.replace('"tray-icon", ', "")
cargo = re.sub(r"(?m)^tauri-plugin-global-shortcut.*\n", "", cargo)
# Used by the Android Keystore vault.
cargo, count = re.subn(r"(?m)^(aone-app = .*)$", r'\1\naone-core = { path = "../../rust/aone-core" }\njni = "0.21"', cargo)
assert count == 1, "aone-app dependency not found (was the project renamed again?)"
cargo = cargo.replace("[[bin]]", '[lib]\nname = "kira_mobile"\ncrate-type = ["staticlib", "cdylib", "rlib"]\n\n[[bin]]', 1)
# Unstripped debug symbols were about 240 MB of a 300 MB APK.
cargo += '\n[profile.dev]\nstrip = true\ndebug = 0\nopt-level = "s"\n'
(tauri / "Cargo.toml").write_text(cargo)
(tauri / "src/main.rs").write_text("fn main() {\n    kira_mobile::run();\n}\n")

config = json.loads((tauri / "tauri.conf.json").read_text())
# Kept stable across the rename so installs and their data carry over.
config["identifier"] = "com.kira.app"
config["app"]["windows"] = [{"label": "main", "title": config.get("productName", "AOne")}]
config["bundle"].pop("resources", None)
config["bundle"]["targets"] = "all"
# AAudio (libaaudio), used for voice, exists from API 26.
config["bundle"]["android"] = {"minSdkVersion": 26}
# Runs during `tauri android build`, after `android init` has created the Gradle project.
config["build"]["beforeBuildCommand"] += f' && python3 "{pathlib.Path("android/native.py").resolve()}"'
(tauri / "tauri.conf.json").write_text(json.dumps(config, indent=2))

capability = json.loads((tauri / "capabilities/main-window.json").read_text())
capability.pop("$schema", None)
capability["permissions"] = [
    p for p in capability["permissions"]
    if p.startswith(("allow-aone-host", "core:event", "clipboard-manager", "dialog", "fs", "notification"))
]
(tauri / "capabilities/main-window.json").write_text(json.dumps(capability, indent=2))
(tauri / "capabilities/companion-window.json").unlink()

build = (tauri / "build.rs").read_text()
build = re.sub(r"commands\(&\[[^\]]*\]\)", 'commands(&["aone_host_dispatch"])', build)
(tauri / "build.rs").write_text(build)

# Gradle calls `npm run tauri` while building the APK, so the script must exist.
package_path = pathlib.Path("ui/package.json")
package = json.loads(package_path.read_text())
package["scripts"]["tauri"] = "tauri"
package_path.write_text(json.dumps(package, indent=2))
