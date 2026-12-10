import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { portOpen, startApi, startWeb, stopProcessTree, waitForHttp, writePids } from "./processes";

const webRoot = join(dirname(fileURLToPath(import.meta.url)), "..");

export default async function globalSetup(): Promise<void> {
  if (!existsSync(join(webRoot, ".next", "BUILD_ID"))) {
    throw new Error("apps/trading-web has no production build. Run npm run build before npm run test:e2e.");
  }
  if (await portOpen(8080)) {
    throw new Error("127.0.0.1:8080 is already in use. Stop that process before the browser test.");
  }
  if (await portOpen(3000)) {
    throw new Error("127.0.0.1:3000 is already in use. Stop that process before the browser test.");
  }
  const api = startApi();
  try {
    await waitForHttp("http://127.0.0.1:8080/health/live", 120_000);
    const web = startWeb();
    try {
      await waitForHttp("http://127.0.0.1:3000/", 120_000);
    } catch (error) {
      stopProcessTree(web.pid);
      throw error;
    }
    if (api.pid === undefined || web.pid === undefined) {
      stopProcessTree(api.pid);
      stopProcessTree(web.pid);
      throw new Error("a test process did not report a pid");
    }
    writePids({ apiPid: api.pid, webPid: web.pid });
  } catch (error) {
    stopProcessTree(api.pid);
    throw error;
  }
}
