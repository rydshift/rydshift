/**
 * Playwright E2E tests for the Vanilla playground: values of the wrong type at the boundary.
 *
 * These tests verify that transpiled Rust code works correctly
 * when bundled for the browser and served by `index.ts`.
 */
import { expect, test } from "@playwright/test";
import { openPage } from "./hooks.ts";

test.describe("Type Coercion & NaN Tests", () => {
	test("should reject NaN, which is not an i32", async ({ page }) => {
		await openPage(page);

		const result = await page.evaluate(() => {
			const { add } = window.__rydshiftTests;
			return {
				first: window.__attempt(() => add(NaN, 5)),
				second: window.__attempt(() => add(5, NaN)),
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
		await openPage(page);

		const result = await page.evaluate(() => {
			const { multiply } = window.__rydshiftTests;
			return {
				positive: window.__attempt(() => multiply(Infinity, 2)),
				negative: window.__attempt(() => multiply(2, -Infinity)),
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
		await openPage(page);

		const result = await page.evaluate(() => {
			const { add, multiply } = window.__rydshiftTests;
			return {
				// 3.7 + 2.3 is 6 in JavaScript; neither operand is an i32.
				add: window.__attempt(() => add(3.7, 2.3)),
				multiply: window.__attempt(() => multiply(2.5, 4)),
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

	test("should reject values of other JavaScript types", async ({ page }) => {
		await openPage(page);

		// Rust checks argument types at compile time. A JavaScript caller is checked on entry.
		const result = await page.evaluate(() => {
			const { add, multiply, greet } = window.__rydshiftTests;
			return {
				string: window.__attempt(() => Reflect.apply(add, undefined, ["abc", 5])),
				numericString: window.__attempt(() => Reflect.apply(multiply, undefined, ["3", 2])),
				emptyString: window.__attempt(() => Reflect.apply(add, undefined, ["", 5])),
				object: window.__attempt(() => Reflect.apply(add, undefined, [{}, 5])),
				null: window.__attempt(() => Reflect.apply(add, undefined, [null, 5])),
				undefined: window.__attempt(() => Reflect.apply(add, undefined, [undefined, 5])),
				numberAsString: window.__attempt(() => Reflect.apply(greet, undefined, [7])),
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
				notAnI32: window.__attempt(() => Counter.withValue(Number.MAX_SAFE_INTEGER - 1)),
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
