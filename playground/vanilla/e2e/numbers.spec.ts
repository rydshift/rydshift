/**
 * Playwright E2E tests for the Vanilla playground: numeric boundaries.
 *
 * These tests verify that transpiled Rust code works correctly
 * when bundled for the browser and served by `index.ts`.
 */
import { expect, test } from "@playwright/test";
import { openPage } from "./hooks.ts";

test.describe("Boundary Conditions - Numbers", () => {
	test("should decrement counter below 0", async ({ page }) => {
		await openPage(page);

		const result = await page.evaluate(() => {
			const { Counter } = window.__rydshiftTests;
			const counter = Counter.make(); // starts at 0
			for (let i = 0; i < 5; i++) {
				Counter.decrement(counter);
			}
			return Counter.get(counter);
		});

		expect(result).toBe(-5);
	});

	test("should handle counter with large values", async ({ page }) => {
		await openPage(page);

		const result = await page.evaluate(() => {
			const { Counter } = window.__rydshiftTests;
			const counter = Counter.withValue(1000000);
			Counter.add(counter, 1000000);
			return Counter.get(counter);
		});

		expect(result).toBe(2000000);
	});

	test("should handle add with zero and negative numbers", async ({ page }) => {
		await openPage(page);

		const result = await page.evaluate(() => {
			const { add } = window.__rydshiftTests;
			return {
				zeroZero: add(0, 0),
				negativeNegative: add(-5, -3),
				negativePositive: add(-10, 10),
				positiveNegative: add(10, -10),
			};
		});

		expect(result.zeroZero).toBe(0);
		expect(result.negativeNegative).toBe(-8);
		expect(result.negativePositive).toBe(0);
		expect(result.positiveNegative).toBe(0);
	});

	test("should handle multiply with zero and negative numbers", async ({
		page,
	}) => {
		await openPage(page);

		const result = await page.evaluate(() => {
			const { multiply } = window.__rydshiftTests;
			return {
				zeroMultiply: multiply(0, 100),
				negativeNegative: multiply(-3, -4),
				negativePositive: multiply(-2, 3),
				positiveNegative: multiply(2, -3),
			};
		});

		expect(result.zeroMultiply).toBe(0);
		expect(result.negativeNegative).toBe(12);
		expect(result.negativePositive).toBe(-6);
		expect(result.positiveNegative).toBe(-6);
	});

	test("should handle factorial edge cases (0 and 1)", async ({ page }) => {
		await openPage(page);

		const result = await page.evaluate(() => {
			const { factorial } = window.__rydshiftTests;
			return {
				factorial0: factorial(0),
				factorial1: factorial(1),
			};
		});

		expect(result.factorial0).toBe(1);
		expect(result.factorial1).toBe(1);
	});

	test("should handle factorial(12) - largest safe integer factorial", async ({
		page,
	}) => {
		await openPage(page);

		const result = await page.evaluate(() => {
			const { factorial } = window.__rydshiftTests;
			return factorial(12);
		});

		expect(result).toBe(479001600);
	});

	test("should panic on factorial(13), which overflows u32", async ({ page }) => {
		await openPage(page);

		const result = await page.evaluate(() => {
			const { factorial } = window.__rydshiftTests;
			return window.__attempt(() => factorial(13));
		});

		// 13! = 6227020800 exceeds u32::MAX, and Rust panics on overflow in a checked build.
		expect(result).toEqual({
			name: "RustPanic",
			message: "attempt to multiply with overflow",
		});
	});

	test("should panic on factorial(20), far past u32", async ({ page }) => {
		await openPage(page);

		const result = await page.evaluate(() => {
			const { factorial } = window.__rydshiftTests;
			return window.__attempt(() => factorial(20));
		});

		expect(result).toEqual({
			name: "RustPanic",
			message: "attempt to multiply with overflow",
		});
	});

	test("should handle isEven with zero and negative numbers", async ({
		page,
	}) => {
		await openPage(page);

		const result = await page.evaluate(() => {
			const { isEven } = window.__rydshiftTests;
			return {
				zero: isEven(0),
				negativeTwoEven: isEven(-2),
				negativeOneOdd: isEven(-1),
				negativeTenEven: isEven(-10),
				negativeFifteenOdd: isEven(-15),
			};
		});

		expect(result.zero).toBe(true);
		expect(result.negativeTwoEven).toBe(true);
		expect(result.negativeOneOdd).toBe(false);
		expect(result.negativeTenEven).toBe(true);
		expect(result.negativeFifteenOdd).toBe(false);
	});

	test("should add up to i32::MAX and panic past it", async ({ page }) => {
		await openPage(page);

		const result = await page.evaluate(() => {
			const { add } = window.__rydshiftTests;
			return {
				atMax: window.__attempt(() => add(2147483646, 1)),
				overMax: window.__attempt(() => add(2147483647, 1)),
				underMin: window.__attempt(() => add(-2147483648, -1)),
			};
		});

		expect(result.atMax).toEqual({ value: 2147483647 });
		expect(result.overMax).toEqual({
			name: "RustPanic",
			message: "attempt to add with overflow",
		});
		expect(result.underMin).toEqual({
			name: "RustPanic",
			message: "attempt to add with overflow",
		});
	});

	test("should count up to i32::MAX and panic past it", async ({ page }) => {
		await openPage(page);

		const result = await page.evaluate(() => {
			const { Counter } = window.__rydshiftTests;
			const counter = Counter.withValue(2147483646);
			Counter.increment(counter);
			const atMax = Counter.get(counter);
			const pastMax = window.__attempt(() => Counter.increment(counter));
			return {
				atMax,
				pastMax,
				// The failed increment left the counter as it was.
				afterPanic: Counter.get(counter),
			};
		});

		expect(result.atMax).toBe(2147483647);
		expect(result.pastMax).toEqual({
			name: "RustPanic",
			message: "attempt to add with overflow",
		});
		expect(result.afterPanic).toBe(2147483647);
	});

	test("should show why empty inputs are not numbers", async ({ page }) => {
		const errors: string[] = [];
		page.on("pageerror", (error) => errors.push(`${error.name}: ${error.message}`));
		await page.goto("/");

		// The handler is Rust: `"".parse::<i32>()` fails, and the page shows the error.
		await page.fill("#num-a", "");
		await page.fill("#num-b", "");
		await page.click("#calc-add");

		await expect(page.locator("#math-result")).toHaveText("Result: cannot parse integer from empty string");
		expect(errors).toEqual([]);
	});
});
