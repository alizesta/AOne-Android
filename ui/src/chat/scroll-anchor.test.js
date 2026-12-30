import assert from "node:assert/strict";
import test from "node:test";
import { scrollTopForAnchor } from "./scroll-anchor.js";

test("keeps a visible message at the same viewport offset after older history is prepended", () => {
  const afterPrepend = [0, 80, 160, 260, 400, 550, 680];
  assert.equal(scrollTopForAnchor(afterPrepend, 3, -18), 278);
});

test("compensates when measured rows above the anchor become taller", () => {
  const refinedOffsets = [0, 150, 330, 470];
  assert.equal(scrollTopForAnchor(refinedOffsets, 2, 24), 306);
});

test("rejects missing anchors and malformed offsets", () => {
  assert.equal(scrollTopForAnchor([0, 100], -1, 0), null);
  assert.equal(scrollTopForAnchor([0, 100], 1, 0), null);
  assert.equal(scrollTopForAnchor([0, Number.NaN, 200], 1, 0), null);
  assert.equal(scrollTopForAnchor([0, 100, 200], 1, Number.NaN), null);
  assert.equal(scrollTopForAnchor([0, 100, 200], 1, 120), 0);
});
