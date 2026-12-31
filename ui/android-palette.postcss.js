// The owner wants gold on Android only for what is chosen. Every other gold light-mode colour
// becomes a neutral of the same lightness there; desktop and the dark theme are unchanged.
// Chosen states are turned back to gold in src/platform/android-light.css.
const GOLD = /light-dark\(\s*(#[0-9a-f]{3,8}\b|rgba?\([\d\s.,/%]*\))/gi;

/** @param {string} color */
function channels(color) {
  if (!color.startsWith("#")) {
    const n = color.match(/[\d.]+/g)?.map(Number) ?? [];
    return [n[0], n[1], n[2], n[3] ?? 1];
  }
  let hex = color.slice(1);
  if (hex.length < 6) hex = [...hex].map(c => c + c).join("");
  const [r, g, b, a] = [0, 2, 4, 6].map(i => parseInt(hex.slice(i, i + 2), 16));
  return [r, g, b, hex.length === 8 ? a / 255 : 1];
}

/**
 * The neutral twin of a gold, olive or cream colour, or null for any other colour.
 * @param {string} color
 * @param {number} [fade] scales the alpha, for glows that would turn into grey smudges
 */
export function neutral(color, fade = 1) {
  const [r, g, b, a] = channels(color);
  const max = Math.max(r, g, b), min = Math.min(r, g, b), d = max - min;
  if (!d) return null;
  const hue = 60 * (max === r ? ((g - b) / d + 6) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4);
  const light = (max + min) / 510;
  if (hue < 28 || hue > 68 || d / 255 / (1 - Math.abs(2 * light - 1)) < 0.08) return null;
  const v = Math.round(light * 255);
  return `rgba(${v}, ${v}, ${Math.min(255, v + 4)}, ${Number((a * fade).toFixed(3))})`;
}

/** @returns {import("postcss").Plugin} */
export default function androidPalette() {
  return {
    postcssPlugin: "aone-android-palette",
    OnceExit(root, { postcss }) {
      const twins = new Map();
      root.walkDecls(decl => {
        if (!decl.value.includes("light-dark(")) return;
        const glow = /shadow|filter|glow/.test(decl.prop);
        decl.value = decl.value.replace(GOLD, (match, color) => {
          const twin = neutral(color, glow ? 0.35 : 1);
          if (!twin) return match;
          const name = `--android-${color.replace(/[^0-9a-z]+/gi, "-").replace(/^-|-$/g, "")}${glow ? "-glow" : ""}`;
          twins.set(name, twin);
          return `light-dark(var(${name}, ${color})`;
        });
      });
      if (!twins.size) return;
      const rule = postcss.rule({ selector: "html.aone-android", source: root.source });
      for (const [prop, value] of twins) rule.append(postcss.decl({ prop, value, source: root.source }));
      root.append(rule);
    }
  };
}
