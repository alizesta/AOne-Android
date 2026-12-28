import "../android.css";

// Phone-only behaviour: top-left chat list, swipes between tabs, language and theme controls.
export function installAndroidShell() {
  const root = document.documentElement;
  root.classList.add("aone-android");
  /** @returns {HTMLElement[]} */
  const all = selector => /** @type {HTMLElement[]} */ ([...document.querySelectorAll(selector)]);
  const prefButton = text => all(".aone-ui-prefs button").find(b => b.textContent?.trim() === text);

  const menu = document.createElement("button");
  menu.type = "button";
  menu.className = "aone-android-menu";
  menu.textContent = "☰";
  menu.setAttribute("aria-label", "Chats");
  menu.addEventListener("click", () => root.classList.toggle("aone-drawer"));
  document.body.append(menu);

  const theme = document.createElement("button");
  theme.type = "button";
  theme.className = "aone-android-theme";
  theme.addEventListener("click", () => all(".aone-theme-toggle")[0]?.click());

  const language = document.createElement("label");
  language.className = "aone-setting-row aone-android-language";
  const name = document.createElement("span");
  const select = document.createElement("select");
  select.append(new Option("فارسی", "fa"), new Option("English", "en"));
  language.append(name, select);
  // The hidden language bar stays the owner of the change.
  select.addEventListener("change", () => prefButton(select.value === "fa" ? "فارسی" : "English")?.click());

  let scaleReset = false;
  const sync = () => {
    menu.hidden = !document.querySelector(".aone-chat-workspace");
    const slot = document.getElementById("aone-side-conversations");
    if (slot && !slot.contains(theme)) slot.prepend(theme);
    const toggle = all(".aone-theme-toggle")[0];
    const label = toggle ? [...toggle.children].map(c => c.textContent).join(" ") : "";
    if (theme.textContent !== label) theme.textContent = label;
    // Text size was removed on the phone: return an older choice to 100%.
    const full = prefButton("100%");
    if (full && !scaleReset) { scaleReset = true; full.click(); }
    const panel = all(".aone-settings__panel").find(node =>
      ["Appearance", "ظاهر"].includes(node.querySelector("h2")?.textContent ?? ""));
    if (!panel) { language.remove(); return; }
    if (!panel.contains(language)) panel.querySelector(".aone-settings__list")?.before(language);
    const title = root.lang === "fa" ? "زبان" : "Language";
    if (name.textContent !== title) name.textContent = title;
    if (select.value !== root.lang) select.value = root.lang;
  };
  new MutationObserver(sync).observe(document.body, { childList: true, subtree: true, characterData: true });
  sync();

  let start = null;
  document.addEventListener("touchstart", event => {
    const target = /** @type {Element} */ (event.target);
    const busy = target.closest?.("input, textarea, select, pre, table, [role=tablist], [role=dialog], .aone-glass-slider");
    start = event.touches.length === 1 && !busy ? { x: event.touches[0].clientX, y: event.touches[0].clientY } : null;
  }, { passive: true });
  document.addEventListener("touchend", event => {
    if (!start) return;
    const from = start.x;
    const dx = event.changedTouches[0].clientX - from;
    const dy = event.changedTouches[0].clientY - start.y;
    start = null;
    if (Math.abs(dx) < 60 || Math.abs(dx) < 2 * Math.abs(dy)) return;
    if (root.classList.contains("aone-drawer")) {
      if (dx < 0) root.classList.remove("aone-drawer");
      return;
    }
    // A right swipe from the left part of the chat opens the chat list.
    if (dx > 0 && from < window.innerWidth * 0.2 && !menu.hidden) { root.classList.add("aone-drawer"); return; }
    const step = dx < 0 ? 1 : -1;
    const settings = document.querySelector(".aone-settings");
    if (settings) {
      const sections = all(".aone-settings > .aone-glass-tabs button").filter(b => b.offsetParent);
      const index = sections.findIndex(b => b.getAttribute("aria-selected") === "true");
      const next = sections[index + (settings.getAttribute("dir") === "rtl" ? -step : step)];
      if (next) { next.click(); next.scrollIntoView({ block: "nearest", inline: "nearest" }); return; }
    }
    // Visual order of the bottom bar: Library, Chat, Settings.
    const [chat, library, prefs] = all(".aone-side > button:not(.aone-theme-toggle, .aone-mobile-chats)");
    const tabs = [library, chat, prefs];
    const current = tabs.findIndex(b => b?.classList.contains("selected"));
    if (current >= 0) tabs[current + step]?.click();
  }, { passive: true });
}
