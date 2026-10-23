/**
 * Playwright E2E tests for the Vanilla playground: the runtime's float kernels.
 *
 * The crate is built with WebAssembly, so its `powf`, `tanh` and `exp2` are Rust's own compiled
 * to WebAssembly, which the runtime's `kernels` entry carries and compiles as it loads. Each
 * result is the one Rust's own `libm` gives.
 */
import { expect, test } from "@playwright/test";
import { openPage } from "./hooks.ts";

test.describe("Float kernels", () => {
	test("should compute what Rust computes", async ({ page }) => {
		const errors: string[] = [];
		page.on("pageerror", (error) => errors.push(error.message));
		await openPage(page);

		await page.locator("#kernel-compute").click();
		await expect(page.locator("#kernel-result")).toHaveText("powf 1024.0 tanh 0.19737533 exp2 4.0");

		await page.locator("#kernel-base").fill("1.5");
		await page.locator("#kernel-exponent").fill("2.5");
		await page.locator("#kernel-compute").click();
		await expect(page.locator("#kernel-result")).toHaveText("powf 2.755676 tanh 0.53704953 exp2 2.8284271247461903");

		await page.locator("#kernel-base").fill("");
		await page.locator("#kernel-compute").click();
		await expect(page.locator("#kernel-result")).toHaveText("Not a number: cannot parse float from empty string");
		expect(errors).toEqual([]);
	});
});
