import { mkdirSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { portOpen, readPids, startApi, stopProcessTree, waitForHttp, writePids } from "./processes";

const RANGES = [
  ["1D", 24],
  ["1W", 7],
  ["1M", 30],
  ["3M", 90],
  ["1Y", 365],
] as const;

test.beforeEach(async ({ page }) => {
  const external: string[] = [];
  const consoleErrors: string[] = [];
  const pageErrors: string[] = [];
  page.on("request", (request) => {
    const url = new URL(request.url());
    if (url.hostname !== "127.0.0.1") {
      external.push(request.url());
    }
  });
  page.on("console", (message) => {
    if (message.type() === "error") {
      consoleErrors.push(message.text());
    }
  });
  page.on("pageerror", (error) => {
    pageErrors.push(error.message);
  });
  await page.goto("/");
  await expect(page.getByText("SYNTHETIC DATA — NOT REAL MARKET PRICES")).toBeVisible();
  await expect(page.getByTestId("trading-disabled")).toHaveText("Trading disabled");
  const notes = page as unknown as { external: string[]; consoleErrors: string[]; pageErrors: string[] };
  notes.external = external;
  notes.consoleErrors = consoleErrors;
  notes.pageErrors = pageErrors;
});

test("searches, edits the watchlist, switches every range, and reloads", async ({ page }) => {
  const notes = page as unknown as { external: string[]; consoleErrors: string[]; pageErrors: string[] };
  const summary = page.getByTestId("candle-summary");
  await expect(page.getByTestId("database-readiness")).toContainText("unavailable");
  await expect(page.getByTestId("liveness")).toContainText("ok");
  const ready = await page.request.get("http://127.0.0.1:8080/health/ready");
  expect(ready.status()).toBe(503);
  expect(await ready.text()).not.toMatch(/postgres:\/\//i);

  for (const [range, count] of RANGES) {
    await page.getByRole("button", { name: range, exact: true }).click();
    await expectSeries(page, "fixture-aapl", range, count);
  }
  await expect(summary).toContainText("selected-interval change");
  await expect(summary).toContainText("Not a real daily return");
  const box = await largestCanvasBox(page);
  expect(box.width).toBeGreaterThan(50);
  expect(box.height).toBeGreaterThan(50);

  await page.getByLabel("Search synthetic catalog").fill("Amazon");
  await expect(page.getByRole("button", { name: "Add AMZN" })).toBeVisible();
  await page.getByLabel("Search synthetic catalog").fill("zzzz-not-a-fixture");
  await expect(page.getByText("No synthetic instruments match this search.")).toBeVisible();
  await page.getByLabel("Search synthetic catalog").fill("amzn");
  await page.getByRole("button", { name: "Add AMZN" }).click();
  await page.getByRole("button", { name: "Remove MSFT" }).click();
  await page.getByRole("button", { name: "Select AMZN" }).click();
  await expect(page.getByRole("heading", { name: "Amazon.com Inc." })).toBeVisible();
  await expect(page.getByRole("button", { name: "Select MSFT" })).toHaveCount(0);
  await expect(page.getByRole("button", { name: /buy|sell/i })).toHaveCount(0);

  await page.reload();
  await expect(page.getByRole("button", { name: "Select AMZN" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Select MSFT" })).toHaveCount(0);
  await expect(page.getByTestId("candle-summary")).toContainText("1Y");
  mkdirSync("test-results/screenshots", { recursive: true });
  await page.screenshot({ path: "test-results/screenshots/desktop.png", fullPage: true });
  expect(notes.external).toEqual([]);
  expect(notes.pageErrors).toEqual([]);
  const unexpectedConsole = notes.consoleErrors.filter(
    (message) => message !== "Failed to load resource: the server responded with a status of 503 (Service Unavailable)",
  );
  expect(unexpectedConsole).toEqual([]);

  const rejected = await page.request.get("/api/proxy/fixtures/instruments/..%2F..%2Fwindows%2Fwin.ini/candles?range=1M");
  expect(rejected.status()).toBeGreaterThanOrEqual(400);
  expect(rejected.status()).toBeLessThan(500);
  const method = await page.request.post("/api/proxy/fixtures/instruments");
  expect(method.status()).toBe(405);
});

test("mobile layout stays within 375 pixels", async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 812 });
  await page.goto("/");
  await expect(page.getByTestId("candle-summary")).toBeVisible();
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth + 1);
  expect(overflow).toBe(false);
  mkdirSync("test-results/screenshots", { recursive: true });
  await page.screenshot({ path: "test-results/screenshots/mobile.png", fullPage: true });
});

test("backend failure can be retried", async ({ page }) => {
  await expect(page.getByTestId("candle-summary")).toBeVisible();
  const pids = readPids();
  stopProcessTree(pids.apiPid);
  await expect.poll(async () => portOpen(8080), { timeout: 15_000 }).toBe(false);
  await page.getByRole("button", { name: "1W", exact: true }).click();
  await expect(page.locator("p.alert")).toContainText("No prices were substituted");
  mkdirSync("test-results/screenshots", { recursive: true });
  await page.screenshot({ path: "test-results/screenshots/backend-offline.png", fullPage: true });
  const api = startApi();
  if (api.pid === undefined) {
    throw new Error("restarted API did not report a pid");
  }
  writePids({ apiPid: api.pid, webPid: pids.webPid });
  await waitForHttp("http://127.0.0.1:8080/health/live", 60_000);
  await page.getByRole("button", { name: "Retry" }).click();
  await expect(page.getByTestId("candle-summary")).toContainText("7 synthetic bars");
});

test("empty watchlist clears the selection", async ({ page }) => {
  for (const symbol of ["AAPL", "MSFT", "NVDA", "SPY"]) {
    await page.getByRole("button", { name: `Remove ${symbol}` }).click();
  }
  await expect(page.getByText("The watchlist is empty.")).toBeVisible();
  await expect(page.getByText("No instrument selected. Add a synthetic instrument from the catalog.")).toBeVisible();
});

test("induced delay: loading is shown and a slower response does not replace the later range", async ({ page }) => {
  await expect(page.getByTestId("candle-summary")).toContainText("30 synthetic bars");
  let releaseWeek: () => void = () => undefined;
  const weekHeld = new Promise<void>((resolve) => {
    releaseWeek = resolve;
  });
  await page.route(/\/api\/proxy\/fixtures\/instruments\/fixture-aapl\/candles\?range=1W$/, async (route) => {
    await weekHeld;
    await route.continue();
  });
  const weekRequested = page.waitForRequest(/\/candles\?range=1W$/);
  await page.getByRole("button", { name: "1W", exact: true }).click();
  await expect(page.getByText("Loading synthetic bars.")).toBeVisible();
  await weekRequested;
  await page.getByRole("button", { name: "1Y", exact: true }).click();
  await expect(page.getByTestId("candle-summary")).toContainText("365 synthetic bars");
  releaseWeek();
  await expect(page.getByTestId("candle-summary")).toContainText("365 synthetic bars");
  await expect(page.getByTestId("candle-summary")).not.toContainText("7 synthetic bars");
});

async function expectSeries(page: Page, id: string, range: string, count: number): Promise<void> {
  const summary = page.getByTestId("candle-summary");
  await expect(summary).toContainText(`${String(count)} synthetic bars`);
  const response = await fetch(`http://127.0.0.1:8080/api/v1/fixtures/instruments/${id}/candles?range=${range}`);
  const body = (await response.json()) as { candles: { time: number; close: string }[] };
  expect(body.candles).toHaveLength(count);
  const last = body.candles.at(-1);
  if (last === undefined) {
    throw new Error("missing last candle");
  }
  await expect(summary).toContainText(last.close);
  const raw = await page.getByTestId("chart").getAttribute("data-series");
  const series = JSON.parse(raw ?? "[]") as [number, number][];
  expect(series).toHaveLength(body.candles.length);
  for (let index = 0; index < body.candles.length; index += 1) {
    const candle = body.candles[index];
    const point = series[index];
    if (candle === undefined || point === undefined) {
      throw new Error(`missing candle ${String(index)}`);
    }
    expect(point[0]).toBe(candle.time);
    expect(Math.round(point[1] * 100)).toBe(Math.round(Number(candle.close) * 100));
  }
}

async function largestCanvasBox(page: Page): Promise<{ width: number; height: number }> {
  const boxes = await page.getByTestId("chart").locator("canvas").evaluateAll((nodes) =>
    nodes.map((node) => ({
      width: node instanceof HTMLElement ? node.clientWidth : 0,
      height: node instanceof HTMLElement ? node.clientHeight : 0,
    })),
  );
  return boxes.reduce((largest, box) => (box.width * box.height > largest.width * largest.height ? box : largest), {
    width: 0,
    height: 0,
  });
}
