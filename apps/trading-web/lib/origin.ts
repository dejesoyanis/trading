/**
 * Accepts an HTTP loopback origin with an explicit port and no userinfo, path,
 * query, or fragment. `localhost` is rejected so a hosts-file alias cannot
 * retarget the proxy. The returned value has no trailing path.
 */
const EXPLICIT_LOOPBACK = /^http:\/\/(?:127\.0\.0\.1|\[::1\]):([1-9]\d{0,4})\/?$/;

export function parseLoopbackOrigin(value: string): string | null {
  const match = EXPLICIT_LOOPBACK.exec(value);
  if (match === null) {
    return null;
  }
  const port = Number(match[1]);
  if (!Number.isInteger(port) || port < 1 || port > 65_535) {
    return null;
  }
  let url: URL;
  try {
    url = new URL(value);
  } catch {
    return null;
  }
  const ipv6 = value.startsWith("http://[::1]:");
  if (url.protocol !== "http:" || url.username !== "" || url.password !== "") {
    return null;
  }
  if (url.search !== "" || url.hash !== "" || url.pathname !== "/") {
    return null;
  }
  const hostnameOk = ipv6 ? url.hostname === "[::1]" || url.hostname === "::1" : url.hostname === "127.0.0.1";
  if (!hostnameOk || url.port !== String(port)) {
    return null;
  }
  const host = ipv6 ? "[::1]" : "127.0.0.1";
  const normalized = `http://${host}:${String(port)}`;
  if (new URL(normalized).origin !== url.origin) {
    return null;
  }
  return normalized;
}
