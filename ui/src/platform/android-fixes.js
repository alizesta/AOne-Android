import "./android-fixes.css";
import { resolveAndroidSwipe } from "./android-swipe.js";

// Android additions on top of android-shell.js.
export function installAndroidFixes(doc = document) {
  const win = /** @type {any} */ (doc.defaultView);
  const root = doc.documentElement;
  const one = selector => /** @type {HTMLElement | null} */ (doc.querySelector(selector));
  const tab = index => /** @type {HTMLElement | undefined} */ (doc.querySelectorAll(".aone-side > button")[index]);
  // Native code dispatches on window, but the speech and camera modules listen on document.
  for (const type of ["aone-android-speech", "aone-android-camera"]) {
    win.addEventListener(type, event => doc.dispatchEvent(new CustomEvent(type, { detail: event.detail })));
  }

  const button = (className, text) => {
    const node = doc.createElement("button");
    node.type = "button";
    node.className = className;
    node.textContent = text;
    return node;
  };
  const theme = button("aone-android-theme", "");
  const latest = button("aone-android-latest", "↓");
  const back = button("aone-android-page-back", "");
  latest.hidden = true;
  theme.addEventListener("click", () => one(".aone-theme-toggle")?.click());
  doc.body.append(latest);

  // Keyboard: the WebView itself shrinks, so compare with the tallest height seen at this width.
  let full = 0;
  let width = 0;
  const keyboard = () => {
    if (win.innerWidth !== width) { width = win.innerWidth; full = 0; }
    full = Math.max(full, win.innerHeight);
    const height = Math.min(win.innerHeight, win.visualViewport?.height ?? win.innerHeight);
    const typing = Boolean(doc.activeElement?.matches("input, textarea"));
    root.classList.toggle("aone-ime", typing && full - height > 150);
  };
  win.addEventListener("resize", keyboard);
  win.visualViewport?.addEventListener("resize", keyboard);
  doc.addEventListener("focusin", keyboard);
  doc.addEventListener("focusout", () => win.setTimeout(keyboard, 50));
  keyboard();

  // Follow the newest message when the keyboard resizes the chat, unless the reader scrolled up.
  const away = new WeakMap();
  const viewport = () => one(".aone-message-viewport");
  const place = () => {
    const box = viewport();
    const show = Boolean(box && away.get(box));
    latest.hidden = !show;
    if (box && show) latest.style.top = (box.getBoundingClientRect().bottom - 46) + "px";
  };
  doc.addEventListener("scroll", event => {
    const box = /** @type {HTMLElement} */ (event.target);
    if (!box.classList?.contains("aone-message-viewport")) return;
    away.set(box, box.scrollHeight - box.scrollTop - box.clientHeight >= 150);
    place();
  }, true);
  latest.addEventListener("click", () => {
    const box = viewport();
    if (box) { away.set(box, false); box.scrollTop = box.scrollHeight; }
    place();
  });
  const resized = new win.ResizeObserver(entries => {
    for (const { target } of entries) if (!away.get(target)) target.scrollTop = target.scrollHeight;
    place();
  });

  // A long press on the microphone cancels without inserting any text.
  doc.addEventListener("contextmenu", event => {
    if (!(/** @type {Element} */ (event.target)).closest?.(".aone-android-mic")) return;
    event.preventDefault();
    win.KiraAndroid?.speech?.("cancel", "");
  });

  // Settings: a list that opens one section at a time, with Memory and Voice as rows.
  let fromSettings = false;
  const closeSection = () => root.classList.remove("aone-settings-detail");
  back.addEventListener("click", () => {
    if ((one(".aone-memories-page") || one(".aone-voice-page")) && !fromSettings) {
      tab(2)?.click();
      return;
    }
    win.history.back();
  });
  doc.addEventListener("click", event => {
    const target = /** @type {Element} */ (event.target);
    if (!event.isTrusted) return;
    if (target.closest?.(".aone-side > button")) { closeSection(); fromSettings = false; }

    const sidebarButton = target.closest?.(".aone-android-section > .aone-settings-sidenav button");
    if (sidebarButton) {
      const section = sidebarButton.getAttribute("data-settings-section");
      // Memories and Voice are separate routes, not detail sections inside Settings.
      if (section === "memories" || section === "voice") {
        fromSettings = true;
        win.history.pushState({ aone: "page" }, "");
        return;
      }
      fromSettings = false;
      root.classList.add("aone-settings-detail");
      win.history.pushState({ aone: "section" }, "");
      one(".aone-settings-wrap")?.scrollTo(0, 0);
      return;
    }

    if (target.closest?.(".aone-settings > .aone-glass-tabs > button")) {
      root.classList.add("aone-settings-detail");
      win.history.pushState({ aone: "section" }, "");
      one(".aone-settings-wrap")?.scrollTo(0, 0);
    }
  }, true);
  win.addEventListener("popstate", () => {
    if (root.classList.contains("aone-settings-detail")) { closeSection(); return; }
    if (fromSettings && (one(".aone-memories-page") || one(".aone-voice-page"))) tab(2)?.click();
    fromSettings = false;
  });
  let start = null;
  doc.addEventListener("touchstart", event => {
    const target = /** @type {Element | null} */ (event.target);
    const touch = event.touches?.length === 1 ? event.touches[0] : null;
    const inDrawer = root.classList.contains("aone-drawer")
      && Boolean(target?.closest?.("#aone-side-conversations"));
    const inHistory = !root.classList.contains("aone-drawer")
      && Boolean(target?.closest?.(".aone-message-viewport"));
    const blockedChatTarget = target?.closest?.(
      "input, textarea, select, button, a, [role=button], .aone-composer, .aone-glass-slider, .aone-emoji"
    );
    const area = inDrawer ? "drawer" : inHistory && !blockedChatTarget ? "chat" : "other";
    start = touch ? { x: touch.clientX, y: touch.clientY, area } : null;
  }, { capture: true, passive: true });
  doc.addEventListener("touchend", event => {
    const origin = start;
    start = null;
    const touch = event.changedTouches?.[0];
    const target = /** @type {Element} */ (event.target);
    if (!origin || !touch) return;

    if (origin.area === "chat" || origin.area === "drawer") {
      const tabs = /** @type {HTMLButtonElement[]} */ (
        Array.from(doc.querySelectorAll(".aone-side > button:not(.aone-theme-toggle, .aone-mobile-chats)"))
      );
      const currentTab = tabs.findIndex(button => button.classList.contains("selected"));
      const action = resolveAndroidSwipe(
        { x: origin.x, y: origin.y },
        { x: touch.clientX, y: touch.clientY },
        { area: origin.area, viewportWidth: Number(win.innerWidth) || 0, currentTab, tabCount: tabs.length }
      );
      if (!action) return;
      event.stopPropagation();
      if (action.type === "open-drawer") root.classList.add("aone-drawer");
      else if (action.type === "close-drawer") root.classList.remove("aone-drawer");
      else if (action.type === "navigate") tabs[action.index]?.click();
      return;
    }

    if (!one(".aone-settings") || target.closest?.("input, textarea, select, .aone-glass-slider")) return;
    const dx = touch.clientX - origin.x;
    if (Math.abs(dx) < 60 || Math.abs(dx) < 2 * Math.abs(touch.clientY - origin.y)) return;
    // The settings shell switches hidden sections underneath; a right swipe means "go back".
    event.stopPropagation();
    if (dx < 0) return;
    if (root.classList.contains("aone-settings-detail")) back.click();
    else tab(1)?.click();
  }, { capture: true, passive: true });

  const seen = new WeakSet();
  const sync = () => {
    const slot = doc.getElementById("aone-side-conversations");
    if (slot && !slot.contains(theme)) slot.prepend(theme);
    const toggle = one(".aone-theme-toggle");
    const [glyph, caption] = toggle ? toggle.children : [];
    const icon = glyph?.textContent === "\u2600" ? "sun" : "moon";
    if (theme.dataset.icon !== icon) theme.dataset.icon = icon;
    const label = caption?.textContent ?? "";
    if (theme.textContent !== label) theme.textContent = label;
    const page = one(".aone-memories-page, .aone-voice-page, .aone-settings-wrap");
    if (page && !page.contains(back)) page.prepend(back);
    if (!page && root.classList.contains("aone-settings-detail")) closeSection();
    const title = "‹ " + (root.lang === "fa" ? "تنظیمات" : "Settings");
    if (back.textContent !== title) back.textContent = title;
    const box = viewport();
    if (box && !seen.has(box)) { seen.add(box); resized.observe(box); }
    place();
  };
  new win.MutationObserver(sync).observe(doc.body, { childList: true, subtree: true, characterData: true });
  sync();
}
