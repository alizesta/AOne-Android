const SAFE_HTTP_DIAGNOSTIC = /\bHTTP [1-5]\d{2}(?:, [A-Z][A-Z0-9_]{0,63}){0,2}\b/;
// Rust includes only allowlisted Gemini request paths. Keep a second UI-side allowlist so
// provider text, prompt content and credential-like field names never reach the chat surface.
const SAFE_REQUEST_FIELD = /\bfield=((?:tools|contents|systemInstruction|generationConfig|safetySettings|cachedContent)[A-Za-z0-9_.\[\]]{0,150})(?=[),\s]|$)/;
const SAFE_REQUEST_SHAPE = /\[model=([A-Za-z0-9._:-]{1,120}) turns=([umCRI]{0,256}) tools=(\d{1,3})\]/;
const SENSITIVE_FIELD_PART = /api_?key|apikey|secret|password|token|credential|private_?key/i;

export function formatRequestFailure({
  code = "",
  detail = "",
  message = "",
  fallback = "The request failed.",
  known = {},
} = {}) {
  const normalizedCode = String(code).trim();
  const knownMessage = Object.hasOwn(known, normalizedCode) ? known[normalizedCode] : "";
  const base = String(knownMessage || message || fallback);
  const rawDetail = typeof detail === "string" ? detail : "";
  const diagnostics = [];
  const http = SAFE_HTTP_DIAGNOSTIC.exec(rawDetail)?.[0];
  if (http) diagnostics.push(http);

  const field = SAFE_REQUEST_FIELD.exec(rawDetail)?.[1];
  if (field && !SENSITIVE_FIELD_PART.test(field)) {
    diagnostics.push("field=" + field);
  }

  // Gemini's server-side diagnostic contains only model id, role-shape markers and tool count.
  // Do not display arbitrary provider text or any request/message contents.
  const shape = SAFE_REQUEST_SHAPE.exec(rawDetail);
  if (shape) {
    diagnostics.push("model=" + shape[1] + " turns=" + shape[2] + " tools=" + shape[3]);
  }

  return diagnostics.length ? base + " [" + diagnostics.join("; ") + "]" : base;
}
