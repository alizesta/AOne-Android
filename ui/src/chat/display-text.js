const INTERNAL_EMOTION_PREFIX = /^\s*\[(?:emotion[=:]\s*)?(?:neutral|happy|excited|sad|bored|angry|shy|surprised|thinking|sleepy)\s*[:|,=]\s*(?:100|[1-9]?\d)\s*\]\s*/i;

/**
 * Remove the legacy model-only emotion prefix from assistant text.
 * It is presentation metadata, not part of the user's conversation.
 */
// `[[at:X,Y]]` or `[[box:X1,Y1,X2,Y2]]` tells the island where on screen a reply points; it is never shown or spoken.
// The second alternative hides a marker that is still streaming in.
const SCREEN_POINT = /\s*(\[\[(?:at|box|px):[-\d\s,]*\]\]|\[\[(?:at?|bo?x?|px?)?:?[-\d\s,]*\]?$)/g;

export function stripInternalEmotionPrefix(value) {
  return typeof value === "string" ? value.replace(INTERNAL_EMOTION_PREFIX, "").replace(SCREEN_POINT, "") : "";
}

const DISPLAY_VALUE_KEYS = Object.freeze([
  "label", "display_name", "displayName", "name", "title", "text", "value",
  "mood", "state", "current_state", "active_emotion", "behavior", "behaviour"
]);

/**
 * Resolve API values into safe UI text. Never use String(object): it leaks
 * "[object Object]" into the interface when the backend wraps localized values.
 */
export function toDisplayText(value, locale = "en", fallback = "") {
  return resolveDisplayText(value, locale, fallback, 0);
}

function resolveDisplayText(value, locale, fallback, depth) {
  if (depth > 4 || value == null) return fallback;
  if (typeof value === "string") return value.trim() || fallback;
  if (typeof value === "number") return Number.isFinite(value) ? String(value) : fallback;
  if (Array.isArray(value) || typeof value !== "object") return fallback;

  const localizedKeys = locale === "fa"
    ? ["fa", "fa-IR", "fa_IR", "persian"]
    : ["en", "en-US", "en_US", "english"];
  for (const key of [...localizedKeys, ...DISPLAY_VALUE_KEYS]) {
    if (!Object.prototype.hasOwnProperty.call(value, key) || value[key] === value) continue;
    const resolved = resolveDisplayText(value[key], locale, "", depth + 1);
    if (resolved) return resolved;
  }
  return fallback;
}
