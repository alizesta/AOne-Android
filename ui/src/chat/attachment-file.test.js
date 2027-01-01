import test from "node:test";
import assert from "node:assert/strict";
import {
  attachmentExtension,
  attachmentMime,
  isAcceptedAttachmentName,
  normalizeAttachmentName,
  shouldUseTauriFileDialog,
} from "./attachment-file.js";

test("normalizes a percent-encoded Android storage path to its basename", () => {
  assert.equal(
    normalizeAttachmentName("%2Fstorage%2Femulated%2F0%2FPictures%2Ffile_0000000098c091f59e07daf45103196b.png"),
    "file_0000000098c091f59e07daf45103196b.png"
  );
  assert.equal(
    attachmentExtension("%2Fstorage%2Femulated%2F0%2FPictures%2Fphoto.png"),
    ".png"
  );
});

test("handles file URIs, escaped spaces, backslashes and non-Latin names", () => {
  assert.equal(
    normalizeAttachmentName("file:///storage/emulated/0/Pictures/my%20photo.png"),
    "my photo.png"
  );
  assert.equal(
    normalizeAttachmentName("C:\\Users\\Owner\\Pictures\\عکس نهایی.png"),
    "عکس نهایی.png"
  );
});

test("extracts the name from a content URI without leaking its authority or path", () => {
  assert.equal(
    normalizeAttachmentName("content://com.android.providers.documents/document/msf%3A123%2Freport%20final.png"),
    "report final.png"
  );
});

test("does not throw or double-decode malformed and literal percent sequences", () => {
  assert.equal(normalizeAttachmentName("/storage/Pictures/bad%ZZ.png"), "bad%ZZ.png");
  assert.equal(normalizeAttachmentName("/storage/Pictures/100%25-ready.png"), "100%-ready.png");
});

test("maps image extensions to their concrete MIME types", () => {
  assert.equal(attachmentMime("photo.png", "image/*"), "image/png");
  assert.equal(attachmentMime("photo.jpeg", ""), "image/jpeg");
  assert.equal(attachmentMime("photo.webp", "application/octet-stream"), "image/webp");
  assert.equal(attachmentMime("notes.txt", "%2Fstorage%2Ffoo.txt"), "text/plain");
  assert.equal(attachmentMime("notes.txt", "text/markdown; charset=utf-8"), "text/markdown");
});

test("matches native image MIME accept tokens to extensions", () => {
  const accept = "image/png,image/jpeg,image/gif,image/webp,.txt,.md";
  assert.equal(isAcceptedAttachmentName("photo.png", accept), true);
  assert.equal(isAcceptedAttachmentName("photo.jpg", accept), true);
  assert.equal(isAcceptedAttachmentName("photo.gif", accept), true);
  assert.equal(isAcceptedAttachmentName("photo.webp", accept), true);
  assert.equal(isAcceptedAttachmentName("notes.md", accept), true);
  assert.equal(isAcceptedAttachmentName("payload.bmp", accept), false);
  assert.equal(isAcceptedAttachmentName("no-extension", accept), false);
});

test("Android file inputs use the WebView picker instead of a Tauri path dialog", () => {
  assert.equal(shouldUseTauriFileDialog(true), false);
  assert.equal(shouldUseTauriFileDialog(false), true);
});
