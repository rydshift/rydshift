/**
 * Playwright E2E tests for the Vanilla playground: numeric boundaries.
 *
 * These tests verify that transpiled Rust code works correctly
 * when bundled for the browser and served by `index.ts`.
 */
import { test, expect } from "@playwright/test";

test.describe("Boundary Conditions - Numbers", () => {
	test("should decrement counter below 0", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { Counter } = (window as any).__rydshiftTests;
			const counter = Counter.make(); // starts at 0
			for (let i = 0; i < 5; i++) {
				Counter.decrement(counter);
			}
			return Counter.get(counter);
		});

		expect(result).toBe(-5);
	});

	test("should handle counter with large values", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { Counter } = (window as any).__rydshiftTests;
			const counter = Counter.withValue(1000000);
			Counter.add(counter, 1000000);
			return Counter.get(counter);
		});

		expect(result).toBe(2000000);
	});

	test("should handle add with zero and negative numbers", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { add } = (window as any).__rydshiftTests;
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
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { multiply } = (window as any).__rydshiftTests;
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
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { factorial } = (window as any).__rydshiftTests;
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
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { factorial } = (window as any).__rydshiftTests;
			return factorial(12);
		});

		expect(result).toBe(479001600);
	});

	test("should panic on factorial(13), which overflows u32", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { factorial } = (window as any).__rydshiftTests;
			const attempt = (run: () => unknown) => {
				try {
					return { value: run() };
				} catch (error) {
					return { name: (error as Error).name, message: (error as Error).message };
				}
			};
			return attempt(() => factorial(13));
		});

		// 13! = 6227020800 exceeds u32::MAX, and Rust panics on overflow in a checked build.
		expect(result).toEqual({
			name: "RustPanic",
			message: "attempt to multiply with overflow",
		});
	});

	test("should panic on factorial(20), far past u32", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { factorial } = (window as any).__rydshiftTests;
			const attempt = (run: () => unknown) => {
				try {
					return { value: run() };
				} catch (error) {
					return { name: (error as Error).name, message: (error as Error).message };
				}
			};
			return attempt(() => factorial(20));
		});

		expect(result).toEqual({
			name: "RustPanic",
			message: "attempt to multiply with overflow",
		});
	});

	test("should handle isEven with zero and negative numbers", async ({
		page,
	}) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { isEven } = (window as any).__rydshiftTests;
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
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { add } = (window as any).__rydshiftTests;
			const attempt = (run: () => unknown) => {
				try {
					return { value: run() };
				} catch (error) {
					return { name: (error as Error).name, message: (error as Error).message };
				}
			};
			return {
				atMax: attempt(() => add(2147483646, 1)),
				overMax: attempt(() => add(2147483647, 1)),
				underMin: attempt(() => add(-2147483648, -1)),
				// A JavaScript number that no i32 holds is rejected before any arithmetic.
				notAnI32: attempt(() => add(Number.MAX_SAFE_INTEGER - 10, 5)),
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
		expect(result.notAnI32).toEqual({
			name: "TypeError",
			message: "expected a value of type i32, found 9007199254740981",
		});
	});
});
