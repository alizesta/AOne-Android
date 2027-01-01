import { call } from "../bridge/call.js";

export function installAndroidVision(doc = document) {
  const win = doc.defaultView;
  const native = () => /** @type {any} */ (win)?.KiraAndroid;
  if (!/Android/i.test(win?.navigator?.userAgent || "") || typeof native()?.camera !== "function") return false;

  let active = false;
  let frameInFlight = false;
  let waiter = null;
  // Frames must name the same character that started the run.
  let characterId = "kira";
  let failures = 0;

  const feedback = message => {
    win.dispatchEvent(new CustomEvent("aone-shell-feedback", {
      detail: { kind: "error", message: String(message || "Android camera failed.") }
    }));
  };

  const waitFor = (expected, timeoutMs) => new Promise((resolve, reject) => {
    if (waiter) {
      waiter.reject(new Error("A camera operation is already in progress."));
      waiter = null;
    }
    const timer = win.setTimeout(() => {
      if (waiter?.expected === expected) waiter = null;
      reject(new Error("The Android camera did not respond in time."));
    }, timeoutMs);
    waiter = {
      expected,
      resolve: value => { win.clearTimeout(timer); waiter = null; resolve(value); },
      reject: error => { win.clearTimeout(timer); waiter = null; reject(error); }
    };
  });

  const stopHostVision = async () => {
    await Promise.allSettled([
      call("vision.stop_live", {}, characterId),
      call("vision.set_eye_enabled", { enabled: false, user_confirmed: true }, characterId)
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
      if (detail.text === "denied") {
        waiter.reject(new Error("Camera permission was denied."));
      } else if (type === "error") {
        waiter.reject(new Error(String(detail.text || "Android camera failed.")));
      } else {
        waiter.resolve(detail);
      }
    }

    if (type === "frame" && active && !frameInFlight && typeof detail.b64 === "string" && detail.b64.length > 0) {
      frameInFlight = true;
      const androidCall = /** @type {any} */ (call);
      void androidCall("vision.android_frame", { frame_b64: detail.b64 }, characterId)
        .then(result => {
          failures = 0;
          if (result?.running !== true) throw new Error("Live Vision stopped (not_running).");
        })
        .catch(async error => {
          if (!active) return;
          const message = error instanceof Error ? error.message : String(error);
          // One lost frame is not the end; stop when the run itself is over or it keeps failing.
          const over = /not_running|not_selected|session_required|session_mismatch|eye_mode_disabled|send_failed|rejected_frame/.test(message);
          if (!over && ++failures < 3) return;
          feedback(message);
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
      // The owner needs time to answer the system dialog.
      const result = waitFor("permission", 120000);
      native().camera("permission");
      await result;
      return true;
    },
    async start(id) {
      characterId = id || "kira";
      failures = 0;
      if (active) return true;
      const result = waitFor("started", 15000);
      native().camera("start");
      await result;
      active = true;
      return true;
    },
    stop() {
      active = false;
      waiter?.reject(new Error("cancelled"));
      try { native()?.camera?.("stop"); } catch { /* Ignore Activity teardown. */ }
    }
  });
  /** @type {any} */ (win).aoneAndroidVision = api;
  return true;
}
