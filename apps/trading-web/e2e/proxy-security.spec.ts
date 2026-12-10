import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { createServer, type Server } from "node:http";
import { join } from "node:path";
import { test } from "@playwright/test";
import { outcomeToResponse, proxyGet } from "../lib/upstream";
import { repoRoot } from "./processes";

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

test("proxy rejects a non-loopback origin without fetching", async () => {
  let called = false;
  const outcome = await proxyGet({
    origin: "http://1.2.3.4:8080",
    pathAndQuery: "/health/live",
    timeoutMs: 200,
    fetchImpl: async () => {
      called = true;
      return new Response("no");
    },
  });
  assert.equal(called, false);
  assert.equal(outcome.kind, "rejected_origin");
});

test("proxy does not follow an upstream redirect", async () => {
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
    const text = await outcomeToResponse(outcome).text();
    assert.equal(text.includes("secret-body"), false);
  } finally {
    upstream.closeAllConnections();
    evil.closeAllConnections();
    upstream.close();
    evil.close();
  }
});

test("real API rejects orders, fixture writes, and paper or live configuration", async ({ request }) => {
  const orders = await request.get("http://127.0.0.1:8080/orders");
  expectStatus(orders.status(), 404);
  const posted = await request.post("http://127.0.0.1:8080/api/v1/fixtures/instruments");
  expectStatus(posted.status(), 405);
  const ready = await request.get("http://127.0.0.1:8080/health/ready");
  expectStatus(ready.status(), 503);
  const readyText = await ready.text();
  assert.equal(readyText.includes("postgres://"), false);
  assert.equal(readyText.toLowerCase().includes("password"), false);
  const instruments = await request.get("http://127.0.0.1:8080/api/v1/fixtures/instruments?limit=8");
  expectStatus(instruments.status(), 200);
  const instrumentText = await instruments.text();
  assert.equal(instrumentText.includes("postgres://"), false);
  assert.equal(instrumentText.toLowerCase().includes("password"), false);

  const executable = debugApiExecutable();
  assert.equal(existsSync(executable), true, executable);
  for (const mode of ["paper", "live"]) {
    const env: NodeJS.ProcessEnv = { ...process.env };
    env.APP_ENV = mode;
    env.DATABASE_URL = "postgres://trading:trading@127.0.0.1:1/trading";
    env.HTTP_BIND_ADDRESS = "127.0.0.1:18080";
    env.LOG_LEVEL = "error";
    env.LOG_FORMAT = "text";
    const result = spawnSync(executable, [], {
      encoding: "utf8",
      env,
    });
    assert.notEqual(result.status, 0, result.stderr);
    const output = `${result.stdout}${result.stderr}`;
    assert.equal(output.includes("not a trading mode"), true, output);
    assert.equal(output.includes("postgres://"), false, output);
  }
});

function expectStatus(actual: number, expected: number): void {
  assert.equal(actual, expected);
}

function debugApiExecutable(): string {
  const metadata = spawnSync(
    process.platform === "win32" ? "cargo.exe" : "cargo",
    ["metadata", "--format-version", "1", "--no-deps", "--locked", "--offline"],
    { cwd: repoRoot, encoding: "utf8" },
  );
  assert.equal(metadata.status, 0, metadata.stderr);
  const parsed = JSON.parse(metadata.stdout) as { target_directory?: string };
  if (typeof parsed.target_directory !== "string" || parsed.target_directory === "") {
    throw new Error("cargo metadata did not report a target directory");
  }
  return join(parsed.target_directory, "debug", process.platform === "win32" ? "trading-api.exe" : "trading-api");
}
