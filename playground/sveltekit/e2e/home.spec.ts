/**
 * Playwright E2E tests for the SvelteKit playground
 *
 * These tests verify that transpiled Rust code works correctly
 * when integrated into Svelte components in a real browser.
 */
import { test, expect } from "@playwright/test";

test.describe("Home Page", () => {
	test("should load the home page", async ({ page }) => {
		await page.goto("/");
		await expect(page).toHaveURL("/");
	});

	test("should have no console errors on load", async ({ page }) => {
		const errors: string[] = [];
		page.on("console", (msg) => {
			if (msg.type() === "error") {
				errors.push(msg.text());
			}
		});

		await page.goto("/");
		await page.waitForLoadState("networkidle");

		expect(errors).toEqual([]);
	});
});

test.describe("Tally", () => {
	test("Rust builds the tally in the component and counts clicks", async ({ page }) => {
		await page.goto("/");
		const tally = page.getByRole("region", { name: "Tally" });
		await expect(tally.locator("output")).toHaveText("Clicks: 0");

		const count = tally.getByRole("button", { name: "Count" });
		await count.click();
		await count.click();
		await expect(tally.locator("output")).toHaveText("Clicks: 2");

		await tally.getByRole("textbox", { name: "What is counted" }).fill("Taps");
		await expect(tally.locator("output")).toHaveText("Taps: 2");
	});

	test("hiding the component takes the tally down, and showing it builds a new one", async ({ page }) => {
		await page.goto("/");
		const tally = page.getByRole("region", { name: "Tally" });
		await tally.getByRole("button", { name: "Count" }).click();
		await expect(tally.locator("output")).toHaveText("Clicks: 1");

		await page.getByRole("button", { name: "Hide the tally" }).click();
		await expect(tally).toHaveCount(0);

		await page.getByRole("button", { name: "Show the tally" }).click();
		await expect(tally.locator("output")).toHaveText("Clicks: 0");
		await tally.getByRole("button", { name: "Count" }).click();
		await expect(tally.locator("output")).toHaveText("Clicks: 1");
	});
});
