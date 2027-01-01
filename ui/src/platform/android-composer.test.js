import test from "node:test";
import assert from "node:assert/strict";
import { getComposerSizing } from "./android-composer.js";

const lineHeight = 24;
const verticalPadding = 16;

for (const lines of [2, 3, 9]) {
  test(`composer grows to show ${lines} lines`, () => {
    const measured = lineHeight * lines + verticalPadding;
    assert.deepEqual(
      getComposerSizing({ scrollHeight: measured, lineHeight, verticalPadding }),
      { height: measured, maxHeight: lineHeight * 9 + verticalPadding, scrollable: false }
    );
  });
}

test("composer caps at nine lines and enables internal scrolling beyond the cap", () => {
  const maxHeight = lineHeight * 9 + verticalPadding;
  assert.deepEqual(
    getComposerSizing({ scrollHeight: maxHeight + lineHeight, lineHeight, verticalPadding }),
    { height: maxHeight, maxHeight, scrollable: true }
  );
});

test("composer sizing tolerates invalid measurements without producing negative dimensions", () => {
  assert.deepEqual(
    getComposerSizing({ scrollHeight: -10, lineHeight: 0, verticalPadding: -4 }),
    { height: 0, maxHeight: 180, scrollable: false }
  );
});
