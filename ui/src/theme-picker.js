// Light, dark or follow the system color scheme. Adds one row to Appearance settings.
const KEY = "aone.ui.theme";
const MODES = [["auto", "خودکار (سیستم)", "Automatic (system)"], ["light", "روشن", "Light"], ["dark", "تاریک", "Dark"]];

function stored() {
  try { return localStorage.getItem(KEY); } catch { return null; }
}

/** Apply the selected palette to both application CSS and browser-native controls. */
export function applyTheme(doc, mode) {
  const root = doc.documentElement;
  if (mode === "light" || mode === "dark") {
    root.dataset.aoneTheme = mode;
    root.style.colorScheme = mode;
    return;
  }
  delete root.dataset.aoneTheme;
  root.style.colorScheme = "";
}

export function installThemePicker(doc = document) {
  let chosen = stored() ?? "auto";
  const apply = () => applyTheme(doc, chosen);
  const row = doc.createElement("label");
  row.className = "aone-setting-row aone-font-row";
  const name = doc.createElement("span");
  const select = doc.createElement("select");
  row.append(name, select);
  const paint = () => {
    const fa = doc.documentElement.lang === "fa";
    name.textContent = fa ? "پوسته" : "Theme";
    select.replaceChildren(...MODES.map(([id, faName, en]) => new Option(fa ? faName : en, id)));
    select.value = chosen;
  };
  // Sidebar button: one click flips between light and dark.
  const view = doc.defaultView;
  const system = view?.matchMedia?.("(prefers-color-scheme: dark)");
  const isDark = () => chosen === "dark" || (chosen === "auto" && Boolean(system?.matches));
  const toggle = doc.createElement("button");
  toggle.type = "button";
  toggle.className = "aone-theme-toggle";
  const icon = doc.createElement("span");
  icon.className = "aone-icon";
  icon.setAttribute("aria-hidden", "true");
  const text = doc.createElement("span");
  toggle.append(icon, text);
  // The portrait follows the theme.
  const paintPortrait = () => {
    const image = /** @type {HTMLImageElement | null} */ (doc.querySelector(".aone-identity-portrait"));
    const wanted = `/avatars/aone-${isDark() ? "dark" : "light"}.jpg`;
    if (!image || image.dataset.wanted === wanted) return;
    image.dataset.wanted = wanted;
    image.src = wanted;
  };
  const paintToggle = () => {
    paintPortrait();
    const fa = doc.documentElement.lang === "fa";
    const glyph = isDark() ? "\u2600" : "\u263E";
    const label = isDark() ? (fa ? "حالت روشن" : "Light mode") : (fa ? "حالت تاریک" : "Dark mode");
    // Write only on change: the observer below also sees these edits.
    if (icon.textContent !== glyph) icon.textContent = glyph;
    if (text.textContent !== label) text.textContent = label;
    const mode = isDark() ? "sun" : "moon";
    if (toggle.dataset.icon !== mode) toggle.dataset.icon = mode;
  };
  const choose = (mode) => {
    chosen = mode;
    try { localStorage.setItem(KEY, chosen); } catch { /* lasts until the app closes */ }
    apply();
    select.value = chosen;
    paintToggle();
  };
  toggle.addEventListener("click", () => choose(isDark() ? "light" : "dark"));
  system?.addEventListener?.("change", paintToggle);
  select.addEventListener("change", () => choose(select.value));
  const attach = () => {
    const side = doc.querySelector(".aone-side");
    if (side) {
      if (!side.contains(toggle)) side.append(toggle);
      paintToggle();
    }
    const panel = [...doc.querySelectorAll(".aone-settings__panel")].find((node) =>
      ["Appearance", "ظاهر"].includes(node.querySelector("h2")?.textContent));
    if (!panel) { row.remove(); return; }
    if (panel.contains(row)) return;
    paint();
    panel.querySelector(".aone-settings__list")?.before(row);
  };
  new MutationObserver(attach).observe(doc.body, { childList: true, subtree: true, characterData: true });
  doc.defaultView?.addEventListener("storage", (event) => {
    if (event.key === KEY && event.newValue) { chosen = event.newValue; apply(); paint(); paintToggle(); }
  });
  apply();
  attach();
}
