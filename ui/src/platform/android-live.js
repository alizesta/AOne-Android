import { createElement } from "react";
import { createRoot } from "react-dom/client";
import { listenLiveReplies } from "../components/live-island.js";
import { isGeminiLiveReady } from "../chat/live-status.js";
import { MoodCard } from "../chat/MoodCard.jsx";
import { call } from "../bridge/call.js";
import { installAndroidShell } from "./android-shell.js";
import { installAndroidFixes } from "../../../android/fixes.js";

// AOne's mood bar sits where the greeting used to be.
function installMoodBar() {
  const holder = document.createElement("div");
  holder.className = "aone-android-mood";
  const view = createRoot(holder);
  let fa = null;
  const sync = () => {
    const next = document.documentElement.lang === "fa";
    if (next !== fa) {
      fa = next;
      view.render(createElement(MoodCard, { fa, call, characterId: "kira", busy: false }));
    }
    const header = document.querySelector(".aone-chat-header");
    if (header && header.previousElementSibling !== holder) header.before(holder);
  };
  new MutationObserver(sync).observe(document.body, { childList: true, subtree: true });
  sync();
}

// Android only: tells the native shell when Live is on and what was answered, for the background
// service and the floating island. Does nothing where window.KiraAndroid is absent.
export function installAndroidLive() {
  const hasNativeBridge = Boolean(window?.KiraAndroid?.live);
  if (!/Android/i.test(navigator.userAgent) && !hasNativeBridge) return;
  installAndroidShell();
  installAndroidFixes();
  installMoodBar();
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
