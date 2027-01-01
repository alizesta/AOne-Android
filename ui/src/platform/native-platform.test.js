import test from "node:test";
import assert from "node:assert/strict";
import { isEditableKeyboardTarget } from "./native-keyboard.js";
import {
  chooseNativeDirectory,
  fileNameFromPath,
  filesFromAndroidPayload,
  isSupportedAttachment,
  requestNativeConfirmation
} from "./native-platform.js";
import { shouldUseTauriFileDialog } from "../chat/attachment-file.js";

test("page-number shortcuts are blocked while typing in editable controls", () => {
  assert.equal(isEditableKeyboardTarget({ tagName: "TEXTAREA" }), true);
  assert.equal(isEditableKeyboardTarget({ tagName: "INPUT" }), true);
  assert.equal(isEditableKeyboardTarget({ tagName: "SELECT" }), true);
  assert.equal(isEditableKeyboardTarget({ tagName: "DIV", isContentEditable: true }), true);
  assert.equal(isEditableKeyboardTarget({ tagName: "BUTTON" }), false);
  assert.equal(isEditableKeyboardTarget({ tagName: "DIV" }), false);
  assert.equal(isEditableKeyboardTarget(null), false);
});


test("native folder picker returns only a selected directory path", async () => {
  const previous = globalThis.window;
  let options;
  globalThis.window = { __TAURI__: { dialog: { open: async value => { options = value; return "C:\\\\Projects\\\\AOne"; } } } };
  try {
    assert.equal(await chooseNativeDirectory(), "C:\\\\Projects\\\\AOne");
    assert.deepEqual(options, { directory: true, multiple: false });
  } finally {
    if (previous === undefined) delete globalThis.window;
    else globalThis.window = previous;
  }
});

test("native folder picker treats cancellation as no selection", async () => {
  const previous = globalThis.window;
  globalThis.window = { __TAURI__: { dialog: { open: async () => null } } };
  try {
    assert.equal(await chooseNativeDirectory(), null);
  } finally {
    if (previous === undefined) delete globalThis.window;
    else globalThis.window = previous;
  }
});

test("native owner confirmation awaits the Tauri dialog and preserves boolean denial", async () => {
  const previous = globalThis.window;
  const calls = [];
  globalThis.window = {
    __TAURI__: {
      dialog: {
        confirm: async (...args) => {
          calls.push(args);
          return false;
        },
      },
    },
  };
  try {
    assert.equal(await requestNativeConfirmation("Run code?"), false);
    assert.deepEqual(calls, [[
      "Run code?",
      { title: "AOne", kind: "info" },
    ]]);
  } finally {
    if (previous === undefined) delete globalThis.window;
    else globalThis.window = previous;
  }
});

test("ordinary desktop action approval uses an informational dialog", async () => {
  const previous = globalThis.window;
  const calls = [];
  globalThis.window = {
    __TAURI__: {
      dialog: {
        confirm: async (...args) => {
          calls.push(args);
          return true;
        },
      },
    },
  };
  try {
    assert.equal(await requestNativeConfirmation("Allow AOne to open Steam?"), true);
    assert.deepEqual(calls, [[
      "Allow AOne to open Steam?",
      { title: "AOne", kind: "info" },
    ]]);
  } finally {
    if (previous === undefined) delete globalThis.window;
    else globalThis.window = previous;
  }
});

test("standing desktop access remains a warning and requires its own affirmative consent", async () => {
  const previous = globalThis.window;
  const calls = [];
  globalThis.window = {
    __TAURI__: {
      dialog: {
        confirm: async (...args) => {
          calls.push(args);
          return false;
        },
      },
    },
  };
  try {
    assert.equal(await requestNativeConfirmation("Standing access: allow AOne to use your mouse and keyboard for ALL desktop actions?\n\nدسترسی دائمی: اجازه می‌دهی؟"), false);
    assert.deepEqual(calls, [[
      "Standing access: allow AOne to use your mouse and keyboard for ALL desktop actions?\n\nدسترسی دائمی: اجازه می‌دهی؟",
      { title: "AOne", kind: "warning" },
    ]]);
  } finally {
    if (previous === undefined) delete globalThis.window;
    else globalThis.window = previous;
  }
});

