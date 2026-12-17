import path from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "@playwright/test";

const root = path.dirname(fileURLToPath(import.meta.url));

export default defineConfig({
  testDir: path.join(root, "tests"),
  timeout: 30_000,
  retries: 0,
  // A Linux runner has no GPU, so each canvas page is painted by the processor: two at once starve each other past their budgets.
  ...(process.platform === "linux" ? { workers: 1 } : {}),
  reporter: "list",
  use: {
    browserName: "chromium",
    headless: true,
    viewport: { width: 1440, height: 900 },
  },
});
