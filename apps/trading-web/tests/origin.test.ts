import assert from "node:assert/strict";
import test from "node:test";
import { parseLoopbackOrigin } from "../lib/origin";
import { resolveUpstream } from "../lib/upstream";

test("accepts explicit loopback http origins", () => {
  assert.equal(parseLoopbackOrigin("http://127.0.0.1:8080"), "http://127.0.0.1:8080");
  assert.equal(parseLoopbackOrigin("http://127.0.0.1:8080/"), "http://127.0.0.1:8080");
  assert.equal(parseLoopbackOrigin("http://[::1]:8080"), "http://[::1]:8080");
});

test("rejects non-loopback origins and origin tricks", () => {
  const rejected = [
    "https://127.0.0.1:8080",
    "http://localhost:8080",
    "http://127.0.0.1:8080/api",
    "http://127.0.0.1:8080?x=1",
    "http://127.0.0.1:8080#x",
    "http://user:pass@127.0.0.1:8080",
    "http://8.8.8.8:8080",
    "http://example.com:8080",
    "http://127.0.0.1",
    "http://0.0.0.0:8080",
    "http://[::]:8080",
    "file:///etc/passwd",
    "http://2130706433:8080",
    " http://127.0.0.1:8080",
    "",
  ];
  for (const value of rejected) {
    assert.equal(parseLoopbackOrigin(value), null, value);
  }
});

test("upstream resolution stays on the allowlisted paths", () => {
  const origin = "http://127.0.0.1:8080";
  assert.equal(
    resolveUpstream(origin, "/api/v1/fixtures/instruments/fixture-aapl/candles?range=1M"),
    "http://127.0.0.1:8080/api/v1/fixtures/instruments/fixture-aapl/candles?range=1M",
  );
  assert.equal(resolveUpstream(origin, "/health/live"), "http://127.0.0.1:8080/health/live");
  assert.equal(resolveUpstream("http://example.com:8080", "/health/live"), null);
  assert.equal(resolveUpstream(origin, "//example.com/health/live"), null);
  assert.equal(resolveUpstream(origin, "/etc/passwd"), null);
  assert.equal(resolveUpstream(origin, "/api/v1/fixtures/instruments/../health/live"), null);
  assert.equal(
    resolveUpstream(origin, "/api/v1/fixtures/instruments/fixture-aapl/candles?range=1M&next=http://example.com"),
    null,
  );
});
