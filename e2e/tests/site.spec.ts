// Holds for every generated project, whatever it says: keep these and add your own beside them.
import { existsSync, readFileSync } from "node:fs";
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

// The pages the build listed for search engines; a browser-drawn app built by Trunk lists none.
const sitemap = "../dist/public/sitemap.xml";
const paths = existsSync(sitemap)
  ? [...readFileSync(sitemap, "utf8").matchAll(/<loc>(.*?)<\/loc>/g)].map(([, url]) => new URL(url).pathname)
  : ["/", "/about", "/contact", "/privacy"];
const hasWorker = /^main\s*=/m.test(readFileSync("../wrangler.toml", "utf8"));
const isApp = existsSync("../Trunk.toml");
const hasWeb = existsSync("../crates/web");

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

test("every page passes WCAG 2 A/AA checks in light and dark themes", async ({ page }) => {
  for (const path of paths) {
    await page.goto(path);
    await expect(page.locator("h1")).toHaveCount(1);
    const light = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21aa"]).analyze();
    expect(light.violations, `${path} (light)`).toEqual([]);
    if (hasWeb) {
      await page.getByRole("button", { name: /theme/i }).click();
      await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
      const dark = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21aa"]).analyze();
      expect(dark.violations, `${path} (dark)`).toEqual([]);
      if (path === "/") {
        await page.reload();
        await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
      }
      await page.evaluate(() => localStorage.removeItem("theme"));
    }
  }
});

test("the API health endpoint returns ok", async ({ request }) => {
  test.skip(!hasWorker, "no Worker");
  const response = await request.get("/api/health");
  expect(response.status()).toBe(200);
  expect(await response.json()).toEqual({ status: "ok" });
});
