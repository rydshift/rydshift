/**
 * Playwright E2E tests for the playground's threads: an island compiled for threads, whose
 * threads share its memory, each in a worker. The page is served cross-origin isolated.
 */
import { expect, test } from "@playwright/test";
import { openPage } from "./hooks.ts";

test.describe("Threads", () => {
	test("a worker sums with threads that share the island's memory", async ({ page }) => {
		// The first sum's assertion waits up to 30 seconds, beside opening the page: the test as a
		// whole is given room for both.
		test.setTimeout(60_000);
		await openPage(page);
		await expect.poll(() => page.evaluate(() => self.crossOriginIsolated)).toBe(true);
		await page.locator("#threads-count").fill("100");
		await page.locator("#threads-sum").click();
		// The first sum starts the worker and its threads, each instantiating the island, which a
		// browser busy with other pages takes longer than an assertion's default to do.
		await expect(page.locator("#threads-result")).toHaveText("Threads summed 338350", { timeout: 30_000 });

		await page.locator("#threads-count").fill("7");
		await page.locator("#threads-sum").click();
		await expect(page.locator("#threads-result")).toHaveText("Threads summed 140");
	});

	test("the page's own thread starts no thread, and the program aborts saying so", async ({ page }) => {
		const logged: string[] = [];
		page.on("console", (message) => {
			if (message.type() === "error") logged.push(message.text());
		});
		await openPage(page);
		await page.locator("#counter-increment").click();
		await expect(page.locator("#counter-result")).toHaveText("Counter: 1");

		await page.locator("#threads-on-page").click();
		await expect.poll(() => logged.join("\n")).toContain("an island on a thread that may not wait, a page's main thread, cannot start a thread");

		// The program has ended: no handler runs Rust code again.
		await page.locator("#counter-increment").click();
		await expect(page.locator("#counter-result")).toHaveText("Counter: 1");
		await expect(page.locator("#threads-result")).toHaveText("-");
	});
});
