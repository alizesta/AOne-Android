import test from "node:test";
import assert from "node:assert/strict";
import { isConversationUpdateAck, streamView, transcriptFromExport } from "./conversation-contract.js";

test("rename/pin ack accepts the Host object for the same conversation only", () => {
  assert.equal(isConversationUpdateAck({ conversation_id: "c1" }, "c1"), true);
  assert.equal(isConversationUpdateAck({ conversation_id: "c2" }, "c1"), false);
  assert.equal(isConversationUpdateAck(false, "c1"), false);
  assert.equal(isConversationUpdateAck(null, "c1"), false);
  assert.equal(isConversationUpdateAck({}, "c1"), false);
});

test("transcript export uses the Host transcript field and reports truncation", () => {
  assert.deepEqual(transcriptFromExport({ transcript: "You: hi\n", truncated: false }), { transcript: "You: hi", truncated: false });
  assert.equal(transcriptFromExport({ transcript: "x", truncated: true }).truncated, true);
});

test("unusable exports are rejected", () => {
  for (const bad of [false, null, {}, { transcript: "  " }, { messages: [] }]) assert.equal(transcriptFromExport(bad), null);
});

test("switching during a stream keeps the reply in its own conversation, and cancel leaves none", () => {
  assert.deepEqual(streamView("c1", "c1", "partial"), { viewingRun: true, shownStreamingText: "partial" });
  assert.deepEqual(streamView("c1", "c2", "partial"), { viewingRun: false, shownStreamingText: "" });
  assert.deepEqual(streamView("c1", "c1", "partial more"), { viewingRun: true, shownStreamingText: "partial more" });
  // After cancel or completion the run and its buffer are both cleared.
  assert.deepEqual(streamView("", "c2", ""), { viewingRun: true, shownStreamingText: "" });
});
