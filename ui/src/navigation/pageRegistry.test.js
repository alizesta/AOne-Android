import test from "node:test";
import assert from "node:assert/strict";
import { CONVERSATION_LIST_LABEL, NAVIGATION_ITEMS, PAGE_REGISTRY, isChatWorkspaceVisible, resolvePage } from "./pageRegistry.js";

test("resolves only own registered page identifiers", () => {
  assert.equal(resolvePage("chat"), PAGE_REGISTRY.chat);
  assert.equal(resolvePage("voice"), PAGE_REGISTRY.voice);
  assert.equal(resolvePage("constructor"), null);
  assert.equal(resolvePage("__proto__"), null);
  assert.equal(resolvePage("toString"), null);
  assert.equal(resolvePage(null), null);
});

test("navigation exposes only the active standalone AOne pages", () => {
  const pageIds = NAVIGATION_ITEMS.filter(item => item.kind === "page").map(item => item.id);
  assert.deepEqual(pageIds, ["chat", "gallery", "settings"]);
  assert.equal(new Set(pageIds).size, pageIds.length);
  assert.equal(PAGE_REGISTRY.gallery.label.en, "Library");
});

test("conversation list label is distinct from the Chat route label", () => {
  assert.deepEqual(CONVERSATION_LIST_LABEL, { fa: "لیست", en: "List" });
  assert.equal(PAGE_REGISTRY.chat.label.en, "Chat");
});

test("only the Chat route presents the main chat workspace", () => {
  assert.equal(isChatWorkspaceVisible("chat"), true);
  assert.equal(isChatWorkspaceVisible("settings"), false);
  assert.equal(isChatWorkspaceVisible("gallery"), false);
  assert.equal(isChatWorkspaceVisible("memories"), false);
});
