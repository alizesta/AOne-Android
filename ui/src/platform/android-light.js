/** Marks the page while the light palette is showing, chosen or followed from the system. */
export function installAndroidLight(doc = document) {
  const root = doc.documentElement;
  const system = matchMedia("(prefers-color-scheme: light)");
  const sync = () => root.classList.toggle("aone-light", root.dataset.aoneTheme ? root.dataset.aoneTheme === "light" : system.matches);
  new MutationObserver(sync).observe(root, { attributes: true, attributeFilter: ["data-aone-theme"] });
  system.addEventListener("change", sync);
  sync();
}
