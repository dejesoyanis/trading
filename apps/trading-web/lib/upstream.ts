import { isFixtureId, isRangeId } from "./ids";
import { parseLoopbackOrigin } from "./origin";

const MAX_BODY_BYTES = 1_048_576;

const CORRELATION_ID = /^[0-9a-fA-F-]{8,80}$/;

export type ProxyOutcome =
  | {
      kind: "upstream";
      status: number;
      contentType: string;
      correlationId: string | null;
      body: Uint8Array;
    }
  | { kind: "rejected_origin" }
  | { kind: "redirect" }
  | { kind: "timeout" }
  | { kind: "network" }
  | { kind: "too_large" }
  | { kind: "invalid_parameter"; detail: string }
  | { kind: "method_not_allowed" };

const ALLOWED_EXACT_PATHS = new Set([
  "/health/live",
  "/health/ready",
  "/api/v1/fixtures/instruments",
]);

/** Resolves a loopback upstream URL or returns null. Client input cannot choose the origin. */
export function resolveUpstream(origin: string, pathAndQuery: string): string | null {
  const base = parseLoopbackOrigin(origin);
  if (base === null) {
    return null;
  }
  if (
    !pathAndQuery.startsWith("/") ||
    pathAndQuery.startsWith("//") ||
    pathAndQuery.includes("\\") ||
    pathAndQuery.includes("#")
  ) {
    return null;
  }
  let url: URL;
  try {
    url = new URL(pathAndQuery, `${base}/`);
  } catch {
    return null;
  }
  if (url.origin !== new URL(base).origin) {
    return null;
  }
  if (url.username !== "" || url.password !== "" || url.hash !== "") {
    return null;
  }
  if (!isAllowedUpstream(url)) {
    return null;
  }
  return url.href;
}

function isAllowedUpstream(url: URL): boolean {
  if (ALLOWED_EXACT_PATHS.has(url.pathname)) {
    if (url.pathname === "/api/v1/fixtures/instruments") {
      return allowedKeys(url, new Set(["q", "limit"]));
    }
    return url.search === "";
  }
  const prefix = "/api/v1/fixtures/instruments/";
  const suffix = "/candles";
  if (!url.pathname.startsWith(prefix) || !url.pathname.endsWith(suffix)) {
    return false;
  }
  const id = url.pathname.slice(prefix.length, url.pathname.length - suffix.length);
  if (!isFixtureId(id) || !allowedKeys(url, new Set(["range"]))) {
    return false;
  }
  return isRangeId(url.searchParams.get("range"));
}

function allowedKeys(url: URL, allowed: ReadonlySet<string>): boolean {
  for (const key of url.searchParams.keys()) {
    if (!allowed.has(key)) {
      return false;
    }
  }
  return true;
}

export async function proxyGet(options: {
  origin: string;
  pathAndQuery: string;
  timeoutMs: number;
  fetchImpl?: typeof fetch;
  signal?: AbortSignal;
}): Promise<ProxyOutcome> {
  const target = resolveUpstream(options.origin, options.pathAndQuery);
  if (target === null) {
    return parseLoopbackOrigin(options.origin) === null
      ? { kind: "rejected_origin" }
      : { kind: "invalid_parameter", detail: "upstream path rejected" };
  }
  const fetchImpl = options.fetchImpl ?? fetch;
  const timeout = AbortSignal.timeout(options.timeoutMs);
  const signal =
    options.signal === undefined ? timeout : AbortSignal.any([options.signal, timeout]);
  let response: Response;
  try {
    response = await fetchImpl(target, {
      method: "GET",
      redirect: "manual",
      cache: "no-store",
      headers: { accept: "application/json" },
      signal,
    });
  } catch (error) {
    if (isTimeout(error)) {
      return { kind: "timeout" };
    }
    return { kind: "network" };
  }
  if (response.type === "opaqueredirect" || (response.status >= 300 && response.status < 400) || response.status === 0) {
    await response.body?.cancel();
    return { kind: "redirect" };
  }
  const declared = response.headers.get("content-length");
  if (declared !== null && Number(declared) > MAX_BODY_BYTES) {
    await response.body?.cancel();
    return { kind: "too_large" };
  }
  const body = await readLimited(response);
  if (body === null) {
    return { kind: "too_large" };
  }
  return {
    kind: "upstream",
    status: response.status,
    contentType: jsonContentType(response.headers.get("content-type")),
    correlationId: safeCorrelationId(response.headers.get("x-correlation-id")),
    body,
  };
}

export function outcomeToResponse(outcome: ProxyOutcome): Response {
  const headers = new Headers({
    "cache-control": "no-store",
    "content-type": "application/json",
  });
  if (outcome.kind === "upstream") {
    if (outcome.correlationId !== null) {
      headers.set("x-correlation-id", outcome.correlationId);
    }
    headers.set("content-type", outcome.contentType);
    const copy = new ArrayBuffer(outcome.body.byteLength);
    new Uint8Array(copy).set(outcome.body);
    return new Response(copy, { status: outcome.status, headers });
  }
  const status = statusFor(outcome.kind);
  const error =
    outcome.kind === "invalid_parameter"
      ? { error: "invalid_parameter", detail: outcome.detail }
      : { error: outcome.kind };
  return new Response(JSON.stringify(error), { status, headers });
}

function statusFor(kind: Exclude<ProxyOutcome["kind"], "upstream">): number {
  switch (kind) {
    case "rejected_origin":
      return 500;
    case "redirect":
    case "network":
    case "too_large":
      return 502;
    case "timeout":
      return 504;
    case "invalid_parameter":
      return 400;
    case "method_not_allowed":
      return 405;
    default: {
      const unreachable: never = kind;
      return unreachable;
    }
  }
}

function jsonContentType(value: string | null): string {
  if (value !== null && /^application\/json(?:\s*;\s*charset=utf-8)?$/i.test(value.trim())) {
    return "application/json";
  }
  return "application/octet-stream";
}

function safeCorrelationId(value: string | null): string | null {
  if (value === null || !CORRELATION_ID.test(value)) {
    return null;
  }
  return value;
}

async function readLimited(response: Response): Promise<Uint8Array | null> {
  const reader = response.body?.getReader();
  if (reader === undefined) {
    const buffered = new Uint8Array(await response.arrayBuffer());
    return buffered.byteLength > MAX_BODY_BYTES ? null : buffered;
  }
  const chunks: Uint8Array[] = [];
  let total = 0;
  for (;;) {
    const step = await reader.read();
    if (step.done) {
      break;
    }
    total += step.value.byteLength;
    if (total > MAX_BODY_BYTES) {
      await reader.cancel();
      return null;
    }
    chunks.push(step.value);
  }
  const body = new Uint8Array(total);
  let offset = 0;
  for (const chunk of chunks) {
    body.set(chunk, offset);
    offset += chunk.byteLength;
  }
  return body;
}

function isTimeout(error: unknown): boolean {
  return error instanceof Error && (error.name === "TimeoutError" || error.name === "AbortError");
}
