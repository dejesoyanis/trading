import { candlesProxyPath, isFixtureId, isRangeId, type RangeId } from "./ids";
import { parseCandleSeries, parseInstrumentList, visualizationBars, type CandleSeries, type CatalogEntry, type ChartBar } from "./validate";

export type CandleLoad =
  | { kind: "ready"; series: CandleSeries; bars: ChartBar[] }
  | { kind: "empty" }
  | { kind: "invalid" }
  | { kind: "timeout" }
  | { kind: "offline" }
  | { kind: "http"; status: number };

export type HealthView = {
  liveness: "ok" | "offline";
  database: "ready" | "unavailable" | "offline";
};

export function isAbortError(error: unknown): boolean {
  return error instanceof Error && error.name === "AbortError";
}

export async function loadCandleSeries(options: {
  instrumentId: string;
  range: RangeId;
  signal?: AbortSignal;
  fetchImpl?: typeof fetch;
}): Promise<CandleLoad> {
  const path = candlesProxyPath(options.instrumentId, options.range);
  if (path === null || !isFixtureId(options.instrumentId) || !isRangeId(options.range)) {
    return { kind: "invalid" };
  }
  const response = await readProxy(path, options.signal, options.fetchImpl);
  if (response.kind !== "ok") {
    return response.kind === "timeout" ? { kind: "timeout" } : { kind: "offline" };
  }
  if (response.status === 504) {
    return { kind: "timeout" };
  }
  if (response.status === 502 || response.status === 500) {
    return { kind: "offline" };
  }
  if (!response.ok) {
    return { kind: "http", status: response.status };
  }
  const parsed = parseCandleSeries(response.json, {
    instrumentId: options.instrumentId,
    range: options.range,
  });
  if (!parsed.ok) {
    return parsed.reason === "empty" ? { kind: "empty" } : { kind: "invalid" };
  }
  const bars = visualizationBars(parsed.series.candles);
  if (bars === null) {
    return { kind: "invalid" };
  }
  return { kind: "ready", series: parsed.series, bars };
}

export async function loadInstrumentList(options: {
  query: string;
  limit: number;
  signal?: AbortSignal;
  fetchImpl?: typeof fetch;
}): Promise<{ kind: "ready"; items: CatalogEntry[] } | { kind: "invalid" } | { kind: "offline" }> {
  const trimmed = options.query.trim();
  if (trimmed.length > 100 || !Number.isInteger(options.limit) || options.limit < 1 || options.limit > 50) {
    return { kind: "invalid" };
  }
  const params = new URLSearchParams();
  if (trimmed.length > 0) {
    params.set("q", trimmed);
  }
  params.set("limit", String(options.limit));
  const response = await readProxy(
    `/api/proxy/fixtures/instruments?${params.toString()}`,
    options.signal,
    options.fetchImpl,
  );
  if (response.kind !== "ok" || !response.ok) {
    return { kind: "offline" };
  }
  const items = parseInstrumentList(response.json);
  return items === null ? { kind: "invalid" } : { kind: "ready", items };
}

export async function loadHealth(options: {
  signal?: AbortSignal;
  fetchImpl?: typeof fetch;
}): Promise<HealthView> {
  const [live, ready] = await Promise.all([
    readProxy("/api/proxy/health/live", options.signal, options.fetchImpl),
    readProxy("/api/proxy/health/ready", options.signal, options.fetchImpl),
  ]);
  return {
    liveness: live.kind === "ok" && live.status === 200 ? "ok" : "offline",
    database: databaseState(ready),
  };
}

function databaseState(ready: ProxyRead): HealthView["database"] {
  if (ready.kind !== "ok") {
    return "offline";
  }
  if (ready.status === 503) {
    return "unavailable";
  }
  if (ready.status === 200 && isRecord(ready.json) && ready.json.status === "ready") {
    return "ready";
  }
  if (ready.status === 200 && isRecord(ready.json) && ready.json.status === "not_ready") {
    return "unavailable";
  }
  return "offline";
}

type ProxyRead =
  | { kind: "ok"; status: number; ok: boolean; json: unknown }
  | { kind: "timeout" }
  | { kind: "offline" };

async function readProxy(path: string, signal: AbortSignal | undefined, fetchImpl: typeof fetch | undefined): Promise<ProxyRead> {
  if (!path.startsWith("/api/proxy/") || path.startsWith("//") || path.includes("\\")) {
    return { kind: "offline" };
  }
  try {
    const response = await (fetchImpl ?? fetch)(path, {
      method: "GET",
      cache: "no-store",
      signal,
      headers: { accept: "application/json" },
    });
    if (response.status === 504) {
      return { kind: "timeout" };
    }
    const text = await response.text();
    let json: unknown = null;
    if (text.trim() !== "") {
      try {
        json = JSON.parse(text) as unknown;
      } catch {
        json = null;
      }
    }
    return { kind: "ok", status: response.status, ok: response.ok, json };
  } catch (error) {
    if (isAbortError(error)) {
      throw error;
    }
    return { kind: "offline" };
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}
