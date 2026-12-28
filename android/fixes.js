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
  const phone = win.matchMedia("(max-width:760px),(max-height:520px)");
  const sync = () => {
    // Chat sits in the middle of the bottom bar. Moving the node also keeps swipe order in step.
    const nav = /** @type {HTMLElement | null} */ (doc.querySelector(".aone-side.nav"));
    if (phone.matches && nav && !nav.dataset.chatCentred) {
      const [chat, library] = nav.querySelectorAll(":scope > button");
      if (library) { library.after(chat); nav.dataset.chatCentred = "1"; }
    }
    menu.hidden = !doc.querySelector(".aone-chat-workspace");
    const slot = doc.getElementById("aone-side-conversations");
    if (slot && !slot.contains(theme)) slot.prepend(theme);
    const toggle = doc.querySelector(".aone-theme-toggle");
    const label = toggle ? [...toggle.children].map(node => node.textContent).join(" ") : "";
    if (theme.textContent !== label) theme.textContent = label;
    const box = viewport();
    if (box && !seen.has(box)) { seen.add(box); resized.observe(box); }
    place();
  };
  new win.MutationObserver(sync).observe(doc.body, { childList: true, subtree: true, characterData: true });
  sync();
}
