/**
 * Convert a visible row anchor into the scrollTop needed to keep it at the same
 * viewport-relative offset after rows are inserted or their measured heights change.
 */
export function scrollTopForAnchor(offsets, index, viewportTop) {
  if (!Array.isArray(offsets) || !Number.isInteger(index) || index < 0 || index >= offsets.length - 1) return null;
  const rowTop = Number(offsets[index]);
  const top = Number(viewportTop);
  if (!Number.isFinite(rowTop) || !Number.isFinite(top)) return null;
  return Math.max(0, rowTop - top);
}
// Rebuild: the previous APK run for the settings row sizes was cancelled.
