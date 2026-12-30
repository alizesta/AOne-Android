import test from "node:test";
import assert from "node:assert/strict";
import { applyTheme } from "./theme-picker.js";

function fakeDocument() {
  return {
    documentElement: {
      dataset: { aoneTheme: "dark" },
      style: { colorScheme: "dark" }
    }
  };
}

test("explicit light mode updates the document color scheme", () => {
  const doc = fakeDocument();
  applyTheme(doc, "light");
  assert.equal(doc.documentElement.dataset.aoneTheme, "light");
  assert.equal(doc.documentElement.style.colorScheme, "light");
});

test("explicit dark mode updates the document color scheme", () => {
  const doc = fakeDocument();
  applyTheme(doc, "dark");
  assert.equal(doc.documentElement.dataset.aoneTheme, "dark");
  assert.equal(doc.documentElement.style.colorScheme, "dark");
});

test("automatic mode clears the override and follows the system scheme", () => {
  const doc = fakeDocument();
  applyTheme(doc, "auto");
  assert.equal("aoneTheme" in doc.documentElement.dataset, false);
  assert.equal(doc.documentElement.style.colorScheme, "");
});
