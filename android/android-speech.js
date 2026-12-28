const languageTag = doc => doc.documentElement.lang === "fa" ? "fa-IR" : "en-US";

function feedback(kind, message) {
  window.dispatchEvent(new CustomEvent("aone-shell-feedback", { detail: { kind, message } }));
}

function insertRecognizedText(textarea, value) {
  const text = String(value || "").trim();
  if (!text) return false;
  const start = Number.isInteger(textarea.selectionStart) ? textarea.selectionStart : textarea.value.length;
  const end = Number.isInteger(textarea.selectionEnd) ? textarea.selectionEnd : start;
  const next = textarea.value.slice(0, start) + text + " " + textarea.value.slice(end);
  const setter = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")?.set;
  if (typeof setter !== "function") return false;
  setter.call(textarea, next);
  textarea.dispatchEvent(new Event("input", { bubbles: true }));
  const cursor = start + text.length + 1;
  textarea.setSelectionRange(cursor, cursor);
  textarea.focus();
  return true;
}

export function installAndroidSpeech(doc = document) {
  const isAndroid = /Android/i.test(doc.defaultView?.navigator?.userAgent || "");
  const native = () => /** @type {any} */ (doc.defaultView)?.KiraAndroid;
  if (!isAndroid && typeof native()?.speech !== "function") return;

  let state = "idle";
  let button = null;
  let textarea = null;
  const paint = () => {
    if (!button) return;
    const active = state !== "idle";
    button.classList.toggle("is-on", active);
    button.setAttribute("aria-pressed", String(active));
    const fa = doc.documentElement.lang === "fa";
    const label = active
      ? (fa ? "توقف تشخیص گفتار" : "Stop voice input")
      : (fa ? "ورودی گفتاری" : "Voice input");
    button.setAttribute("aria-label", label);
    button.title = label;

    const svg = doc.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("viewBox", "0 0 24 24");
    svg.setAttribute("fill", "none");
    svg.setAttribute("stroke", "currentColor");
    svg.setAttribute("stroke-width", "1.8");
    svg.setAttribute("stroke-linecap", "round");
    svg.setAttribute("stroke-linejoin", "round");
    svg.setAttribute("aria-hidden", "true");
    const shape = doc.createElementNS("http://www.w3.org/2000/svg", active ? "rect" : "path");
    if (active) {
      shape.setAttribute("x", "7");
      shape.setAttribute("y", "7");
      shape.setAttribute("width", "10");
      shape.setAttribute("height", "10");
      shape.setAttribute("rx", "2");
    } else {
      shape.setAttribute("d", "M12 2a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3ZM19 10v1a7 7 0 0 1-14 0v-1M12 18v4M8 22h8");
    }
    svg.append(shape);
    button.replaceChildren(svg);
  };
  const setState = next => { state = next; paint(); };

  const attach = () => {
    const composer = doc.querySelector(".aone-chat-main .aone-composer");
    const field = composer?.querySelector("textarea");
    if (!composer || !field || composer.querySelector(".aone-android-mic")) return;
    textarea = field;
    button = doc.createElement("button");
    button.type = "button";
    button.className = "aone-composer-tool aone-android-mic";
    button.setAttribute("aria-pressed", "false");
    button.addEventListener("click", () => {
      const api = native();
      if (typeof api?.speech !== "function") {
        feedback("error", doc.documentElement.lang === "fa"
          ? "پل میکروفن Android در دسترس نیست."
          : "The Android microphone bridge is unavailable.");
        return;
      }
      const locale = languageTag(doc);
      if (state !== "idle") {
        setState("stopping");
        api.speech("stop", locale);
      } else {
        setState("starting");
        api.speech("start", locale);
      }
    });
    composer.insertBefore(button, field);
    paint();
  };

  const onSpeech = event => {
    const detail = event.detail || {};
    const type = String(detail.type || "");
    if (type === "listening" || type === "processing") {
      setState(type);
      return;
    }
    if (type === "partial") {
      setState("listening");
      return;
    }
    if (type === "result") {
      const inserted = textarea && insertRecognizedText(textarea, detail.text);
      setState("idle");
      if (!inserted) feedback("error", doc.documentElement.lang === "fa"
        ? "متن گفتار در فیلد پیام قرار نگرفت."
        : "The recognized text could not be inserted into the message field.");
      return;
    }
    if (type === "cancelled") {
      setState("idle");
      return;
    }
    if (type === "error") {
      setState("idle");
      feedback("error", String(detail.text || (doc.documentElement.lang === "fa"
        ? "تشخیص گفتار ناموفق بود."
        : "Speech recognition failed.")));
    }
  };

  const observer = new MutationObserver(attach);
  observer.observe(doc.body, { childList: true, subtree: true });
  doc.addEventListener("aone-android-speech", onSpeech);
  doc.addEventListener("keydown", event => {
    if (event.key !== "Escape" || state === "idle") return;
    native()?.speech?.("cancel", languageTag(doc));
    setState("idle");
  });
  attach();
}
