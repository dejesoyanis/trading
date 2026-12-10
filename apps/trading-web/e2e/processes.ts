import { type ChildProcess, spawn, spawnSync } from "node:child_process";
import { mkdirSync, openSync, readFileSync, writeFileSync } from "node:fs";
import net from "node:net";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const webRoot = join(dirname(fileURLToPath(import.meta.url)), "..");
export const repoRoot = join(webRoot, "..", "..");
export const pidPath = join(webRoot, "test-results", "pids.json");

export type Pids = { apiPid: number; webPid: number };

export function readPids(): Pids {
  return JSON.parse(readFileSync(pidPath, "utf8")) as Pids;
}

export function writePids(pids: Pids): void {
  mkdirSync(dirname(pidPath), { recursive: true });
  writeFileSync(pidPath, JSON.stringify(pids));
}

export async function portOpen(port: number): Promise<boolean> {
  return new Promise((resolve) => {
    const socket = net.connect({ host: "127.0.0.1", port });
    const finish = (open: boolean) => {
      socket.removeAllListeners();
      socket.destroy();
      resolve(open);
    };
    socket.once("connect", () => finish(true));
    socket.once("error", () => finish(false));
  });
}

export function stopProcessTree(pid: number | undefined): void {
  if (pid === undefined || pid <= 0) {
    return;
  }
  if (process.platform === "win32") {
    spawnSync("taskkill", ["/PID", String(pid), "/T", "/F"], { stdio: "ignore" });
    return;
  }
  try {
    process.kill(pid, "SIGTERM");
  } catch {
    // The process has already exited.
  }
}

export function startApi(): ChildProcess {
  mkdirSync(join(webRoot, "test-results"), { recursive: true });
  const logFd = openSync(join(webRoot, "test-results", "api.log"), "a");
  const command = process.platform === "win32" ? "cargo.exe" : "cargo";
  const env = childEnv();
  env.APP_ENV = "test";
  env.HTTP_BIND_ADDRESS = "127.0.0.1:8080";
  env.DATABASE_URL = "postgres://trading:trading@127.0.0.1:1/trading";
  env.LOG_LEVEL = "error";
  env.LOG_FORMAT = "text";
  return spawn(command, ["run", "-p", "trading-api", "--locked", "--offline", "--bin", "trading-api"], {
    cwd: repoRoot,
    env,
    stdio: ["ignore", logFd, logFd],
    windowsHide: true,
  });
}

export function startWeb(): ChildProcess {
  mkdirSync(join(webRoot, "test-results"), { recursive: true });
  const logFd = openSync(join(webRoot, "test-results", "web.log"), "a");
  const env = childEnv();
  env.NEXT_TELEMETRY_DISABLED = "1";
  env.TRADING_API_ORIGIN = "http://127.0.0.1:8080";
  return spawn(process.execPath, [join(webRoot, "scripts", "with-no-telemetry.mjs"), "start", "--hostname", "127.0.0.1", "--port", "3000"], {
    cwd: webRoot,
    env,
    stdio: ["ignore", logFd, logFd],
    windowsHide: true,
  });
}

export async function waitForHttp(url: string, timeoutMs: number): Promise<void> {
  const started = Date.now();
  let last = "not requested";
  while (Date.now() - started < timeoutMs) {
    try {
      const response = await fetch(url, { cache: "no-store" });
      if (response.ok) {
        return;
      }
      last = String(response.status);
    } catch (error) {
      last = error instanceof Error ? error.name : "error";
    }
    await new Promise((resolve) => setTimeout(resolve, 250));
  }
  throw new Error(`timed out waiting for ${url} (${last})`);
}

function childEnv(): NodeJS.ProcessEnv {
  const env = { ...process.env };
  for (const key of ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "http_proxy", "https_proxy", "all_proxy"]) {
    delete env[key];
  }
  env.NO_PROXY = "127.0.0.1,::1";
  env.no_proxy = "127.0.0.1,::1";
  return env;
}
