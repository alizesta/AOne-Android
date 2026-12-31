import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { effortLevels, pickModel } from "./effort-picker.js";

const schema = JSON.parse(readFileSync(new URL("../../../aone/ui_bridge/ui-bridge-v1.schema.json", import.meta.url), "utf8"));
const bound = schema["x-aone-commands"]["providers.set_model_pref"].properties.priority;

test("every effort pick is a priority the bridge accepts", async () => {
  const id = "gemini-helium";
  const view = { projects: [{ project: "p", models: [{ id, tier: "free" }] }] };
  for (const level of ["", ...effortLevels(id)]) {
    const sent = [];
    await pickModel(async (command, payload) => {
      if (command === "providers.set_model_pref") sent.push(payload.priority);
      return view;
    }, id, level);
    assert.equal(sent.length, 1);
    assert.ok(sent[0] >= bound.minimum && sent[0] <= bound.maximum, `${level || "default"}: ${sent[0]}`);
  }
});
