/**
 * Playwright E2E tests for the Vanilla playground: the crate's island.
 *
 * The functions under test are compiled to WebAssembly, loaded by the generated library from
 * beside itself, and called from the page like any other function of the crate.
 */
import { test, expect } from "@playwright/test";

test.describe("Island", () => {
	test("should load the island with the page and report no errors", async ({ page }) => {
		const errors: string[] = [];
		page.on("console", (message) => {
			if (message.type() === "error") errors.push(message.text());
		});
		page.on("pageerror", (error) => errors.push(error.message));
		const island = page.waitForResponse((response) => response.url().endsWith("/generated/vanilla_playground.wasm"));

		await page.goto("/");
		const response = await island;
		expect(response.status()).toBe(200);
		expect(response.headers()["content-type"]).toBe("application/wasm");

		await expect(page.locator("#test-results")).toContainText("passed: checksum('hello') in the island");
		await expect(page.locator("#test-results")).toContainText("passed: byteAt('abc', 1) in the island");
		await expect(page.locator("#test-results")).toContainText("0 failed");
		expect(errors).toEqual([]);
	});

	test("should compute a checksum in the island", async ({ page }) => {
		await page.goto("/");
		await page.locator("#island-checksum").click();
		await expect(page.locator("#island-result")).toHaveText("Checksum: 1335831723");

		await page.locator("#island-text").fill("");
		await page.locator("#island-checksum").click();
		await expect(page.locator("#island-result")).toHaveText("Checksum: 2166136261");

		await page.locator("#island-text").fill("café \u{1F600}");
		await page.locator("#island-checksum").click();
		await expect(page.locator("#island-result")).toHaveText("Checksum: 3693638546");
	});

	test("should take a list of pairs back from the island, and print what the island prints", async ({ page }) => {
		const logs: string[] = [];
		page.on("console", (message) => {
			if (message.type() === "log") logs.push(message.text());
		});
		await page.goto("/");
		await page.locator("#island-text").fill("banana");
		await page.locator("#island-counts").click();
		await expect(page.locator("#island-result")).toHaveText("Bytes: 97x3 110x2 98x1");
		expect(logs).toContain("island counted 3 distinct bytes");
	});

	test("should survive a panic in the island", async ({ page }) => {
		const errors: string[] = [];
		page.on("pageerror", (error) => errors.push(error.message));
		await page.goto("/");
		await page.locator("#island-text").fill("abc");

		await page.locator("#island-index").fill("2");
		await page.locator("#island-byte").click();
		await expect(page.locator("#island-byte-result")).toHaveText("Byte: 99");

		await page.locator("#island-index").fill("7");
		await page.locator("#island-byte").click();
		await expect(page.locator("#island-byte-result")).toHaveText("Panicked: index 7 is past the end of 3 bytes");

		// The island answers again after the panic unwound inside it.
		await page.locator("#island-index").fill("0");
		await page.locator("#island-byte").click();
		await expect(page.locator("#island-byte-result")).toHaveText("Byte: 97");
		await page.locator("#island-checksum").click();
		await expect(page.locator("#island-result")).toHaveText("Checksum: 440920331");
		expect(errors).toEqual([]);
	});

	test("should call the island many times over", async ({ page }) => {
		await page.goto("/");
		// The page's script waits for the island, and shows its results once it has run.
		await expect(page.locator("#test-results")).toContainText("0 failed");
		const sum = await page.evaluate(() => {
			const { checksum } = (window as any).__rydshiftTests;
			let total = 0;
			for (let index = 0; index < 2000; index += 1) total = (total + checksum(`text ${index}`)) >>> 0;
			return total;
		});
		expect(sum).toBe(await page.evaluate(() => {
			// The same hash, computed by the page itself.
			let total = 0;
			for (let index = 0; index < 2000; index += 1) {
				let hash = 2166136261;
				for (const byte of new TextEncoder().encode(`text ${index}`)) hash = Math.imul(hash ^ byte, 16777619) >>> 0;
				total = (total + hash) >>> 0;
			}
			return total;
		}));
	});
});
