// Holds for every generated project, whatever it says: keep these and add your own beside them.
import { existsSync, readFileSync } from "node:fs";
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

// The pages the build listed for search engines.
const paths = [...readFileSync("../dist/public/sitemap.xml", "utf8").matchAll(/<loc>(.*?)<\/loc>/g)].map(
  ([, url]) => new URL(url).pathname,
);
const hasWorker = /^main\s*=/m.test(readFileSync("../wrangler.toml", "utf8"));
const isApp = existsSync("../Trunk.toml");

/** Errors the page logs or throws, such as a failed hydration. */
function errorsOf(page: Page): string[] {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });
  return errors;
}

test("every page loads with one heading and no errors", async ({ page }) => {
  expect(paths.length).toBeGreaterThan(1);
  const errors = errorsOf(page);
  for (const path of paths) {
    const response = await page.goto(path, { waitUntil: "networkidle" });
    expect(response?.status(), path).toBe(200);
    await expect(page.locator("h1"), path).toHaveCount(1);
  }
  expect(errors).toEqual([]);
});

test("an unknown address says the page is missing", async ({ page }) => {
  const response = await page.goto("/no-such-page");
  // An app serves its shell for every address and draws the message itself.
  expect(response?.status()).toBe(isApp ? 200 : 404);
  await expect(page.locator("h1")).toHaveText("Page not found");
});

test("a site reads without JavaScript", async ({ browser }) => {
  test.skip(isApp, "an app draws its pages in the browser");
  const context = await browser.newContext({ javaScriptEnabled: false });
  const page = await context.newPage();
  for (const path of paths) {
    await page.goto(path);
    await expect(page.locator("h1"), path).toHaveCount(1);
  }
  await context.close();
});

const themes = [
  { name: "light", colorScheme: "light", contrast: "no-preference" },
  { name: "dark", colorScheme: "dark", contrast: "no-preference" },
  { name: "high-contrast-light", colorScheme: "light", contrast: "more" },
  { name: "high-contrast-dark", colorScheme: "dark", contrast: "more" },
] as const;

for (const { name, ...media } of themes) {
  test(`every page passes WCAG 2 A/AA checks in the ${name} theme`, async ({ page }) => {
    await page.emulateMedia({ ...media, reducedMotion: "reduce" });
    for (const path of paths) {
      await page.goto(path);
      await expect(page.locator("html")).toHaveAttribute("data-theme", name);
      await expect(page.locator("h1")).toHaveCount(1);
      const results = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21aa"]).analyze();
      expect(results.violations, path).toEqual([]);
    }
  });
}

test("the preview Worker protects its outbox", async ({ request }) => {
  test.skip(!hasWorker, "no Worker");
  expect([401, 403]).toContain((await request.get("/api/v1/_outbox")).status());
});
