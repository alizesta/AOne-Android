import { createElement } from "react";
import { createRoot } from "react-dom/client";
import { listenLiveReplies } from "../components/live-island.js";
import { isGeminiLiveReady } from "../chat/live-status.js";
import { MoodCard } from "../chat/MoodCard.jsx";
import { call } from "../bridge/call.js";
import { installAndroidShell } from "./android-shell.js";
import "./android-ux.css";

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

// The theme button shows only its icon: the first character of its label.
function installThemeIcon() {
  const sync = () => document.querySelectorAll(".aone-android-theme").forEach(node => {
    const text = (node.textContent || "").trim();
    const icon = Array.from(text)[0] || "\u2600";
    if (node.getAttribute("data-icon") === icon) return;
    node.setAttribute("data-icon", icon);
    node.setAttribute("aria-label", text);
  });
  new MutationObserver(sync).observe(document.body, { childList: true, subtree: true, characterData: true });
  sync();
}

// + opens a small menu: Live vision, Web search, Attach files. The hidden buttons still do the work.
function installPlusMenu() {
  const menu = document.createElement("div");
  menu.className = "aone-android-plus";
  menu.hidden = true;
  document.body.append(menu);
  let passing = false;
  document.addEventListener("click", event => {
    const target = /** @type {Element} */ (event.target);
    const plus = /** @type {HTMLButtonElement | null} */ (target.closest?.(".aone-composer > .aone-composer-tool:not([aria-pressed])"));
    if (!plus || passing) {
      if (!menu.contains(target)) menu.hidden = true;
      return;
    }
    event.preventDefault();
    event.stopImmediatePropagation();
    if (!menu.hidden) { menu.hidden = true; return; }
    const tools = plus.parentElement?.querySelectorAll(".aone-composer-tool[aria-pressed]:not(.aone-android-mic)") ?? [];
    const [eye, web] = /** @type {HTMLButtonElement[]} */ (Array.from(tools));
    const fa = document.documentElement.lang === "fa";
    const entries = /** @type {[HTMLButtonElement | undefined, string][]} */ ([
      [eye, fa ? "\u0644\u0627\u06cc\u0648 \u0648\u06cc\u0698\u0646" : "Live vision"],
      [web, fa ? "\u062c\u0633\u062a\u062c\u0648\u06cc \u0648\u0628" : "Web search"],
      [plus, fa ? "\u067e\u06cc\u0648\u0633\u062a \u0641\u0627\u06cc\u0644" : "Attach files"]
    ]);
    menu.replaceChildren(...entries.map(([original, label]) => {
      const item = document.createElement("button");
      item.type = "button";
      item.textContent = (original?.getAttribute("aria-pressed") === "true" ? "\u2713 " : "") + label;
      item.disabled = !original || original.disabled;
      item.addEventListener("click", () => {
        menu.hidden = true;
        passing = true;
        original?.click();
        passing = false;
      });
      return item;
    }));
    const box = plus.getBoundingClientRect();
    menu.style.bottom = `${window.innerHeight - box.top + 8}px`;
    menu.style.left = `${box.left}px`;
    menu.hidden = false;
  }, true);
}

// Chat is the first tab, so one more swipe to the right opens the chat list.
function installChatSwipe() {
  /** @type {{ x: number, y: number } | null} */
  let start = null;
  document.addEventListener("touchstart", event => {
    const target = /** @type {Element} */ (event.target);
    const ok = event.touches.length === 1 && target.closest?.(".aone-chat-workspace")
      && !target.closest("input, textarea, select, pre, table");
    start = ok ? { x: event.touches[0].clientX, y: event.touches[0].clientY } : null;
  }, { passive: true });
  document.addEventListener("touchend", event => {
    if (!start) return;
    const dx = event.changedTouches[0].clientX - start.x;
    const dy = event.changedTouches[0].clientY - start.y;
    start = null;
    if (dx > 60 && dx > 2 * Math.abs(dy)) document.documentElement.classList.add("aone-drawer");
  }, { passive: true });
}

// The Settings tab in the bottom bar.
const settingsTab = () => /** @type {HTMLButtonElement | undefined} */ (
  document.querySelectorAll(".aone-side > button:not(.aone-theme-toggle, .aone-mobile-chats)")[2]);
const SUB_PAGE = ".aone-android-section .aone-memories-page, .aone-android-section .aone-voice-page";

// The Android settings menu is a list above the page; a tap shows that section on its own.
function installSettingsRows() {
  const root = document.documentElement;
  const open = "aone-settings-detail";
  window.addEventListener("popstate", () => {
    root.classList.remove(open);
    if (document.querySelector(SUB_PAGE)) settingsTab()?.click();
  });
  document.addEventListener("click", event => {
    const target = /** @type {Element} */ (event.target);
    if (target.closest?.(".aone-side > button")) { root.classList.remove(open); return; }
    if (!event.isTrusted || !target.closest?.(".aone-android-section > .aone-settings-sidenav button")) return;
    if (root.classList.contains(open)) return;
    root.classList.add(open);
    window.history.pushState({ aone: "section" }, "");
  }, true);
}

// Memory and Voice open from Settings, so they get the same way back.
function installPageBack() {
  const back = document.createElement("button");
  back.type = "button";
  back.className = "aone-android-page-back";
  back.addEventListener("click", () => settingsTab()?.click());
  const sync = () => {
    const page = document.querySelector(".aone-memories-page, .aone-voice-page");
    if (!page || page.contains(back)) return;
    back.textContent = document.documentElement.lang === "fa" ? "\u2039 \u062a\u0646\u0638\u06cc\u0645\u0627\u062a" : "\u2039 Settings";
    page.prepend(back);
  };
  new MutationObserver(sync).observe(document.body, { childList: true, subtree: true });
  sync();
}

// Android only: tells the native shell when Live is on and what was answered, for the background
// service and the floating island. Does nothing where window.KiraAndroid is absent.
export function installAndroidLive() {
  const hasNativeBridge = Boolean(/** @type {any} */ (window).KiraAndroid?.live);
  if (!/Android/i.test(navigator.userAgent) && !hasNativeBridge) return;
  installAndroidShell();
  installMoodBar();
  installThemeIcon();
  installPlusMenu();
  installChatSwipe();
  installSettingsRows();
  installPageBack();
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
