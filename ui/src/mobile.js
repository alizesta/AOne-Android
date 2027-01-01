import "./mobile-fixes.css";
import { installAndroidLive } from "./platform/android-live.js";
import { CONVERSATION_LIST_LABEL } from "./navigation/pageRegistry.js";

// Adds the "List" tab that opens the conversation list as a drawer on phone-width screens.
export function installMobileShell() {
  installAndroidLive();
  const root = document.documentElement;
  const close = () => root.classList.remove("aone-drawer");
  const scrim = document.createElement("button");
  scrim.type = "button";
  scrim.className = "aone-mobile-scrim";
  scrim.setAttribute("aria-label", "بستن");
  scrim.addEventListener("click", close);
  document.body.append(scrim);

  const ensureTab = () => {
    for (const button of document.querySelectorAll(".aone-settings > .aone-glass-tabs button")) {
      const name = button.textContent?.trim();
      if (name === "Shortcuts" || name === "کلیدهای میانبر") button.setAttribute("data-mobile-hidden", "");
    }
    const nav = document.querySelector(".aone-side");
    if (!nav) return;
    const text = root.lang === "en" ? CONVERSATION_LIST_LABEL.en : CONVERSATION_LIST_LABEL.fa;
    const current = nav.querySelector(".aone-mobile-chats small");
    if (current) {
      // The UI language can load after the tab was created.
      if (current.textContent !== text) current.textContent = text;
      return;
    }
    const tab = document.createElement("button");
    tab.type = "button";
    tab.className = "aone-mobile-chats";
    const label = document.createElement("small");
    label.textContent = text;
    tab.append("☰", label);
    tab.addEventListener("click", () => root.classList.toggle("aone-drawer"));
    nav.append(tab);
  };
  new MutationObserver(ensureTab).observe(document.body, { childList: true, subtree: true });
  new MutationObserver(ensureTab).observe(root, { attributes: true, attributeFilter: ["lang"] });
  ensureTab();

  // Picking or creating a conversation closes the drawer.
  document.addEventListener("click", event => {
    const target = /** @type {Element | null} */ (event.target);
    if (target?.closest(".aone-conversation-select, .aone-rail-heading button")) close();
  });
}
