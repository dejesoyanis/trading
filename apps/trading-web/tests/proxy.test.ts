import assert from "node:assert/strict";
import { createServer, type Server } from "node:http";
import { describe, test } from "node:test";
import { handleCandles, handleHealth, handleInstruments, methodNotAllowed } from "../lib/handlers";
import { outcomeToResponse, proxyGet } from "../lib/upstream";

function listen(server: Server): Promise<number> {
  return new Promise((resolve, reject) => {
    server.listen(0, "127.0.0.1", () => {
      const address = server.address();
      if (address !== null && typeof address === "object") {
        resolve(address.port);
        return;
      }
      reject(new Error("missing port"));
    });
  });
}

async function close(server: Server): Promise<void> {
  server.closeAllConnections();
  await new Promise<void>((resolve) => {
    server.close(() => resolve());
  });
}

describe("proxy security", { concurrency: 1 }, () => {
  test("non-loopback origin does not call fetch", async () => {
    let called = false;
    const outcome = await proxyGet({
      origin: "http://example.com:8080",
      pathAndQuery: "/health/live",
      timeoutMs: 200,
      fetchImpl: async () => {
        called = true;
        return new Response("nope");
      },
    });
    assert.equal(called, false);
    assert.equal(outcome.kind, "rejected_origin");
    const response = outcomeToResponse(outcome);
    assert.equal(response.status, 500);
    assert.equal((await response.json()).error, "rejected_origin");
  });

  test("redirects are not followed", async () => {
    let evilHits = 0;
    const evil = createServer((_request, response) => {
      evilHits += 1;
      response.end("secret-body");
    });
    const evilPort = await listen(evil);
    const upstream = createServer((_request, response) => {
      response.writeHead(302, { location: `http://127.0.0.1:${String(evilPort)}/secret` });
      response.end("redirect-body");
    });
    const port = await listen(upstream);
    try {
      const outcome = await proxyGet({
        origin: `http://127.0.0.1:${String(port)}`,
        pathAndQuery: "/health/live",
        timeoutMs: 1_000,
      });
      assert.equal(outcome.kind, "redirect");
      assert.equal(evilHits, 0);
      const body = await outcomeToResponse(outcome).text();
      assert.equal(body.includes("secret-body"), false);
      assert.equal(body.includes("redirect-body"), false);
      assert.equal(body.includes("example.com"), false);
    } finally {
      await close(upstream);
      await close(evil);
    }
  });

  test("timeouts and unreachable upstreams are sanitized", async () => {
    const hung = createServer(() => {
      // Leave the socket open until the proxy aborts it.
    });
    const port = await listen(hung);
    try {
      const outcome = await proxyGet({
        origin: `http://127.0.0.1:${String(port)}`,
        pathAndQuery: "/health/live",
        timeoutMs: 200,
      });
      assert.equal(outcome.kind, "timeout");
      assert.equal(outcomeToResponse(outcome).status, 504);
    } finally {
      await close(hung);
    }
    const down = await proxyGet({
      origin: "http://127.0.0.1:1",
      pathAndQuery: "/health/live",
      timeoutMs: 1_000,
    });
    assert.equal(down.kind, "network");
    assert.equal(outcomeToResponse(down).status, 502);
  });

  test("handlers preserve upstream status and reject traversal and unsupported methods", async () => {
    const upstream = createServer((request, response) => {
      response.writeHead(request.url === "/health/ready" ? 503 : 200, {
        "content-type": "application/json",
        "x-correlation-id": "abcdef01-2345-6789-abcd-ef0123456789",
        "set-cookie": "session=secret",
      });
      response.end(JSON.stringify({ status: request.url === "/health/ready" ? "not_ready" : "ok" }));
    });
    const port = await listen(upstream);
    const previous = process.env.TRADING_API_ORIGIN;
    process.env.TRADING_API_ORIGIN = `http://127.0.0.1:${String(port)}`;
    try {
      const listed = await handleInstruments(
        new Request("http://127.0.0.1:3000/api/proxy/fixtures/instruments?limit=20"),
      );
      assert.equal(listed.status, 200);
      assert.equal((await listed.json()).status, "ok");
      const candles = await handleCandles(
        new Request("http://127.0.0.1:3000/api/proxy/fixtures/instruments/..%2F..%2Fwindows%2Fwin.ini/candles?range=1M"),
        "../windows/win.ini",
      );
      assert.equal(candles.status, 400);
      const method = methodNotAllowed();
      assert.equal(method.status, 405);
      const ready = await handleHealth(new Request("http://127.0.0.1:3000/api/proxy/health/ready"), "/health/ready");
      assert.equal(ready.status, 503);
      assert.equal(ready.headers.get("x-correlation-id"), "abcdef01-2345-6789-abcd-ef0123456789");
      assert.equal(ready.headers.get("set-cookie"), null);
      assert.equal(ready.headers.get("cache-control"), "no-store");
      const text = await ready.text();
      assert.equal(text.includes("secret"), false);
    } finally {
      if (previous === undefined) {
        delete process.env.TRADING_API_ORIGIN;
      } else {
        process.env.TRADING_API_ORIGIN = previous;
      }
      await close(upstream);
    }
  });
});
