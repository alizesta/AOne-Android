import test from "node:test";
import assert from "node:assert/strict";
import { resolveAndroidSwipe } from "./android-swipe.js";

const base = { viewportWidth: 400, currentTab: 0, tabCount: 3, area: "chat" };

test("a left swipe across chat messages advances to the next tab", () => {
  assert.deepEqual(
    resolveAndroidSwipe({ x: 220, y: 240 }, { x: 130, y: 246 }, base),
    { type: "navigate", index: 1 }
  );
});

test("a right swipe from the left edge opens the conversations drawer", () => {
  assert.deepEqual(
    resolveAndroidSwipe({ x: 24, y: 240 }, { x: 112, y: 242 }, base),
    { type: "open-drawer" }
  );
});

test("a left swipe inside the open conversations drawer closes it", () => {
  assert.deepEqual(
    resolveAndroidSwipe({ x: 240, y: 240 }, { x: 150, y: 244 }, { ...base, area: "drawer" }),
    { type: "close-drawer" }
  );
});

test("vertical scrolling and short horizontal movement are ignored", () => {
  assert.equal(resolveAndroidSwipe({ x: 200, y: 100 }, { x: 230, y: 180 }, base), null);
  assert.equal(resolveAndroidSwipe({ x: 200, y: 100 }, { x: 250, y: 104 }, base), null);
});

test("a swipe cannot navigate beyond the first or last tab", () => {
  assert.equal(resolveAndroidSwipe({ x: 200, y: 100 }, { x: 280, y: 102 }, base), null);
  assert.equal(
    resolveAndroidSwipe({ x: 200, y: 100 }, { x: 120, y: 102 }, { ...base, currentTab: 2 }),
    null
  );
});
