const MIME_BY_EXTENSION = Object.freeze({
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".jpeg": "image/jpeg",
  ".gif": "image/gif",
  ".webp": "image/webp",
});

function decodeOnce(value) {
  try {
    return decodeURIComponent(value);
  } catch {
    return value;
  }
}

/**
 * Convert a local path or file/content URI into a safe display basename.
 * Only the final path segment is decoded, once; the caller's original path is never changed.
 */
export function normalizeAttachmentName(value) {
  let input = String(value ?? "").trim();
  if (!input) return "attachment";

  if (/^(?:file|content):\/\//i.test(input)) {
    try {
      input = new URL(input).pathname || input;
    } catch {
      // Keep the original path and continue with conservative basename handling.
    }
  }

  const withoutSuffix = input.split(/[?#]/, 1)[0];
  const lastSegment = withoutSuffix.replace(/\\/g, "/").split("/").filter(Boolean).pop() || "";
  const decoded = decodeOnce(lastSegment);
  const basename = decoded.replace(/\\/g, "/").split("/").filter(Boolean).pop() || "";
  const safe = basename.replace(/[\u0000-\u001f\u007f]/g, "").trim();

  if (!safe || safe === "." || safe === "..") return "attachment";
  return safe.slice(0, 255);
}

export function attachmentExtension(value) {
  const name = normalizeAttachmentName(value);
  const dot = name.lastIndexOf(".");
  return dot > 0 ? name.slice(dot).toLowerCase() : "";
}

export function attachmentMime(value, suppliedMime = "") {
  const knownMime = MIME_BY_EXTENSION[attachmentExtension(value)];
  if (knownMime) return knownMime;

  const mime = String(suppliedMime ?? "").trim().split(";", 1)[0].toLowerCase();
  const validMime = /^[a-z0-9][a-z0-9!#$&^_.+-]{0,63}\/[a-z0-9][a-z0-9!#$&^_.+-]{0,63}$/i;
  return validMime.test(mime) ? mime : "text/plain";
}

/** Match an extension against both extension and MIME tokens in an HTML accept attribute. */
export function isAcceptedAttachmentName(value, accept = "") {
  const extension = attachmentExtension(value);
  if (!extension) return false;
  const accepted = String(accept)
    .split(",")
    .map(token => token.trim().toLowerCase())
    .filter(Boolean);

  if (accepted.includes(extension) || accepted.includes("*/*")) return true;
  const mime = MIME_BY_EXTENSION[extension];
  if (!mime) return false;
  return accepted.includes(mime) || accepted.includes(mime.split("/", 1)[0] + "/*");
}

/** Android WebView owns content:// resolution; desktop Tauri owns native path dialogs. */
export function shouldUseTauriFileDialog(isAndroid) {
  return !Boolean(isAndroid);
}
