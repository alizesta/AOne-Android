import { call } from "../bridge/call.js";

export function installAndroidVision(doc = document) {
  const win = doc.defaultView;
  const native = () => /** @type {any} */ (win)?.KiraAndroid;
  if (!/Android/i.test(win?.navigator?.userAgent || "") || typeof native()?.camera !== "function") return false;

  let active = false;
  let frameInFlight = false;
  let waiter = null;

  const feedback = message => {
    win.dispatchEvent(new CustomEvent("aone-shell-feedback", {
      detail: { kind: "error", message: String(message || "Android camera failed.") }
    }));
  };

  const waitFor = expected => new Promise((resolve, reject) => {
    if (waiter) {
      waiter.reject(new Error("A camera operation is already in progress."));
      waiter = null;
    }
    const timer = win.setTimeout(() => {
      if (waiter?.expected === expected) waiter = null;
      reject(new Error("The Android camera did not respond in time."));
    }, 12000);
    waiter = {
      expected,
      resolve: value => { win.clearTimeout(timer); waiter = null; resolve(value); },
      reject: error => { win.clearTimeout(timer); waiter = null; reject(error); }
    };
  });

  const stopHostVision = async () => {
    await Promise.allSettled([
      call("vision.stop_live", {}, "kira"),
      call("vision.set_eye_enabled", { enabled: false, user_confirmed: true }, "kira")
    ]);
    win.dispatchEvent(new Event("aone-android-vision-paused"));
  };

  const stopForBackground = async () => {
    if (!active) return;
    active = false;
    try { native()?.camera?.("stop"); } catch { /* Activity may already be stopping. */ }
    await stopHostVision();
  };

  const receive = event => {
    const detail = event.detail || {};
    const type = String(detail.type || "");

    if (waiter && (type === waiter.expected || type === "error")) {
      if (type === "error" || detail.text === "denied") {
        waiter.reject(new Error(String(detail.text || "Android camera permission was denied.")));
      } else {
        waiter.resolve(detail);
      }
    }

    if (type === "frame" && active && !frameInFlight && typeof detail.b64 === "string" && detail.b64.length > 0) {
      frameInFlight = true;
      const androidCall = /** @type {any} */ (call);
      void androidCall("vision.android_frame", { frame_b64: detail.b64 }, "kira")
        .then(result => {
          if (result?.running !== true) throw new Error("Live Vision stopped before the camera frame was accepted.");
        })
        .catch(async error => {
          feedback(error instanceof Error ? error.message : String(error));
          await stopForBackground();
        })
        .finally(() => { frameInFlight = false; });
      return;
    }

    if (type === "paused") {
      void stopForBackground();
      return;
    }
    if (type === "error" && active) {
      feedback(detail.text);
      void stopForBackground();
    }
  };

  doc.addEventListener("aone-android-camera", receive);
  doc.addEventListener("visibilitychange", () => {
    if (doc.visibilityState === "hidden") void stopForBackground();
  });

  const api = Object.freeze({
    available: true,
    async requestPermission() {
      const result = waitFor("permission");
      native().camera("permission");
      await result;
      return true;
    },
    async start() {
      if (active) return true;
      const result = waitFor("started");
      native().camera("start");
      await result;
      active = true;
      return true;
    },
    stop() {
      active = false;
      try { native()?.camera?.("stop"); } catch { /* Ignore Activity teardown. */ }
    }
  });
  /** @type {any} */ (win).aoneAndroidVision = api;
  return true;
}
