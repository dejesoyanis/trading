import { spawn } from "node:child_process";
import { readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = dirname(here);
const files = readdirSync(join(root, "tests"))
  .filter((name) => name.endsWith(".test.ts"))
  .map((name) => join(root, "tests", name));
const register = pathToFileURL(join(here, "register-ts.mjs")).href;
const child = spawn(
  process.execPath,
  ["--experimental-strip-types", "--import", register, "--test", "--test-reporter", "spec", ...files],
  { stdio: "inherit", env: { ...process.env, NEXT_TELEMETRY_DISABLED: "1" } },
);
child.on("exit", (code) => {
  process.exit(code ?? 1);
});
