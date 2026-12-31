import React from "react";
import { createRoot } from "react-dom/client";
import App from "./App.jsx";
import { installNativePlatform } from "./platform/native-platform.js";
import { installErrorReporter } from "./platform/error-report.js";
import { installTooltips } from "./tooltips.js";
import { installScreenshotViewer } from "./chat/screenshot-viewer.js";
import { installShortcuts } from "../packages/settings/src/shortcuts.js";
import { call } from "./bridge/call.js";
import { keepFreeModelsEnabled } from "./free-models.js";
import { installEffortPicker } from "./chat/effort-picker.js";
import { forwardLiveReplies } from "./components/live-island.js";
import { forwardVisionState } from "./components/vision-indicator.js";
import { installFontPicker } from "./font-picker.js";
import "@aone/tokens/styles.css";
import "@aone/glass/styles.css";
import "./styles.css";
import "@fontsource-variable/inter";
import "./reference.css";
import "./neon.css";
import "./settings-neon.css";
import "./ui-fixes.css";
import "./character-theme.css";
import "./motion.css";
import "./color.css";
import "./companion.css";
import "./chat.css";
import "./mobile.css";
import { installMobileShell } from "./mobile.js";
import { IS_ANDROID } from "./platform/is-android.js";
import { installAndroidFixes } from "./platform/android-fixes.js";
import { installAndroidSpeech } from "./platform/android-speech.js";
import { installAndroidVision } from "./platform/android-vision.js";
import { installAndroidChat } from "./platform/android-chat.js";
import { installModelSheet } from "./platform/android-model-sheet.js";
import { installAndroidLight } from "./platform/android-light.js";
import "./platform/android-ux.css";
import "./platform/android-light.css";
import "./platform/android-settings.css";
import "./neon-lilac.css";
import "./liquid.css";
import "./settings-sidebar.css";
import "./conversation-rail.css";
import "./button-motion.css";
import "./chat-replies.css";
import { installThemePicker } from "./theme-picker.js";
import { installWallpaperPicker } from "./wallpaper-picker.js";
import { installPersonaEditor } from "./persona-editor.js";

if (new URLSearchParams(window.location.search).get("window") === "companion") {
  document.documentElement.dataset.aoneCompanion = "true";
}

installNativePlatform();
installErrorReporter((command, payload) => call(command, payload, "kira"));
installTooltips();
installScreenshotViewer();
installThemePicker();
installWallpaperPicker();
installFontPicker(import.meta.glob("./fonts/*.{ttf,otf,woff,woff2}", { eager: true, query: "?url", import: "default" }));
if (document.documentElement.dataset.aoneCompanion !== "true") {
  installShortcuts();
  installMobileShell();
  if (IS_ANDROID) {
    // Bridge events are forwarded window → document before speech and camera listeners attach.
    installAndroidLight();
    installAndroidFixes();
    installAndroidSpeech();
    installAndroidVision();
    installAndroidChat();
    installModelSheet();
  }
  keepFreeModelsEnabled((command, payload) => call(command, payload, "kira"));
  installEffortPicker((command, payload) => call(command, payload, "kira"));
  installPersonaEditor((command, payload) => call(command, payload, "kira"));
  forwardLiveReplies((command, payload) => call(command, payload, "kira"));
  forwardVisionState((command, payload) => call(command, payload, "kira"));
}

createRoot(document.getElementById("root")).render(<React.StrictMode><App /></React.StrictMode>);
