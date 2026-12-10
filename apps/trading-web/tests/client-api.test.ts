import assert from "node:assert/strict";
import test from "node:test";
import { loadCandleSeries, loadHealth } from "../lib/client-api";
import { ANCHOR_UNIX_SECONDS } from "../lib/ids";

const payload = {
  source: "SYNTHETIC_FIXTURE",
  synthetic: true,
  data_version: "fixture-v1",
  instrument_id: "fixture-aapl",
  currency: "USD",
  range: "1M",
  interval: "1d",
  candles: [
    {
      time: ANCHOR_UNIX_SECONDS + 86_400,
      open: "10.00",
      high: "11.00",
      low: "9.50",
      close: "10.25",
      volume: 4,
    },
  ],
};

test("candle load uses the response and does not invent a series", async () => {
  const seen: string[] = [];
  const result = await loadCandleSeries({
    instrumentId: "fixture-aapl",
    range: "1M",
    fetchImpl: async (input) => {
      seen.push(String(input));
      return new Response(JSON.stringify(payload), { status: 200, headers: { "content-type": "application/json" } });
    },
  });
  assert.deepEqual(seen, ["/api/proxy/fixtures/instruments/fixture-aapl/candles?range=1M"]);
  assert.equal(result.kind, "ready");
  if (result.kind !== "ready") {
    return;
  }
  assert.equal(result.series.candles[0]?.close, "10.25");
  assert.equal("bars" in result, true);
});

test("failed candle loads have no bars", async () => {
  const offline = await loadCandleSeries({
    instrumentId: "fixture-aapl",
    range: "1M",
    fetchImpl: async () => {
      throw new Error("down");
    },
  });
  assert.equal(offline.kind, "offline");
  assert.equal("bars" in offline, false);

  const invalid = await loadCandleSeries({
    instrumentId: "fixture-aapl",
    range: "1M",
    fetchImpl: async () => new Response(JSON.stringify({ source: "SYNTHETIC_FIXTURE" }), { status: 200 }),
  });
  assert.equal(invalid.kind, "invalid");
  assert.equal("bars" in invalid, false);

  const timedOut = await loadCandleSeries({
    instrumentId: "fixture-aapl",
    range: "1M",
    fetchImpl: async () => new Response("{}", { status: 504 }),
  });
  assert.equal(timedOut.kind, "timeout");
});

test("database readiness is independent of liveness", async () => {
  const seen: string[] = [];
  const health = await loadHealth({
    fetchImpl: async (input) => {
      const url = String(input);
      seen.push(url);
      if (url.endsWith("/health/live")) {
        return new Response(JSON.stringify({ status: "ok" }), { status: 200 });
      }
      return new Response(JSON.stringify({ status: "not_ready" }), { status: 503 });
    },
  });
  assert.deepEqual(health, { liveness: "ok", database: "unavailable" });
  assert.equal(seen.every((url) => url.startsWith("/api/proxy/health/")), true);
  assert.equal(seen.some((url) => url.includes("example.com")), false);
});
