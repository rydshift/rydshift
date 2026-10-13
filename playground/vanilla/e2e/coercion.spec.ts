/**
 * Playwright E2E tests for the Vanilla playground: values of the wrong type at the boundary.
 *
 * These tests verify that transpiled Rust code works correctly
 * when bundled for the browser and served by `index.ts`.
 */
import { test, expect } from "@playwright/test";

test.describe("Type Coercion & NaN Tests", () => {
	test("should reject NaN, which is not an i32", async ({ page }) => {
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
				first: attempt(() => add(NaN, 5)),
				second: attempt(() => add(5, NaN)),
			};
		});

		const rejected = {
			name: "TypeError",
			message: "expected a value of type i32, found NaN",
		};
		expect(result.first).toEqual(rejected);
		expect(result.second).toEqual(rejected);
	});

	test("should reject Infinity, which is not an i32", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { multiply } = (window as any).__rydshiftTests;
			const attempt = (run: () => unknown) => {
				try {
					return { value: run() };
				} catch (error) {
					return { name: (error as Error).name, message: (error as Error).message };
				}
			};
			return {
				positive: attempt(() => multiply(Infinity, 2)),
				negative: attempt(() => multiply(2, -Infinity)),
			};
		});

		expect(result.positive).toEqual({
			name: "TypeError",
			message: "expected a value of type i32, found Infinity",
		});
		expect(result.negative).toEqual({
			name: "TypeError",
			message: "expected a value of type i32, found -Infinity",
		});
	});

	test("should reject fractions, which are not i32s", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { add, multiply } = (window as any).__rydshiftTests;
			const attempt = (run: () => unknown) => {
				try {
					return { value: run() };
				} catch (error) {
					return { name: (error as Error).name, message: (error as Error).message };
				}
			};
			return {
				// 3.7 + 2.3 is 6 in JavaScript; neither operand is an i32.
				add: attempt(() => add(3.7, 2.3)),
				multiply: attempt(() => multiply(2.5, 4)),
			};
		});

		expect(result.add).toEqual({
			name: "TypeError",
			message: "expected a value of type i32, found 3.7",
		});
		expect(result.multiply).toEqual({
			name: "TypeError",
			message: "expected a value of type i32, found 2.5",
		});
	});

	test("should leave the result alone when the inputs are empty", async ({
		page,
	}) => {
		const errors: string[] = [];
		page.on("pageerror", (error) => errors.push(`${error.name}: ${error.message}`));
		await page.goto("/");

		// parseInt("") is NaN, which the generated function rejects.
		await page.fill("#num-a", "");
		await page.fill("#num-b", "");
		await page.click("#calc-add");

		await expect(page.locator("#math-result")).toHaveText("Result: -");
		expect(errors).toEqual(["TypeError: expected a value of type i32, found NaN"]);
	});

	test("should reject values of other JavaScript types", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		// Rust checks argument types at compile time. A JavaScript caller is checked on entry.
		const result = await page.evaluate(() => {
			const { add, multiply, greet } = (window as any).__rydshiftTests;
			const attempt = (run: () => unknown) => {
				try {
					return { value: run() };
				} catch (error) {
					return { name: (error as Error).name, message: (error as Error).message };
				}
			};
			return {
				string: attempt(() => add("abc" as any, 5)),
				numericString: attempt(() => multiply("3" as any, 2)),
				emptyString: attempt(() => add("" as any, 5)),
				object: attempt(() => add({} as any, 5)),
				null: attempt(() => add(null as any, 5)),
				undefined: attempt(() => add(undefined as any, 5)),
				numberAsString: attempt(() => greet(7 as any)),
			};
		});

		const found = (value: string, type = "i32") => ({
			name: "TypeError",
			message: `expected a value of type ${type}, found ${value}`,
		});
		expect(result.string).toEqual(found('"abc"'));
		expect(result.numericString).toEqual(found('"3"'));
		expect(result.emptyString).toEqual(found('""'));
		expect(result.object).toEqual(found("[object Object]"));
		expect(result.null).toEqual(found("null"));
		expect(result.undefined).toEqual(found("undefined"));
		expect(result.numberAsString).toEqual(found("7", "str"));
	});

	test("should count up to i32::MAX and panic past it", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { Counter } = (window as any).__rydshiftTests;
			const attempt = (run: () => unknown) => {
				try {
					return { value: run() };
				} catch (error) {
					return { name: (error as Error).name, message: (error as Error).message };
				}
			};
			const counter = Counter.withValue(2147483646);
			Counter.increment(counter);
			const atMax = Counter.get(counter);
			const pastMax = attempt(() => Counter.increment(counter));
			return {
				atMax,
				pastMax,
				// The failed increment left the counter as it was.
				afterPanic: Counter.get(counter),
				notAnI32: attempt(() => Counter.withValue(Number.MAX_SAFE_INTEGER - 1)),
			};
		});

		expect(result.atMax).toBe(2147483647);
		expect(result.pastMax).toEqual({
			name: "RustPanic",
			message: "attempt to add with overflow",
		});
		expect(result.afterPanic).toBe(2147483647);
		expect(result.notAnI32).toEqual({
			name: "TypeError",
			message: "expected a value of type i32, found 9007199254740990",
		});
	});
});
