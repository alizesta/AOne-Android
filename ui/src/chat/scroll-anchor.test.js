import assert from "node:assert/strict";
import test from "node:test";
import { scrollTopForAnchor } from "./scroll-anchor.js";

test("keeps a visible message at the same viewport offset after older history is prepended", () => {
  const before = [0, 100, 240, 390, 520];
  const anchorTop = -18;
  const afterPrepend = [0, 80, 160, 260, 400, 550, 680];
  const oldMessageIndexAfterPrepend = 3;

  assert.equal(scrollTopForAnchor(afterPrepend, oldMessageIndexAfterPrepend, anchorTop), 278);
});

test("compensates when measured rows above the anchor become taller", () => {
  const refinedOffsets = [0, 150, 330, 470];
  assert.equal(scrollTopForAnchor(refinedOffsets, 2, 24), 306);
});

test("does not produce invalid scroll positions for missing anchors or malformed offsets", () => {
  assert.equal(scrollTopForAnchor([0, 100], -1, 0), null);
  assert.equal(scrollTopForAnchor([0, 100], 1, 0), null);
  assert.equal(scrollTopForAnchor([0, Number.NaN, 200], 1, 0), null);
  assert.equal(scrollTopForAnchor([0, 100, 200], 1, Number.NaN), null);
  assert.equal(scrollTopForAnchor([0, 100, 200], 1, 120), 0);
});
