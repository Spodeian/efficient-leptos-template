import { defineConfig, devices } from "@playwright/test";

// Build the site first (cargo xtask build --env preview).
// tools/local-ci.sh gives each run on this machine its own port, so that a run never tests a
// server another one started.
const port = Number(process.env.E2E_PORT ?? 8789);
const checking = !!(process.env.CI || process.env.E2E_PORT);

export default defineConfig({
  testDir: "tests",
  fullyParallel: true,
  forbidOnly: checking,
  reporter: process.env.CI ? [["github"], ["html", { open: "never" }]] : "list",
  use: {
    baseURL: `http://127.0.0.1:${port}`,
    trace: "retain-on-failure",
  },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  webServer: {
    command: `npx wrangler dev --cwd .. --env preview --port ${port} --ip 127.0.0.1`,
    url: `http://127.0.0.1:${port}/`,
    // The first run compiles the API Worker.
    timeout: 300_000,
    reuseExistingServer: !checking,
  },
});
