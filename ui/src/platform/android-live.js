import { listenLiveReplies } from "../components/live-island.js";
import { createReplyCollector } from "../components/island-reply.js";
import { subscribeEvents } from "../bridge/call.js";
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
  const stopLiveReplies = listenLiveReplies(text => native()?.reply(String(text)));

  // Desktop Island also shows completed ordinary requests, not only Gemini Live transcripts.
  let active = true;
  let unlisten;
  const collect = createReplyCollector((text, point) => {
    const marker = point?.px
      ? " [[px:" + point.px.join(",") + "]]"
      : point?.w
        ? " [[box:" + [
          Math.round(point.x - point.w / 2), Math.round(point.y - point.h / 2),
          Math.round(point.x + point.w / 2), Math.round(point.y + point.h / 2)
        ].join(",") + "]]"
        : point
          ? " [[at:" + Math.round(point.x) + "," + Math.round(point.y) + "]]"
          : "";
    native()?.reply(String(text) + marker);
  });
  void subscribeEvents(collect).then(stop => {
    if (active) unlisten = stop;
    else stop();
  }).catch(() => { /* event transport may not be ready during startup */ });

  const poll = setInterval(async () => {
    if (!native()) return;
    try {
      const on = isGeminiLiveReady(await call("voice.status", {}, "kira"));
      if (on !== live) {
        live = on;
        native().live(on);
      }
    } catch { /* the core is not ready yet */ }
  }, 2000);

  return () => {
    active = false;
    unlisten?.();
    stopLiveReplies();
    clearInterval(poll);
  };
}
