"""Turn the mirrored desktop Tauri crate into an Android one, in the CI checkout only."""
import json
import pathlib
import re
import shutil

tauri = pathlib.Path("ui/src-tauri")
# Install Android-only UI overlays into the generated build, never into desktop source.
fixes_source = pathlib.Path("android/fixes.js")
fixes_target = pathlib.Path("ui/src/android-fixes.js")
shutil.copy(fixes_source, fixes_target)
fixes_text = fixes_target.read_text()
fixes_text = fixes_text.replace('import "./fixes.css";', "", 1)
fixes_target.write_text(fixes_text)
shutil.copy("android/fixes.css", "ui/src/android-fixes.css")\n\n# Install Android-only composer and theme styles after upstream sync.\nshutil.copy("android/android-ux.css", "ui/src/platform/android-ux.css")

# Install the Android-only speech bridge into the mirrored UI build, not the desktop source.
speech_source = pathlib.Path("android/android-speech.js")
speech_target = pathlib.Path("ui/src/android-speech.js")
shutil.copy(speech_source, speech_target)
entry = pathlib.Path("ui/src/main.jsx")
entry_source = entry.read_text()
speech_import = 'import { installAndroidSpeech } from "./android-speech.js";'
mobile_import = 'import { installMobileShell } from "./mobile.js";'
mobile_css_import = 'import "./liquid.css";'
fixes_css_import = 'import "./android-fixes.css";'
fixes_import = 'import { installAndroidFixes } from "./android-fixes.js";'
if fixes_css_import not in entry_source:
    if mobile_css_import not in entry_source:
        raise RuntimeError("The Android UI entry no longer imports the mobile styles")
    entry_source = entry_source.replace(mobile_css_import, mobile_css_import + "\n" + fixes_css_import, 1)
if fixes_import not in entry_source:
    if mobile_import not in entry_source:
        raise RuntimeError("The Android UI entry no longer imports installMobileShell")
    entry_source = entry_source.replace(mobile_import, mobile_import + "\n" + fixes_import, 1)
if speech_import not in entry_source:
    if fixes_import not in entry_source:
        raise RuntimeError("The Android UI entry no longer imports installAndroidFixes")
    entry_source = entry_source.replace(fixes_import, fixes_import + "\n" + speech_import, 1)
speech_call = "  installAndroidSpeech();"
mobile_call = "  installMobileShell();"
fixes_call = "  installAndroidFixes();"
if fixes_call not in entry_source:
    if mobile_call not in entry_source:
        raise RuntimeError("The Android UI entry no longer installs the mobile shell")
    entry_source = entry_source.replace(mobile_call, mobile_call + "\n" + fixes_call, 1)
if speech_call not in entry_source:
    if fixes_call not in entry_source:
        raise RuntimeError("The Android UI entry no longer installs Android UI fixes")
    entry_source = entry_source.replace(fixes_call, fixes_call + "\n" + speech_call, 1)
# Add the Android-only camera bridge to the mirrored UI build, not upstream desktop source.
vision_source = pathlib.Path("android/android-vision.js")
vision_target = pathlib.Path("ui/src/android-vision.js")
shutil.copy(vision_source, vision_target)
vision_import = 'import { installAndroidVision } from "./android-vision.js";'
if vision_import not in entry_source:
    entry_source = entry_source.replace(speech_import, speech_import + "\n" + vision_import, 1)
vision_call = "  installAndroidVision();"
if vision_call not in entry_source:
    entry_source = entry_source.replace(speech_call, speech_call + "\n" + vision_call, 1)
entry.write_text(entry_source)

# Patch only the generated Android UI bundle: the desktop source retains its screen-capture flow.
chat_workspace = pathlib.Path("ui/src/chat/ChatWorkspace.jsx")
chat_source = chat_workspace.read_text()
toggle_anchor = "  const toggleEye = async () => {\n    if (liveBusy) return;"
if "const toggleAndroidEye = async () => {" not in chat_source:
    if toggle_anchor not in chat_source:
        raise RuntimeError("The Android ChatWorkspace Eye toggle anchor has changed")
    android_toggle = '''  useEffect(() => {
    const paused = () => {
      setEyeEnabled(false);
      setCaptureAvailable(false);
    };
    window.addEventListener("aone-android-vision-paused", paused);
    return () => window.removeEventListener("aone-android-vision-paused", paused);
  }, []);

  const toggleAndroidEye = async () => {
    if (liveBusy) return;
    setLiveBusy(true);
    const id = activeCharacterRef.current;
    const turningOn = !eyeEnabled;
    let startedLive = false;
    try {
      if (turningOn) {
        await window.aoneAndroidVision.requestPermission();
        await call("vision.set_eye_enabled", { enabled: true, user_confirmed: true }, id);
        if (!liveActive) {
          startedLive = true;
          await startLive(id, { requireGeminiLive: true });
        } else {
          await waitForLiveReady(id);
        }
        await call("vision.start_live", { user_confirmed: true }, id);
        await window.aoneAndroidVision.start();
        setEyeEnabled(true);
        setCaptureAvailable(true);
      } else {
        window.aoneAndroidVision.stop();
        await call("vision.stop_live", {}, id);
        await stopLive();
        await call("vision.set_eye_enabled", { enabled: false, user_confirmed: true }, id);
        setEyeEnabled(false);
        setCaptureAvailable(false);
      }
    } catch (error) {
      if (turningOn) {
        try { window.aoneAndroidVision.stop(); } catch { /* Camera may not have opened. */ }
        try { await call("vision.stop_live", {}, id); } catch { /* Keep the original error. */ }
        if (startedLive) { try { await stopLive(); } catch { /* Voice may already have stopped. */ } }
        try { await call("vision.set_eye_enabled", { enabled: false, user_confirmed: true }, id); } catch { /* Keep the original error. */ }
        setEyeEnabled(false);
        setCaptureAvailable(false);
      }
      failStatus(error);
    } finally {
      setLiveBusy(false);
      void refreshLive();
    }
  };

  const toggleEye = async () => {
    if (window.aoneAndroidVision?.available) return toggleAndroidEye();
    if (liveBusy) return;''';
    chat_source = chat_source.replace(toggle_anchor, android_toggle, 1);
    chat_workspace.write_text(chat_source);
