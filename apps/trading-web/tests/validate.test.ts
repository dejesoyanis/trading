import assert from "node:assert/strict";
import test from "node:test";
import { ANCHOR_UNIX_SECONDS } from "../lib/ids";
import { parseCandleSeries, parseInstrumentList, visualizationBars } from "../lib/validate";

function candle(day: number, close = "10.50") {
  return {
    time: ANCHOR_UNIX_SECONDS + day * 86_400,
    open: "10.00",
    high: "11.00",
    low: "9.50",
    close,
    volume: 15,
  };
}

function series(candles: unknown[], overrides: Record<string, unknown> = {}) {
  return {
    source: "SYNTHETIC_FIXTURE",
    synthetic: true,
    data_version: "fixture-v1",
    instrument_id: "fixture-aapl",
    currency: "USD",
    range: "1M",
    interval: "1d",
    candles,
    ...overrides,
  };
}

const expected = { instrumentId: "fixture-aapl", range: "1M" as const };

test("a valid series keeps decimal strings and finite chart numbers", () => {
  const payload = series([candle(1, "10.00"), candle(2, "11.00")]);
  const parsed = parseCandleSeries(payload, expected);
  assert.equal(parsed.ok, true);
  if (!parsed.ok) {
    return;
  }
  assert.equal(parsed.series.candles[1]?.close, "11.00");
  const bars = visualizationBars(parsed.series.candles);
  assert.equal(bars?.[1]?.close, 11);
  assert.equal(Number.isFinite(bars?.[0]?.open), true);
});

test("invalid shapes and broken ohlc are rejected", () => {
  assert.equal(parseCandleSeries(series([candle(1)], { synthetic: false }), expected).ok, false);
  assert.equal(parseCandleSeries(series([candle(1)], { source: "EXCHANGE" }), expected).ok, false);
  assert.equal(parseCandleSeries(series([candle(1)], { instrument_id: "fixture-msft" }), expected).ok, false);
  assert.deepEqual(parseCandleSeries(series([]), expected), { ok: false, reason: "empty" });
  const inverted = candle(1);
  inverted.low = "12.00";
  assert.equal(parseCandleSeries(series([inverted]), expected).ok, false);
  assert.equal(parseCandleSeries(series([candle(2), candle(1)]), expected).ok, false);
  assert.equal(parseCandleSeries(series([candle(1), candle(1)]), expected).ok, false);
  const anchored = candle(1);
  anchored.time = ANCHOR_UNIX_SECONDS;
  assert.equal(parseCandleSeries(series([anchored]), expected).ok, false);
  const badVolume = candle(1);
  badVolume.volume = -1;
  assert.equal(parseCandleSeries(series([badVolume]), expected).ok, false);
  const fractional = candle(1);
  fractional.volume = 1.5;
  assert.equal(parseCandleSeries(series([fractional]), expected).ok, false);
  assert.equal(parseCandleSeries(series([candle(1)], { interval: "1h" }), expected).ok, false);
  assert.equal(parseCandleSeries(series(Array.from({ length: 366 }, (_, index) => candle(index + 1))), expected).ok, false);
});

test("catalog items require the fixture source", () => {
  const items = parseInstrumentList({
    source: "SYNTHETIC_FIXTURE",
    synthetic: true,
    data_version: "fixture-v1",
    items: [
      {
        id: "fixture-aapl",
        symbol: "AAPL",
        name: "Apple Inc.",
        currency: "USD",
        kind: "stock",
        source: "SYNTHETIC_FIXTURE",
      },
    ],
  });
  assert.equal(items?.[0]?.symbol, "AAPL");
  assert.equal(
    parseInstrumentList({
      source: "SYNTHETIC_FIXTURE",
      synthetic: true,
      data_version: "fixture-v1",
      items: [{ id: "../etc/passwd", symbol: "AAPL", name: "Apple Inc.", currency: "USD", kind: "stock", source: "SYNTHETIC_FIXTURE" }],
    }),
    null,
  );
});
