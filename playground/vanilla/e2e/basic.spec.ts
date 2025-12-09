/**
 * Playwright E2E tests for the Vanilla playground
 *
 * These tests verify that transpiled Rust code works correctly
 * when used in a browser environment with Bun.serve().
 */
import { test, expect } from "@playwright/test";

test.describe("Vanilla Playground", () => {
	test("should load the application", async ({ page }) => {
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

test.describe("Transpiled Code in Browser", () => {
	// These tests will be expanded once the playground has actual
	// pages using transpiled Rust code.

	test.skip("should use transpiled Rust types in browser context", async ({
		page,
	}) => {
		await page.goto("/");
		// Add assertions once components are implemented
	});

	test.skip("should handle async operations with transpiled code", async ({
		page,
	}) => {
		await page.goto("/");
		// Test async behavior
	});
});