# Install and patch the Android-only scroll anchor in the generated UI, not upstream desktop source.
scroll_source = pathlib.Path("android/scroll-anchor.js")
scroll_target = pathlib.Path("ui/src/chat/scroll-anchor.js")
shutil.copy(scroll_source, scroll_target)
list_path = pathlib.Path("ui/src/chat/message-list.jsx")
list_source = list_path.read_text()
react_import = 'import React, { useEffect, useMemo, useRef, useState } from "react";'
if react_import in list_source:
    list_source = list_source.replace(
        react_import,
        'import React, { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";',
        1,
    )
time_import = 'import { parseStoredTimestamp } from "./timestamps.js";'
anchor_import = 'import { scrollTopForAnchor } from "./scroll-anchor.js";'
if anchor_import not in list_source:
    if time_import not in list_source:
        raise RuntimeError("The Android message-list timestamp import anchor has changed")
    list_source = list_source.replace(time_import, time_import + "\n" + anchor_import, 1)

item_count_marker = '  const itemCount = rendered.length + (hasStreaming ? 1 : 0);'
anchor_refs = """  const renderedRef = useRef(rendered);
  const streamingRef = useRef(hasStreaming);
  const anchorRef = useRef(null);
  renderedRef.current = rendered;
  streamingRef.current = hasStreaming;
"""
if "const anchorRef = useRef(null);" not in list_source:
    if item_count_marker not in list_source:
        raise RuntimeError("The Android message-list item count anchor has changed")
    list_source = list_source.replace(item_count_marker, item_count_marker + "\n" + anchor_refs.rstrip(), 1)

conversation_reset = """    stickToBottom.current = true;
    const element = viewportRef.current;"""
if "anchorRef.current = null;" not in list_source:
    if conversation_reset not in list_source:
        raise RuntimeError("The Android message-list conversation reset anchor has changed")
    list_source = list_source.replace(
        conversation_reset,
        """    stickToBottom.current = true;
    anchorRef.current = null;
    const element = viewportRef.current;""",
        1,
    )

update_marker = """    const update = () => {
      const distance = element.scrollHeight - element.scrollTop - element.clientHeight;
      stickToBottom.current = distance < 150;
      setViewport({ top: element.scrollTop, height: element.clientHeight });
      onNearBottom?.(stickToBottom.current);
    };"""
update_replacement = """    const update = () => {
      const distance = element.scrollHeight - element.scrollTop - element.clientHeight;
      stickToBottom.current = distance < 150;

      // Preserve the first visible message when history is prepended or row heights above it change.
      const bounds = element.getBoundingClientRect();
      let anchor = null;
      for (const node of element.querySelectorAll("[data-virtual-index]")) {
        const rect = node.getBoundingClientRect();
        if (rect.bottom <= bounds.top) continue;
        const index = Number(node.getAttribute("data-virtual-index"));
        const item = index >= 0 && index < renderedRef.current.length
          ? renderedRef.current[index]
          : index === renderedRef.current.length && streamingRef.current
            ? { id: "__streaming__" }
            : null;
        if (item?.id) {
          anchor = { id: item.id, top: rect.top - bounds.top };
          break;
        }
      }
      anchorRef.current = anchor;

      setViewport({ top: element.scrollTop, height: element.clientHeight });
      onNearBottom?.(stickToBottom.current);
    };"""
if "const bounds = element.getBoundingClientRect();" not in list_source:
    if update_marker not in list_source:
        raise RuntimeError("The Android message-list scroll update anchor has changed")
    list_source = list_source.replace(update_marker, update_replacement, 1)

scroll_effect = """  useEffect(() => {
    const element = viewportRef.current;
    if (element && (!didInitialScroll.current || stickToBottom.current)) {
      element.scrollTop = element.scrollHeight;
      didInitialScroll.current = true;
    }
  }, [itemCount, streamingText, conversationId, measureVersion]);"""
anchor_effect = """  useLayoutEffect(() => {
    const element = viewportRef.current;
    const anchor = anchorRef.current;
    if (!element || stickToBottom.current || !anchor) return;
    const index = rendered.findIndex(item => String(item?.id || "") === String(anchor.id));
    if (index < 0) return;
    const target = scrollTopForAnchor(offsets, index, anchor.top);
    if (target !== null && Math.abs(element.scrollTop - target) > 1) {
      element.scrollTop = target;
    }
  }, [rendered, offsets, measureVersion, conversationId]);

""" + scroll_effect
if "scrollTopForAnchor(offsets, index, anchor.top)" not in list_source:
    if scroll_effect not in list_source:
        raise RuntimeError("The Android message-list auto-scroll effect anchor has changed")
    list_source = list_source.replace(scroll_effect, anchor_effect, 1)

if "useLayoutEffect" not in list_source or "scrollTopForAnchor(offsets, index, anchor.top)" not in list_source:
    raise RuntimeError("Android scroll anchor injection did not complete")
list_path.write_text(list_source)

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
