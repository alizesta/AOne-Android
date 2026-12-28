import "./fixes.css";

// Android additions for BUG-002, 004, 008 and 009.
export function installAndroidFixes(doc = document) {
  const win = /** @type {any} */ (doc.defaultView);
  const root = doc.documentElement;
  // Native code dispatches on window, but the speech and camera modules listen on document.
  for (const type of ["aone-android-speech", "aone-android-camera"]) {
    win.addEventListener(type, event => doc.dispatchEvent(new CustomEvent(type, { detail: event.detail })));
  }

  const button = (className, text, label) => {
    const node = doc.createElement("button");
    node.type = "button";
    node.className = className;
    node.textContent = text;
    if (label) node.setAttribute("aria-label", label);
    return node;
  };
  const menu = button("aone-android-menu", "☰", "Chats");
  const theme = button("aone-android-theme", "", "");
  const latest = button("aone-android-latest", "↓", "Latest messages");
  latest.hidden = true;
  menu.addEventListener("click", () => root.classList.toggle("aone-drawer"));
  theme.addEventListener("click", () => /** @type {HTMLElement | null} */ (doc.querySelector(".aone-theme-toggle"))?.click());
  doc.body.append(menu, latest);

  // Follow the newest message when the keyboard resizes the chat, unless the reader scrolled up.
  const away = new WeakMap();
  const viewport = () => /** @type {HTMLElement | null} */ (doc.querySelector(".aone-message-viewport"));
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

  const seen = new WeakSet();
  const settingsTabBars = new WeakSet();
  const syncSettingsTabs = () => {
    const wrap = doc.querySelector(".aone-settings-wrap");
    const workspace = wrap?.querySelector(".aone-settings");
    const sourceTabs = workspace?.querySelector(".aone-glass-tabs");
    const tabBar = wrap?.querySelector(".aone-settings-memory");
    if (!sourceTabs || !tabBar) return;

    tabBar.classList.add("aone-android-settings-tabs");
    if (tabBar.getAttribute("role") !== "tablist") tabBar.setAttribute("role", "tablist");
    const fa = root.lang === "fa";
    tabBar.setAttribute("aria-label", fa ? "بخش‌های تنظیمات" : "Settings sections");

    const definitions = [];
    const sourceButtons = Array.from(sourceTabs.querySelectorAll('button[role="tab"][data-tab-id]'));
    for (const source of sourceButtons) {
      const id = source.dataset.tabId;
      if (id === "voice") continue;
      definitions.push({ id, label: source.textContent.trim(), source });
      if (id === "eye") {
        definitions.push({ id: "memories", label: fa ? "حافظه" : "Memory", source: null });
        definitions.push({ id: "voice", label: fa ? "صدا" : "Voice", source: null });
      }
    }
    if (!definitions.some(item => item.id === "memories")) {
      definitions.push({ id: "memories", label: fa ? "حافظه" : "Memory", source: null });
      definitions.push({ id: "voice", label: fa ? "صدا" : "Voice", source: null });
    }

    definitions.forEach((item, index) => {
      let node = tabBar.querySelector(`[data-android-tab-id="${item.id}"]`);
      if (!node) {
        node = doc.createElement("button");
        node.type = "button";
        node.className = "aone-android-settings-tab";
        node.setAttribute("role", "tab");
        node.dataset.androidTabId = item.id;
      }
      if (node.textContent !== item.label) node.textContent = item.label;
      const selected = item.source?.getAttribute("aria-selected") === "true";
      if (node.getAttribute("aria-selected") !== String(selected)) node.setAttribute("aria-selected", String(selected));
      node.tabIndex = selected ? 0 : -1;
      const current = tabBar.children[index];
      if (current !== node) tabBar.insertBefore(node, current || null);
    });

    const valid = new Set(definitions.map(item => item.id));
    for (const node of Array.from(tabBar.querySelectorAll("[data-android-tab-id]"))) {
      if (!valid.has(node.dataset.androidTabId)) node.remove();
    }

    if (!settingsTabBars.has(tabBar)) {
      settingsTabBars.add(tabBar);
      tabBar.addEventListener("click", event => {
        const node = event.target?.closest?.("[data-android-tab-id]");
        if (!node || !tabBar.contains(node)) return;
        const id = node.dataset.androidTabId;
        if (id === "memories" || id === "voice") {
          event.preventDefault();
          event.stopPropagation();
          win.dispatchEvent(new CustomEvent("aone-shell-navigate", {
            detail: { pageId: id === "memories" ? "memories" : "voice" }
          }));
          return;
        }
        const target = Array.from(sourceTabs.querySelectorAll('button[role="tab"][data-tab-id]'))
          .find(button => button.dataset.tabId === id);
        if (target) {
          event.preventDefault();
          event.stopPropagation();
          target.click();
          for (const tab of Array.from(tabBar.querySelectorAll("[data-android-tab-id]"))) {
            const selected = tab.dataset.androidTabId === id;
            tab.setAttribute("aria-selected", String(selected));
            tab.tabIndex = selected ? 0 : -1;
          }
        }
      }, true);
      tabBar.addEventListener("keydown", event => {
        if (!["ArrowRight", "ArrowLeft", "Home", "End"].includes(event.key)) return;
        const tabs = Array.from(tabBar.querySelectorAll("[data-android-tab-id]"));
        if (!tabs.length) return;
        const current = tabs.indexOf(event.target?.closest?.("[data-android-tab-id]"));
        if (current < 0) return;
        const rtl = tabBar.closest("[dir]")?.getAttribute("dir") === "rtl";
        const forward = (event.key === "ArrowRight") !== rtl;
        const next = event.key === "Home" ? 0 : event.key === "End" ? tabs.length - 1
          : (current + (forward ? 1 : -1) + tabs.length) % tabs.length;
        event.preventDefault();
        event.stopPropagation();
        tabs[next].focus();
        tabs[next].click();
      }, true);
    }
  };

  const sync = () => {
    syncSettingsTabs();
    menu.hidden = !doc.querySelector(".aone-chat-workspace");
    const slot = doc.getElementById("aone-side-conversations");
    if (slot && !slot.contains(theme)) slot.prepend(theme);
    const toggle = doc.querySelector(".aone-theme-toggle");
    const glyph = toggle?.children?.[0]?.textContent?.trim() || "☾";
    const label = toggle?.children?.[1]?.textContent?.trim()
      || (root.lang === "fa" ? "تغییر پوسته" : "Toggle theme");
    if (theme.textContent !== glyph) theme.textContent = glyph;
    if (theme.getAttribute("aria-label") !== label) theme.setAttribute("aria-label", label);
    if (theme.title !== label) theme.title = label;
    const box = viewport();
    if (box && !seen.has(box)) { seen.add(box); resized.observe(box); }
    place();
  };
  new win.MutationObserver(sync).observe(doc.body, { childList: true, subtree: true, characterData: true });
  sync();
}
