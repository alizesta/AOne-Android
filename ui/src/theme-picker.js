// Light, dark or follow Windows. Adds one row to the Appearance settings panel.
const KEY = "aone.ui.theme";
const MODES = [["auto", "خودکار (ویندوز)", "Automatic (Windows)"], ["light", "روشن", "Light"], ["dark", "تاریک", "Dark"]];

function stored() {
  try { return localStorage.getItem(KEY); } catch { return null; }
}

export function installThemePicker(doc = document) {
  let chosen = stored() ?? "auto";
  const apply = () => {
    if (chosen === "auto") delete doc.documentElement.dataset.aoneTheme;
    else doc.documentElement.dataset.aoneTheme = chosen;
  };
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
  const view = doc.defaultView;
  const system = view?.matchMedia?.("(prefers-color-scheme: dark)");
  const isDark = () => chosen === "dark" || (chosen === "auto" && Boolean(system?.matches));
  // Keep the sidebar portrait in sync with the selected/system theme.
  const paintPortrait = () => {
    const image = /** @type {HTMLImageElement | null} */ (doc.querySelector(".aone-identity-portrait"));
    const wanted = `/avatars/aone-${isDark() ? "dark" : "light"}.jpg`;
    if (!image || image.dataset.wanted === wanted) return;
    image.dataset.wanted = wanted;
    image.src = wanted;
  };
  const choose = (mode) => {
    chosen = mode;
    try { localStorage.setItem(KEY, chosen); } catch { /* lasts until the app closes */ }
    apply();
    select.value = chosen;
    paintPortrait();
  };
  system?.addEventListener?.("change", paintPortrait);
  select.addEventListener("change", () => choose(select.value));
  const attach = () => {
    paintPortrait();
    const panel = [...doc.querySelectorAll(".aone-settings__panel")].find((node) =>
      ["Appearance", "ظاهر"].includes(node.querySelector("h2")?.textContent));
    if (!panel) { row.remove(); return; }
    if (panel.contains(row)) return;
    paint();
    panel.querySelector(".aone-settings__list")?.before(row);
  };
  new MutationObserver(attach).observe(doc.body, { childList: true, subtree: true, characterData: true });
  doc.defaultView?.addEventListener("storage", (event) => {
    if (event.key === KEY && event.newValue) { chosen = event.newValue; apply(); paint(); paintPortrait(); }
  });
  apply();
  attach();
}
