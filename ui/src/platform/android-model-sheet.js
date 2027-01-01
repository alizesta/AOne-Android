// Android model picker: the composer shows only a brain icon; tapping it opens the model sheet.
// that drives the (hidden) model and effort selects from effort-picker.js.
const C = "html.aone-android.aone-android.aone-android .aone-app .aone-chat-main .aone-composer";
const S = ".aone-sheet.aone-sheet";
// The brain of the "Assistant & AI" tab in SettingsSidebar.jsx.
const BRAIN = `url("data:image/svg+xml,${encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5.2A3.2 3.2 0 0 0 6 6.5a3.4 3.4 0 0 0-1 5.9 3.5 3.5 0 0 0 2 5.7A3.2 3.2 0 0 0 12 19.8m0-14.6A3.2 3.2 0 0 1 18 6.5a3.4 3.4 0 0 1 1 5.9 3.5 3.5 0 0 1-2 5.7A3.2 3.2 0 0 1 12 19.8m0-14.6v14.6"/><path d="m8.8 10.6 2.1 1.4m4.3-1.4-2.1 1.4M8.8 15.4l2.1-1.2m4.3 1.2-2.1-1.2"/></svg>')}") center/contain no-repeat`;
const CSS = `
${C}{grid-template-columns:34px minmax(0,1fr) auto 34px!important}
${C}>.aone-effort{display:none!important}
${C}>.aone-model-button{display:inline-flex;align-items:center;justify-content:center;grid-area:1/3;width:34px!important;height:34px;min-height:34px;margin:0;padding:0;border:0;background:none;box-shadow:none;color:inherit}
${C}>.aone-model-button::before{content:"";flex:none;width:20px;height:20px;background:var(--accent,currentColor);-webkit-mask:${BRAIN};mask:${BRAIN}}
${S}{position:fixed;inset:0;width:100%!important;z-index:1000;display:flex;flex-direction:column;justify-content:flex-end;background:rgba(0,0,0,.45);direction:ltr;--bg:#f4f3f7;--card:#fff;--fg:#26252c;--dim:#77737f}
${S}[data-dark]{--bg:#1a1a1a;--card:#242424;--fg:#eee;--dim:#999}
${S}>section{max-height:82%;overflow:auto;padding:14px 12px calc(16px + env(safe-area-inset-bottom));border-radius:28px 28px 0 0;background:var(--bg);color:var(--fg)}
${S} header{display:grid;grid-template-columns:40px 1fr 40px;align-items:center;margin:0 0 12px;text-align:center;font-weight:700}
${S} button{all:unset;box-sizing:border-box;cursor:pointer}
${S} header button{font-size:1.6rem;text-align:center}
${S} nav{display:grid;gap:2px;margin:0 0 12px;border-radius:18px;overflow:hidden}
${S} nav button{display:flex;align-items:center;justify-content:space-between;gap:8px;min-height:54px;padding:9px 16px;background:var(--card)}
${S} small{display:block;color:var(--dim);font-size:.76rem}
${S} button[aria-checked=true],${S} button[aria-checked=true] small{color:var(--accent)}
`;

const KEY = "aone.modelUse";
const short = id => id.replace("gemini-", "").replace(/-/g, " ").replace(/\b[a-z]/g, c => c.toUpperCase());
const about = id => id.includes("pro") ? "For complex work" : id.includes("lite") ? "Fastest for quick answers" : "Fast for everyday tasks";
const version = id => parseFloat(id.match(/\d+(\.\d+)?/)?.[0] ?? "0");
// The owner keeps Helium among the main models and Hydrogen under "More models".
const rank = id => id.includes("helium") ? -1 : id.includes("hydrogen") ? 1 : 0;
const uses = () => { try { return JSON.parse(localStorage.getItem(KEY) || "{}"); } catch { return {}; } };
const bump = id => {
  try { const all = uses(); all[id] = (all[id] || 0) + 1; localStorage.setItem(KEY, JSON.stringify(all)); } catch { /* storage is off */ }
};

