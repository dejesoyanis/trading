/** Stable fixture id. Not a filesystem path and not a broker identifier. */
export const FIXTURE_ID_PATTERN = /^fixture-[a-z]{2,16}$/;

/** Wire ranges. Case-sensitive, matching the fixture API. */
export const RANGES = ["1D", "1W", "1M", "3M", "1Y"] as const;

export type RangeId = (typeof RANGES)[number];

/** Exclusive candle anchor: 2026-01-01T00:00:00Z. Matches the Rust generator. */
export const ANCHOR_UNIX_SECONDS = 1_767_225_600;

export const MAX_BARS = 365;

/** Inclusive volume sanity bound. Matches the Rust generator cap. */
export const MAX_VOLUME = 5_000_000;

export const FIXTURE_SOURCE = "SYNTHETIC_FIXTURE";

export const DATA_VERSION = "fixture-v1";

export function isFixtureId(value: unknown): value is string {
  return typeof value === "string" && FIXTURE_ID_PATTERN.test(value);
}

export function isRangeId(value: unknown): value is RangeId {
  return typeof value === "string" && (RANGES as readonly string[]).includes(value);
}

export function intervalForRange(range: RangeId): "1h" | "1d" {
  return range === "1D" ? "1h" : "1d";
}

/** Same-origin proxy path for a candle window. Rejects anything that is not an allowlisted id and range. */
export function candlesProxyPath(id: string, range: string): string | null {
  if (!isFixtureId(id) || !isRangeId(range)) {
    return null;
  }
  return `/api/proxy/fixtures/instruments/${id}/candles?range=${range}`;
}

/** Upstream path the proxy may request for candles. */
export function candlesUpstreamPath(id: string, range: string): string | null {
  if (!isFixtureId(id) || !isRangeId(range)) {
    return null;
  }
  return `/api/v1/fixtures/instruments/${id}/candles?range=${range}`;
}

/** Upstream path the proxy may request for the catalog. */
export function instrumentsUpstreamPath(query: string, limit: number): string | null {
  const trimmed = query.trim();
  if (trimmed.length > 100 || !Number.isInteger(limit) || limit < 1 || limit > 50) {
    return null;
  }
  const params = new URLSearchParams();
  if (trimmed.length > 0) {
    params.set("q", trimmed);
  }
  params.set("limit", String(limit));
  const path = `/api/v1/fixtures/instruments?${params.toString()}`;
  let url: URL;
  try {
    url = new URL(path, "http://127.0.0.1:8080");
  } catch {
    return null;
  }
  if (url.pathname !== "/api/v1/fixtures/instruments") {
    return null;
  }
  return `${url.pathname}${url.search}`;
}
