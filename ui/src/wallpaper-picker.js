// Wallpaper choice in Appearance settings: none, angel, devil or a gallery photo.
const KEY = "aone.ui.wallpaper";
const PHOTO_KEY = "aone.ui.wallpaper.photo";
const PRESETS = { angel: "/avatars/aone-light.jpg", devil: "/avatars/aone-dark.jpg" };
const OPTIONS = [["none", "بدون والپیپر", "None"], ["angel", "فرشته", "Angel"], ["devil", "شیطان", "Devil"], ["photo", "از گالری", "Gallery"]];

const BASE_CSS = `.aone-wallpapers{display:grid;grid-template-columns:repeat(4,1fr);gap:8px;margin:0 0 12px}
.aone-wallpapers button{display:flex;flex-direction:column;align-items:center;gap:6px;padding:0;border:0;background:none;color:inherit;font-size:.8rem;transition:scale .2s}
.aone-wallpapers button:active{scale:.95}
.aone-wallpapers i{display:grid;place-items:center;width:100%;aspect-ratio:9/16;border-radius:14px;border:2px solid transparent;background:rgba(128,128,128,.18) center top/cover;font-style:normal;font-size:1.4rem}
.aone-wallpapers [aria-pressed="true"] i{border-color:var(--th-neon,#8b7650)}`;

function read(key) {
  try { return localStorage.getItem(key); } catch { return null; }
}

/** Shrinks a gallery photo so it fits in local storage. */
async function shrink(file) {
  const bitmap = await createImageBitmap(file);
  const scale = Math.min(1, 1600 / Math.max(bitmap.width, bitmap.height));
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(bitmap.width * scale);
  canvas.height = Math.round(bitmap.height * scale);
  canvas.getContext("2d").drawImage(bitmap, 0, 0, canvas.width, canvas.height);
  return canvas.toDataURL("image/jpeg", 0.82);
}

export function installWallpaperPicker(doc = document) {
  let chosen = read(KEY) ?? "none";
  let photo = read(PHOTO_KEY);
  const style = doc.createElement("style");
  doc.head.append(style);
  const row = doc.createElement("div");
  row.className = "aone-wallpapers";
  const input = doc.createElement("input");
  input.type = "file";
  input.accept = "image/*";
  input.hidden = true;

  const source = (id) => (id === "photo" ? photo : PRESETS[id]);

  const paint = () => {
    const url = source(chosen);
    style.textContent = BASE_CSS + (url ? `
html:root .aone-app.aone-app.aone-app.aone-app.aone-app{background:linear-gradient(light-dark(rgba(231,232,234,.55),rgba(0,0,0,.5)),light-dark(rgba(231,232,234,.55),rgba(0,0,0,.5))),url("${url}") center top/cover fixed!important}
.aone-app .backdrop{display:none}` : "");
    const fa = doc.documentElement.lang === "fa";
    row.replaceChildren(...OPTIONS.map(([id, faName, en]) => {
      const button = doc.createElement("button");
      button.type = "button";
      button.setAttribute("aria-pressed", String(chosen === id));
      const preview = doc.createElement("i");
      if (source(id)) preview.style.backgroundImage = `url("${source(id)}")`;
      else preview.textContent = id === "photo" ? "+" : "∅";
      const name = doc.createElement("span");
      name.textContent = fa ? faName : en;
      button.append(preview, name);
      button.addEventListener("click", () => {
        // A second tap on the chosen gallery photo picks a new one.
        if (id === "photo" && (!photo || chosen === "photo")) input.click();
        else choose(id);
      });
      return button;
    }), input);
  };

  const choose = (id) => {
    chosen = id;
    try { localStorage.setItem(KEY, id); } catch { /* lasts until the app closes */ }
    paint();
  };

  input.addEventListener("change", async () => {
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    try {
      photo = await shrink(file);
    } catch {
      return; // unreadable image: keep the current wallpaper
    }
    try { localStorage.setItem(PHOTO_KEY, photo); } catch { /* lasts until the app closes */ }
    choose("photo");
  });

  const attach = () => {
    const panel = [...doc.querySelectorAll(".aone-settings__panel")].find((node) =>
      ["Appearance", "ظاهر"].includes(node.querySelector("h2")?.textContent));
    if (!panel) { row.remove(); return; }
    if (panel.contains(row)) return;
    paint();
    panel.querySelector(".aone-settings__list")?.before(row);
  };
  new MutationObserver(attach).observe(doc.body, { childList: true, subtree: true });
  paint();
  attach();
}
