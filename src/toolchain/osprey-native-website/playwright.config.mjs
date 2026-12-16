import path from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "@playwright/test";

const root = path.dirname(fileURLToPath(import.meta.url));

export default defineConfig({
  testDir: path.join(root, "tests"),
  timeout: 30_000,
  retries: 0,
  reporter: "list",
  use: {
    browserName: "chromium",
    headless: true,
    viewport: { width: 1440, height: 900 },
    // Headless Linux runners have no hardware GPU and small /dev/shm; enable SwiftShader WebGL2
    // matching FerroUI's own browser harness so FerroUI never falls back to Software2D in CI.
    ...(process.platform === "linux"
      ? { launchOptions: { args: ["--enable-unsafe-swiftshader", "--use-angle=swiftshader", "--ignore-gpu-blocklist", "--disable-dev-shm-usage"] } }
      : {}),
  },
});
