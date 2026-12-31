import { call } from "../bridge/call.js";
import { chatModels, effortLevels, pickModel } from "../chat/effort-picker.js";

// Android chat page overrides: no Ready chip, island mood bar, slim bottom bar, one-row composer.
const P = "html.aone-android.aone-android.aone-android .aone-app";
const C = `${P} .aone-chat-main .aone-composer`;
const CSS = `
${P} .aone-chat-toolbar .aone-ready{display:none!important}
${P} .aone-android-mood{width:min(190px,52%);height:44px;margin:0 auto 6px!important}
${P} .aone-android-mood .aone-mood-card{position:fixed;top:0;left:50%;transform:translateX(-50%);width:200px;z-index:20;border-radius:0 0 22px 22px!important;border-top:0!important}
${P} .layout>.aone-side{padding-top:2px!important;padding-bottom:2px!important;height:48px!important;min-height:48px!important;max-height:48px!important}
html.aone-android.aone-android.aone-android:not(.aone-keyboard-open) .aone-app .layout.aone-ref-layout{grid-template-rows:minmax(0,1fr) 58px!important}
${P} .layout>.aone-side>button{min-height:42px!important;height:42px!important;max-height:42px!important;padding:2px!important;gap:0!important;font-size:.68rem!important}
${P} .layout>.aone-side>button svg{width:18px;height:18px}
${C}{grid-template-columns:34px minmax(0,1fr) 172px 34px!important;grid-template-rows:auto!important}
${C}>.aone-composer-attach{grid-area:1/1!important}
${C}>textarea{grid-area:1/2!important;min-height:36px!important;padding:8px 4px!important;font-size:.9rem!important}
${C}>.aone-effort:not([hidden]){grid-area:1/3!important;grid-template-columns:minmax(0,1fr) 78px!important}
${C}>.aone-effort select{padding:0 2px!important;font-size:.7rem!important}
${C}>.aone-android-mic,${C}>.aone-send-button{grid-area:1/4!important}
${C}:has(textarea:not(:placeholder-shown))>.aone-android-mic,${C}:has(>.aone-send-button.is-stop)>.aone-android-mic{display:none!important}
${P} .aone-message-viewport{display:flex!important;flex-direction:column}
${P} .aone-message-viewport>*{flex:0 0 auto}
${P} .aone-message-viewport>.aone-message-spacer:first-child{margin-top:auto}
${P} .aone-chat-main .aone-message{max-width:96%!important}
${P} .aone-chat-main .aone-message.aone-message--assistant{max-width:100%!important}
${P} .aone-chat-main .aone-message :is(.aone-message__body,.aone-message__bubble,.aone-message__bubble>p){max-width:100%!important}
`;

const MIC = '<svg viewBox="0 0 24 24" width="19" height="19" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="8.5" y="2.5" width="7" height="12" rx="3.5" fill="currentColor"/><path d="M5 11a7 7 0 0 0 14 0M12 18v3.5"/></svg>';
const rpc = (command, payload) => call(command, payload, "kira");
const preferred = ids => {
  const able = ids.filter(id => effortLevels(id).length);
  return able.find(id => id === "gemini-flash-latest") || able.filter(id => /^gemini-[\d.]+-flash$/.test(id)).pop() || able[0];
};

export function installAndroidChat(doc = document) {
  const style = doc.createElement("style");
  style.textContent = CSS;
  doc.head.append(style);
  let tries = 0, last = 0, busy = false, scanned = false;
  // Replace "Auto" with a real model at medium effort; a chosen "Default" effort stays. An empty catalogue is scanned once.
  const ensure = async select => {
    busy = true; tries += 1; last = Date.now();
    try {
      let view = chatModels(await rpc("providers.list_models", {}));
      if (!view.ids.length && !scanned) {
        scanned = true;
        await rpc("providers.refresh_models", {});
        view = chatModels(await rpc("providers.list_models", {}));
      }
      const id = view.picked || preferred(view.ids);
      if (id && !view.picked) await pickModel(rpc, id, "medium");
      select.dispatchEvent(new Event("focus"));
    } catch { /* Core not ready yet: the next sync retries */ } finally { busy = false; }
  };
  const sync = () => {
    const box = doc.querySelector(".aone-chat-main .aone-composer");
    const input = box?.querySelector("textarea");
    if (input && input.placeholder !== "Say anything") input.placeholder = "Say anything";
    const mic = /** @type {HTMLElement | null | undefined} */ (box?.querySelector(".aone-android-mic"));
    const plus = box?.querySelector(".aone-composer-attach");
    if (mic && !mic.dataset.icon) {
      mic.dataset.icon = "1";
      mic.innerHTML = MIC;
    }
    if (mic && plus) mic.style.setProperty("color", getComputedStyle(plus).color, "important");
    const [models, effort] = /** @type {HTMLSelectElement[]} */ (Array.from(box?.querySelectorAll(".aone-effort select") ?? []));
    if (!models) return;
    for (const option of models.options) {
      const name = option.value.replace("gemini-", "").replace(/-/g, " ").replace(/\b[a-z]/g, c => c.toUpperCase());
      if (option.value && option.textContent !== name) option.textContent = name;
    }
    for (const select of [models, effort]) {
      const empty = select.options[0];
      if (empty && !empty.value && select.options.length > 1 && !empty.hidden) empty.hidden = true;
    }
    if (!models.value && !busy && tries < 20 && Date.now() - last > 3000) void ensure(models);
  };
  new MutationObserver(sync).observe(doc.body, { childList: true, subtree: true, attributes: true, attributeFilter: ["placeholder"] });
  setInterval(sync, 2000);
}
