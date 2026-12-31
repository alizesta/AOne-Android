import test from "node:test";
import assert from "node:assert/strict";
import { resolveAndroidBackAction } from "./android-back.js";

test("Android Back closes the conversation drawer before leaving the page", () => {
  assert.equal(resolveAndroidBackAction({ drawerOpen: true }), "close-drawer");
});

test("Android Back from a Settings detail shows the Settings menu", () => {
  assert.equal(resolveAndroidBackAction({ settingsDetail: true }), "show-settings-menu");
});

test("Android Back from Memory returns to the Settings home", () => {
  assert.equal(resolveAndroidBackAction({ memoryPage: true }), "open-settings");
});

test("Android Back from Voice returns to the Settings home", () => {
  assert.equal(resolveAndroidBackAction({ voicePage: true }), "open-settings");
});

test("the app root delegates Back to Tauri's default exit behavior", () => {
  assert.equal(resolveAndroidBackAction(), "delegate");
});

test("Memory route takes precedence over a stale Settings-detail marker", () => {
  assert.equal(resolveAndroidBackAction({ memoryPage: true, settingsDetail: true }), "open-settings");
});