export function installModelSheet(doc = document) {
  const style = doc.createElement("style");
  style.textContent = CSS;
  doc.head.append(style);
  const selects = () => /** @type {HTMLSelectElement[]} */ (Array.from(doc.querySelectorAll(".aone-chat-main .aone-composer .aone-effort select")));
  const choose = (select, value) => { select.value = value; select.dispatchEvent(new Event("change")); };
  const add = (tag, text, parent) => { const node = doc.createElement(tag); node.textContent = text; parent.append(node); return node; };

  const open = () => {
    const [models, effort] = selects();
    if (!models) return;
    const sheet = doc.createElement("div");
    sheet.className = "aone-sheet";
    const box = add("section", "", sheet);
    const field = doc.querySelector(".aone-composer textarea");
    const rgb = field ? getComputedStyle(field).color.match(/\d+/g) : null;
    sheet.toggleAttribute("data-dark", rgb !== null && Number(rgb[0]) + Number(rgb[1]) + Number(rgb[2]) > 420);
    const plus = doc.querySelector(".aone-composer-attach");
    if (plus) sheet.style.setProperty("--accent", getComputedStyle(plus).color);
    // Rows added to the same list share one card, like the reference picker.
    const card = () => add("nav", "", box);
    const row = (list, title, note, side, action, checked) => {
      const button = add("button", "", list);
      const label = add("span", title, button);
      if (note) add("small", note, label);
      add("span", side, button);
      if (checked !== undefined) button.setAttribute("aria-checked", String(checked));
      button.onclick = action;
    };
    const show = page => {
      box.replaceChildren();
      const head = add("header", "", box);
      add("button", page ? "‹" : "×", head).onclick = () => page ? show("") : sheet.remove();
      add("span", page === "effort" ? "Effort" : page === "more" ? "More models" : "Model", head);
      const count = uses();
      const ids = Array.from(models.options, o => o.value).filter(Boolean)
        .sort((a, b) => rank(a) - rank(b) || (count[b] || 0) - (count[a] || 0) || version(b) - version(a) || a.localeCompare(b));
      const top = ids.slice(0, 4);
      if (models.value && !top.includes(models.value)) top[3] = models.value;
      const list = page === "more" ? ids.filter(id => !top.includes(id)) : top;
      if (page === "effort") {
        const levels = card();
        for (const o of effort.options) {
          row(levels, o.text, "", o.value === effort.value ? "✓" : "", () => { choose(effort, o.value); show(""); }, o.value === effort.value);
        }
        return;
      }
      const group = card();
      for (const id of list) row(group, short(id), about(id), id === models.value ? "✓" : "", () => { bump(id); choose(models, id); sheet.remove(); }, id === models.value);
      if (!list.length) add("small", page ? "No other models." : "No models yet. Add a Google key in Settings.", box);
      if (page) return;
      if (!effort.disabled) row(card(), "Effort", "", (effort.selectedOptions[0]?.text ?? "") + "  ›", () => show("effort"));
      row(card(), "More models", "", "›", () => show("more"));
    };
    sheet.onclick = event => { if (event.target === sheet) sheet.remove(); };
    show("");
    doc.body.append(sheet);
  };

  const sync = () => {
    const box = doc.querySelector(".aone-chat-main .aone-composer");
    if (!box) return;
    let button = /** @type {HTMLButtonElement | null} */ (box.querySelector(":scope > .aone-model-button"));
    if (!button) {
      button = doc.createElement("button");
      button.type = "button";
      button.className = "aone-model-button";
      button.onclick = open;
      box.append(button);
    }
    const plus = box.querySelector(".aone-composer-attach");
    if (plus) button.style.setProperty("--accent", getComputedStyle(plus).color);
    const label = doc.documentElement.lang === "fa" ? "انتخاب مدل" : "Select model";
    if (button.textContent) button.textContent = "";
    if (button.getAttribute("aria-label") !== label) button.setAttribute("aria-label", label);
    if (button.title !== label) button.title = label;
    if (button.getAttribute("aria-haspopup") !== "dialog") button.setAttribute("aria-haspopup", "dialog");
  };
  new MutationObserver(sync).observe(doc.body, { childList: true, subtree: true });
  setInterval(sync, 1000);
  // "Most used" counts picks and sent messages.
  doc.addEventListener("click", event => {
    const target = /** @type {Element} */ (event.target);
    const id = selects()[0]?.value;
    if (id && target.closest?.(".aone-send-button:not(.is-stop)")) bump(id);
  }, true);
}
