import assert from "node:assert/strict";
import test from "node:test";
import { candleSummary, formatSelectedIntervalChange } from "../lib/format";

test("selected-interval change uses the last two closes", () => {
  assert.equal(formatSelectedIntervalChange(["100.00", "101.00"]), "+1.00%");
  assert.equal(formatSelectedIntervalChange(["100.00", "99.50"]), "-0.50%");
  assert.equal(formatSelectedIntervalChange(["100.00", "100.00"]), "0.00%");
  assert.equal(formatSelectedIntervalChange(["10.00"]), "—");
  assert.equal(formatSelectedIntervalChange([]), "—");
  assert.equal(formatSelectedIntervalChange(["nope", "10.00"]), "—");
});

test("summary quotes the response close and does not call it a daily return", () => {
  const text = candleSummary({
    symbol: "AAPL",
    range: "1M",
    interval: "1d",
    candles: [{ close: "10.00" }, { close: "11.00" }],
  });
  assert.match(text, /AAPL 1M \(1d\): 2 synthetic bars, last close 11\.00/);
  assert.match(text, /selected-interval change \+10\.00%/);
  assert.match(text, /Not a real daily return/);
});
