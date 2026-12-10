import { candlesUpstreamPath, instrumentsUpstreamPath, isFixtureId, isRangeId } from "./ids";
import { outcomeToResponse, proxyGet, type ProxyOutcome } from "./upstream";

const TIMEOUT_MS = 2_500;

export function methodNotAllowed(): Response {
  return outcomeToResponse({ kind: "method_not_allowed" });
}

export function configuredOrigin(): string {
  const value = process.env.TRADING_API_ORIGIN;
  return value === undefined || value.trim() === "" ? "http://127.0.0.1:8080" : value;
}

export async function handleInstruments(request: Request): Promise<Response> {
  const selection = selectInstrumentQuery(new URL(request.url));
  if (selection === null) {
    return invalid("invalid instrument query");
  }
  const path = instrumentsUpstreamPath(selection.query, selection.limit);
  if (path === null) {
    return invalid("invalid instrument query");
  }
  return proxyPath(path);
}

export async function handleCandles(request: Request, id: string): Promise<Response> {
  if (!isFixtureId(id) || id.includes("..") || id.includes("/") || id.includes("\\")) {
    return invalid("invalid instrument id");
  }
  const url = new URL(request.url);
  if (!onlyKeys(url, new Set(["range"]))) {
    return invalid("invalid range");
  }
  const rangeValues = url.searchParams.getAll("range");
  const range = rangeValues.length === 1 ? rangeValues[0] : undefined;
  if (range === undefined || !isRangeId(range)) {
    return invalid("invalid range");
  }
  const path = candlesUpstreamPath(id, range);
  if (path === null) {
    return invalid("invalid range");
  }
  return proxyPath(path);
}

export async function handleHealth(request: Request, path: "/health/live" | "/health/ready"): Promise<Response> {
  const url = new URL(request.url);
  if (url.search !== "") {
    return invalid("invalid health query");
  }
  return proxyPath(path);
}

async function proxyPath(path: string): Promise<Response> {
  const outcome = await proxyGet({
    origin: configuredOrigin(),
    pathAndQuery: path,
    timeoutMs: TIMEOUT_MS,
  });
  return outcomeToResponse(outcome);
}

function invalid(detail: string): Response {
  const outcome: ProxyOutcome = { kind: "invalid_parameter", detail };
  return outcomeToResponse(outcome);
}

function selectInstrumentQuery(url: URL): { query: string; limit: number } | null {
  if (!onlyKeys(url, new Set(["q", "limit"]))) {
    return null;
  }
  const queries = url.searchParams.getAll("q");
  const limits = url.searchParams.getAll("limit");
  if (queries.length > 1 || limits.length > 1) {
    return null;
  }
  const query = queries[0] ?? "";
  if (query.length > 100) {
    return null;
  }
  const limitText = limits[0];
  if (limitText === undefined) {
    return { query: query.trim(), limit: 20 };
  }
  if (!/^[1-9][0-9]?$/.test(limitText)) {
    return null;
  }
  const limit = Number(limitText);
  if (!Number.isInteger(limit) || limit < 1 || limit > 50) {
    return null;
  }
  return { query: query.trim(), limit };
}

function onlyKeys(url: URL, allowed: ReadonlySet<string>): boolean {
  for (const key of url.searchParams.keys()) {
    if (!allowed.has(key)) {
      return false;
    }
  }
  return true;
}
