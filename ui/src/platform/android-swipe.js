const MIN_SWIPE_PX = 60;
const AXIS_RATIO = 2;
const LEFT_EDGE_RATIO = 0.18;

/**
 * Classify a horizontal Android touch gesture without coupling the decision to the DOM.
 * @param {{x:number,y:number}} start
 * @param {{x:number,y:number}} end
 * @param {{area:"chat"|"drawer",viewportWidth:number,currentTab:number,tabCount:number}} options
 */
export function resolveAndroidSwipe(start, end, options) {
  const values = [start?.x, start?.y, end?.x, end?.y, options?.viewportWidth];
  if (!values.every(Number.isFinite) || options.viewportWidth <= 0) return null;

  const dx = end.x - start.x;
  const dy = end.y - start.y;
  if (Math.abs(dx) < MIN_SWIPE_PX || Math.abs(dx) < AXIS_RATIO * Math.abs(dy)) return null;

  if (options.area === "drawer") return dx < 0 ? { type: "close-drawer" } : null;
  if (options.area !== "chat") return null;

  // A right swipe from the screen edge opens conversation history.
  if (dx > 0 && start.x < options.viewportWidth * LEFT_EDGE_RATIO) {
    return { type: "open-drawer" };
  }

  const nextIndex = options.currentTab + (dx < 0 ? 1 : -1);
  if (!Number.isInteger(nextIndex) || nextIndex < 0 || nextIndex >= options.tabCount) return null;
  return { type: "navigate", index: nextIndex };
}
