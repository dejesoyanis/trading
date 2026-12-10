import assert from "node:assert/strict";
import test from "node:test";
import { createRequestGate } from "../lib/request-gate";

test("a newer request makes the previous id stale", () => {
  const gate = createRequestGate();
  const first = gate.next();
  const second = gate.next();
  assert.equal(first, 1);
  assert.equal(second, 2);
  assert.equal(gate.isCurrent(first), false);
  assert.equal(gate.isCurrent(second), true);
  assert.equal(gate.isCurrent(0), false);
});
