// "Personality and behaviour": the owner's own description, added to the Assistant settings panel.
import { normalizeSettingsSnapshot } from "../packages/settings/src/settings-snapshot.js";

const TEXT = {
  en: { title: "Personality and behaviour", save: "Save", saved: "Saved. It applies from the next message.", failed: "Could not save.",
    hint: "Describe how AOne should be and how it should treat you. Example: playful and warm, casual speech, call me by name." },
  fa: { title: "شخصیت و رفتار", save: "ذخیره", saved: "ذخیره شد. از پیام بعدی اعمال می‌شود.", failed: "ذخیره نشد.",
    hint: "بنویس ای‌وان چه‌طور باشد و با تو چه‌طور رفتار کند. مثلاً: شوخ و مهربان، خودمانی حرف بزن، اسمم را صدا کن." },
};

export function installPersonaEditor(call, doc = document) {
  const box = doc.createElement("div");
  box.className = "aone-persona";
  const title = doc.createElement("strong");
  const area = doc.createElement("textarea");
  area.rows = 6;
  area.maxLength = 2000;
  area.dir = "auto";
  const foot = doc.createElement("div");
  const status = doc.createElement("span");
  status.setAttribute("role", "status");
  const button = doc.createElement("button");
  button.type = "button";
  button.className = "aone-glass-button aone-glass-button--accent";
  foot.append(status, button);
  box.append(title, area, foot);

  const text = () => TEXT[doc.documentElement.lang === "fa" ? "fa" : "en"];
  const paint = () => {
    title.textContent = text().title;
    area.placeholder = text().hint;
    area.setAttribute("aria-label", text().title);
    button.textContent = text().save;
  };
  let dirty = false;
  const load = async () => {
    try {
      const { values } = normalizeSettingsSnapshot(await call("settings.get", { keys: ["persona"] }));
      if (!dirty) area.value = typeof values.persona === "string" ? values.persona : "";
    } catch { /* the Core is not connected yet */ }
  };
  area.addEventListener("input", () => { dirty = true; status.textContent = ""; });
  button.addEventListener("click", async () => {
    try {
      await call("settings.set", { key: "persona", value: area.value.trim() });
      dirty = false;
      status.textContent = text().saved;
    } catch { status.textContent = text().failed; }
  });

  const attach = () => {
    const panel = [...doc.querySelectorAll(".aone-settings__panel")].find((node) =>
      ["Assistant / AI", "دستیار و هوش مصنوعی"].includes(node.querySelector("h2")?.textContent));
    if (!panel) { box.remove(); return; }
    if (panel.contains(box)) return;
    paint();
    status.textContent = "";
    panel.querySelector(".aone-settings__list")?.before(box) ?? panel.append(box);
    void load();
  };
  new MutationObserver(attach).observe(doc.body, { childList: true, subtree: true, characterData: true });
  attach();
}
