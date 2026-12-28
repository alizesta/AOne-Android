import { listenLiveReplies } from "../components/live-island.js";
import { isGeminiLiveReady } from "../chat/live-status.js";
import { call } from "../bridge/call.js";
import { installAndroidShell } from "./android-shell.js";
import { installAndroidFixes } from "../../../android/fixes.js";

// Android only: tells the native shell when Live is on and what was answered, for the background
// service and the floating island. Does nothing where window.KiraAndroid is absent.
export function installAndroidLive() {
  const hasNativeBridge = Boolean(window?.KiraAndroid?.live);
  if (!/Android/i.test(navigator.userAgent) && !hasNativeBridge) return;
  installAndroidShell();
  installAndroidFixes();
  const native = () => /** @type {any} */ (window).KiraAndroid;
  let live = false;
  listenLiveReplies(text => native()?.reply(String(text)));
  setInterval(async () => {
    if (!native()) return;
    try {
      const on = isGeminiLiveReady(await call("voice.status", {}, "kira"));
      if (on !== live) {
        live = on;
        native().live(on);
      }
    } catch { /* the core is not ready yet */ }
  }, 2000);
}
