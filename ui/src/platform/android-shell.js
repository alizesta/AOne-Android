import "../android.css";

// Android-only shell: the bottom navigation owns Chat, Library, Settings, Theme and Chats.
export function installAndroidShell(doc = document) {
  const root = doc.documentElement;
  root.classList.add("aone-android");
  /** @returns {HTMLElement[]} */
  const all = selector => /** @type {HTMLElement[]} */ ([...doc.querySelectorAll(selector)]);
  const prefButton = text => all(".aone-ui-prefs button").find(button => button.textContent?.trim() === text);

  const language = doc.createElement("label");
  language.className = "aone-setting-row aone-android-language";
  const name = doc.createElement("span");
  const select = doc.createElement("select");
  select.append(new Option("فارسی", "fa"), new Option("English", "en"));
  language.append(name, select);
  select.addEventListener("change", () => prefButton(select.value === "fa" ? "فارسی" : "English")?.click());

  let scaleReset = false;
  const sync = () => {
    if (!doc.querySelector(".aone-side")) return;
    // Text scaling is removed on Android; normalize migrated values once.
    const full = prefButton("100%");
    if (full && !scaleReset) { scaleReset = true; full.click(); }
    const panel = all(".aone-settings__panel").find(node =>
      ["Appearance", "ظاهر"].includes(node.querySelector("h2")?.textContent ?? ""));
    if (!panel) { language.remove(); return; }
    const list = panel.querySelector(".aone-settings__list");
    if (list && !panel.contains(language)) list.before(language);
    const title = root.lang === "fa" ? "زبان" : "Language";
    if (name.textContent !== title) name.textContent = title;
    if (select.value !== root.lang) select.value = root.lang;
  };
  const observer = new MutationObserver(sync);
  observer.observe(doc.body, { childList: true, subtree: true, characterData: true });
  observer.observe(root, { attributes: true, attributeFilter: ["lang"] });
  sync();

  // Android may resize either the layout viewport or only the visual viewport for IME.
  // Pin the app grid to the actually visible area so the composer and bottom tabs remain reachable.
  const view = doc.defaultView;
  const visual = view?.visualViewport;
  const updateVisibleViewport = () => {
    const fallback = Number(view?.innerHeight || 0);
    const measured = Number(visual?.height || fallback);
    const height = Math.round(Math.max(240, Math.min(fallback || measured, measured)));
    if (height > 0) root.style.setProperty("--aone-android-visible-height", height + "px");
    root.classList.toggle("aone-keyboard-open", fallback > 0 && measured < fallback - 80);
  };
  updateVisibleViewport();
  view?.addEventListener("resize", updateVisibleViewport, { passive: true });
  visual?.addEventListener("resize", updateVisibleViewport, { passive: true });
  visual?.addEventListener("scroll", updateVisibleViewport, { passive: true });

  let start = null;
  const blocked = [
    "input", "textarea", "select", "button", "a", "pre", "table",
    "[role=tablist]", "[role=dialog]", "[role=button]", ".aone-glass-slider",
    ".aone-composer", ".aone-conversation-list",
    ".aone-settings__panel", ".aone-domain-panel", ".aone-emoji"
  ].join(",");
  doc.addEventListener("touchstart", event => {
    const target = /** @type {Element | null} */ (event.target);
    const touch = event.touches?.length === 1 ? event.touches[0] : null;
    const settingsTabs = Boolean(target?.closest(".aone-settings > .aone-glass-tabs"));
    const inChatHistory = Boolean(target?.closest(".aone-message-viewport"));
    const blockedTarget = target?.closest(blocked);
    const allowed = !blockedTarget || settingsTabs;
    const historyEdge = !inChatHistory
      || (touch && touch.clientX < doc.defaultView.innerWidth * 0.18);
    start = touch && allowed && historyEdge
      ? { x: touch.clientX, y: touch.clientY, fromHistory: inChatHistory }
      : null;
  }, { passive: true });

  const finishSwipe = event => {
    if (!start) return;
    const origin = start;
    const touch = event.changedTouches?.[0];
    const from = origin.x;
    const dx = (touch?.clientX ?? from) - from;
    const dy = (touch?.clientY ?? origin.y) - origin.y;
    start = null;
    if (!touch || Math.abs(dx) < 60 || Math.abs(dx) < 2 * Math.abs(dy)) return;

    // Inside chat history, only an intentional left-edge gesture may open the Chats drawer.
    if (origin.fromHistory) {
      if (dx > 0 && from < doc.defaultView.innerWidth * 0.18
          && doc.querySelector(".aone-chat-workspace")) {
        root.classList.add("aone-drawer");
      }
      return;
    }

    if (root.classList.contains("aone-drawer")) {
      if (dx < 0) root.classList.remove("aone-drawer");
      return;
    }
    // A deliberate right swipe from the left screen edge opens the Chats drawer.
    if (dx > 0 && from < doc.defaultView.innerWidth * 0.18 && doc.querySelector(".aone-chat-workspace")) {
      root.classList.add("aone-drawer");
      return;
    }
    const step = dx < 0 ? 1 : -1;
    const settings = doc.querySelector(".aone-settings");
    if (settings) {
      const sections = all(".aone-settings > .aone-glass-tabs button").filter(button => button.offsetParent);
      const index = sections.findIndex(button => button.getAttribute("aria-selected") === "true");
      const next = sections[index + (settings.getAttribute("dir") === "rtl" ? -step : step)];
      if (next) { next.click(); next.scrollIntoView({ block: "nearest", inline: "nearest" }); return; }
    }
    const [chat, library, settingsPage] = all(".aone-side > button:not(.aone-theme-toggle, .aone-mobile-chats)");
    const tabs = [chat, library, settingsPage];
    const current = tabs.findIndex(button => button?.classList.contains("selected"));
    if (current >= 0) tabs[current + step]?.click();
  };
  doc.addEventListener("touchend", finishSwipe, { passive: true });
  doc.addEventListener("touchcancel", () => { start = null; }, { passive: true });
  doc.addEventListener("click", event => {
    const target = /** @type {Element | null} */ (event.target);
    if (target?.closest(".aone-conversation-select, .aone-rail-heading button")) root.classList.remove("aone-drawer");
  });
}
