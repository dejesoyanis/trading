import { readPids, stopProcessTree } from "./processes";

export default function globalTeardown(): void {
  try {
    const pids = readPids();
    stopProcessTree(pids.webPid);
    stopProcessTree(pids.apiPid);
  } catch {
    // Setup failed before the pid file existed.
  }
}