test("native owner confirmation reports an unavailable dialog without pretending approval", async () => {
  const previous = globalThis.window;
  globalThis.window = { __TAURI__: {} };
  try {
    assert.equal(await requestNativeConfirmation("Run code?"), undefined);
  } finally {
    if (previous === undefined) delete globalThis.window;
    else globalThis.window = previous;
  }
});

test("native owner confirmation rejects non-boolean dialog results", async () => {
  const previous = globalThis.window;
  globalThis.window = { __TAURI__: { dialog: { confirm: async () => ({ approved: true }) } } };
  try {
    await assert.rejects(
      requestNativeConfirmation("Run code?"),
      /did not return a boolean/,
    );
  } finally {
    if (previous === undefined) delete globalThis.window;
    else globalThis.window = previous;
  }
});


test("native path filenames decode to a safe basename exactly once", () => {
  assert.equal(
    fileNameFromPath("%2Fstorage%2Femulated%2F0%2FPictures%2Fimage_1.png"),
    "image_1.png"
  );
  assert.equal(
    fileNameFromPath("file:///storage/emulated/0/Pictures/my%20photo.png"),
    "my photo.png"
  );
  assert.equal(fileNameFromPath("C:\\Users\\Owner\\Pictures\\عکس.png"), "عکس.png");
});

test("native attachment filter matches image MIME accept values to file extensions", () => {
  const accept = "image/png,image/jpeg,image/gif,image/webp,.txt,.md";
  assert.equal(isSupportedAttachment("image.png", accept), true);
  assert.equal(isSupportedAttachment("image.jpg", accept), true);
  assert.equal(isSupportedAttachment("notes.md", accept), true);
  assert.equal(isSupportedAttachment("image.bmp", accept), false);
});

test("Android file inputs remain owned by the WebView content URI picker", () => {
  assert.equal(shouldUseTauriFileDialog(true), false);
  assert.equal(shouldUseTauriFileDialog(false), true);
});


test("Android attachments are pulled in bounded chunks and always released", async () => {
  const source = Uint8Array.from({ length: 100_000 }, (_, index) => index % 251);
  const calls = [];
  const released = [];
  const bridge = {
    readPickedFile(id, offset, length) {
      calls.push({ id, offset, length });
      const chunk = source.slice(offset, offset + length);
      let binary = "";
      for (const byte of chunk) binary += String.fromCharCode(byte);
      return btoa(binary);
    },
    releasePickedFile(id) { released.push(id); }
  };
  const files = await filesFromAndroidPayload({
    files: [{
      id: "android-file-1",
      name: "photo.png",
      mime: "image/png",
      size: source.length
    }]
  }, bridge);

  assert.equal(files.length, 1);
  assert.equal(files[0].name, "photo.png");
  assert.equal(files[0].type, "image/png");
  assert.deepEqual(new Uint8Array(await files[0].arrayBuffer()), source);
  assert.deepEqual(calls.map(call => [call.offset, call.length]), [
    [0, 48 * 1024],
    [48 * 1024, 48 * 1024],
    [96 * 1024, 100_000 - 96 * 1024]
  ]);
  assert.ok(calls.every(call => call.id === "android-file-1" && call.length <= 48 * 1024));
  assert.deepEqual(released, ["android-file-1"]);
});

test("Android attachment byte handles are released after a failed chunk", async () => {
  const released = [];
  const bridge = {
    readPickedFile() { return "not base64!"; },
    releasePickedFile(id) { released.push(id); }
  };
  const files = await filesFromAndroidPayload({
    files: [{ id: "broken", name: "photo.png", mime: "image/png", size: 4 }]
  }, bridge);
  assert.equal(files.length, 0);
  assert.deepEqual(released, ["broken"]);
});
