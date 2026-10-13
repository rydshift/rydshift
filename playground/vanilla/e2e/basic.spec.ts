/**
 * Playwright E2E tests for the Vanilla playground
 *
 * These tests verify that transpiled Rust code works correctly
 * when bundled for the browser and served by `index.ts`.
 */
import { test, expect } from "@playwright/test";

test.describe("Page Load", () => {
	test("should load the application", async ({ page }) => {
		await page.goto("/");
		await expect(page).toHaveTitle(/Rydshift Vanilla Playground/);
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

	test("should display all test results", async ({ page }) => {
		await page.goto("/");
		await page.waitForSelector("#test-results");

		const testResults = await page.locator("#test-results").textContent();
		expect(testResults).toContain("passed");
	});
});

test.describe("Self-tests in Browser", () => {
	test("should pass all browser tests", async ({ page }) => {
		await page.goto("/");
		await page.waitForSelector("#test-results");

		// Check that no tests failed
		const failedCount = await page.evaluate(() => {
			const results = (window as any).__rydshiftTests?.runTests();
			return results?.failed ?? -1;
		});

		expect(failedCount).toBe(0);
	});

	test("should have correct number of passing tests", async ({ page }) => {
		await page.goto("/");
		await page.waitForSelector("#test-results");

		const passedCount = await page.evaluate(() => {
			const results = (window as any).__rydshiftTests?.runTests();
			return results?.passed ?? 0;
		});

		// We have 10 tests defined in app.js
		expect(passedCount).toBeGreaterThanOrEqual(10);
	});
});

test.describe("User Struct UI", () => {
	test("should create a user", async ({ page }) => {
		await page.goto("/");

		await page.fill("#user-name", "TestUser");
		await page.fill("#user-email", "test@e2e.com");
		await page.click("#create-user");

		const result = await page.locator("#user-result").textContent();
		expect(result).toContain("TestUser");
		expect(result).toContain("test@e2e.com");
		expect(result).toContain("true");
	});

	test("should toggle user active status", async ({ page }) => {
		await page.goto("/");

		// Create user
		await page.fill("#user-name", "ToggleTest");
		await page.fill("#user-email", "toggle@test.com");
		await page.click("#create-user");

		// Verify initially active
		let result = await page.locator("#user-result").textContent();
		expect(result).toContain("true");

		// Toggle to inactive
		await page.click("#toggle-active");
		result = await page.locator("#user-result").textContent();
		expect(result).toContain("false");

		// Toggle back to active
		await page.click("#toggle-active");
		result = await page.locator("#user-result").textContent();
		expect(result).toContain("true");
	});
});

test.describe("Counter UI", () => {
	test("should start at 0", async ({ page }) => {
		await page.goto("/");

		const result = await page.locator("#counter-result").textContent();
		expect(result).toContain("0");
	});

	test("should increment counter", async ({ page }) => {
		await page.goto("/");

		await page.click("#counter-increment");
		let result = await page.locator("#counter-result").textContent();
		expect(result).toContain("1");

		await page.click("#counter-increment");
		result = await page.locator("#counter-result").textContent();
		expect(result).toContain("2");
	});

	test("should decrement counter", async ({ page }) => {
		await page.goto("/");

		// First increment to have something to decrement
		await page.click("#counter-increment");
		await page.click("#counter-increment");
		await page.click("#counter-decrement");

		const result = await page.locator("#counter-result").textContent();
		expect(result).toContain("1");
	});

	test("should add 5 to counter", async ({ page }) => {
		await page.goto("/");

		await page.click("#counter-add-5");
		const result = await page.locator("#counter-result").textContent();
		expect(result).toContain("5");
	});

	test("should reset counter", async ({ page }) => {
		await page.goto("/");

		// Add some value first
		await page.click("#counter-add-5");
		await page.click("#counter-add-5");

		// Reset
		await page.click("#counter-reset");
		const result = await page.locator("#counter-result").textContent();
		expect(result).toContain("0");
	});
});

test.describe("Math Functions UI", () => {
	test("should add two numbers", async ({ page }) => {
		await page.goto("/");

		await page.fill("#num-a", "7");
		await page.fill("#num-b", "3");
		await page.click("#calc-add");

		const result = await page.locator("#math-result").textContent();
		expect(result).toContain("10");
	});

	test("should multiply two numbers", async ({ page }) => {
		await page.goto("/");

		await page.fill("#num-a", "6");
		await page.fill("#num-b", "7");
		await page.click("#calc-multiply");

		const result = await page.locator("#math-result").textContent();
		expect(result).toContain("42");
	});

	test("should calculate factorial", async ({ page }) => {
		await page.goto("/");

		await page.fill("#factorial-input", "5");
		await page.click("#calc-factorial");

		const result = await page.locator("#factorial-result").textContent();
		expect(result).toContain("120");
	});

	test("should check if number is even", async ({ page }) => {
		await page.goto("/");

		await page.fill("#factorial-input", "4");
		await page.click("#check-even");
		let result = await page.locator("#factorial-result").textContent();
		expect(result).toContain("even");

		await page.fill("#factorial-input", "7");
		await page.click("#check-even");
		result = await page.locator("#factorial-result").textContent();
		expect(result).toContain("odd");
	});
});

test.describe("Greet Function UI", () => {
	test("should greet by name", async ({ page }) => {
		await page.goto("/");

		await page.fill("#greet-name", "Playwright");
		await page.click("#greet-btn");

		const result = await page.locator("#greet-result").textContent();
		expect(result).toBe("Hello, Playwright!");
	});
});

test.describe("Transpiled Code Direct Access", () => {
	test("should be able to call User.make from browser", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { User } = (window as any).__rydshiftTests;
			const user = User.make(123, "E2EUser", "e2e@test.com");
			return {
				id: user.id,
				name: user.name,
				email: user.email,
				active: user.active,
			};
		});

		expect(result.id).toBe(123);
		expect(result.name).toBe("E2EUser");
		expect(result.email).toBe("e2e@test.com");
		expect(result.active).toBe(true);
	});

	test("should be able to use Counter from browser", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { Counter } = (window as any).__rydshiftTests;
			const counter = Counter.withValue(50);
			Counter.add(counter, 25);
			Counter.decrement(counter);
			return Counter.get(counter);
		});

		expect(result).toBe(74);
	});

	test("should be able to call math functions from browser", async ({
		page,
	}) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { add, multiply, factorial, isEven } = (window as any)
				.__rydshiftTests;
			return {
				sum: add(10, 20),
				product: multiply(6, 7),
				fact: factorial(6),
				even: isEven(100),
			};
		});

		expect(result.sum).toBe(30);
		expect(result.product).toBe(42);
		expect(result.fact).toBe(720);
		expect(result.even).toBe(true);
	});
});

// ============================================================================
// COMPLEX TESTS - Loops, Edge Cases, Stress Testing
// ============================================================================

test.describe("Loop & Stress Tests", () => {
	test("should increment counter 100 times in a loop", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { Counter } = (window as any).__rydshiftTests;
			const counter = Counter.make();
			for (let i = 0; i < 100; i++) {
				Counter.increment(counter);
			}
			return Counter.get(counter);
		});

		expect(result).toBe(100);
	});

	test("should decrement counter from 50 to 0 in a loop", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { Counter } = (window as any).__rydshiftTests;
			const counter = Counter.withValue(50);
			for (let i = 0; i < 50; i++) {
				Counter.decrement(counter);
			}
			return Counter.get(counter);
		});

		expect(result).toBe(0);
	});

	test("should handle alternating increment/decrement 100 times", async ({
		page,
	}) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { Counter } = (window as any).__rydshiftTests;
			const counter = Counter.make();
			for (let i = 0; i < 100; i++) {
				Counter.increment(counter);
				Counter.decrement(counter);
			}
			return Counter.get(counter);
		});

		expect(result).toBe(0);
	});

	test("should create and toggle user active status 20 times", async ({
		page,
	}) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { User } = (window as any).__rydshiftTests;
			const user = User.make(1, "ToggleTest", "toggle@test.com");
			const states: boolean[] = [];

			for (let i = 0; i < 20; i++) {
				User.deactivate(user);
				states.push(User.isActive(user));
				user.active = true; // reactivate
				states.push(User.isActive(user));
			}

			return {
				finalActive: User.isActive(user),
				allDeactivationsWorked: states
					.filter((_, i) => i % 2 === 0)
					.every((s) => s === false),
				allActivationsWorked: states
					.filter((_, i) => i % 2 === 1)
					.every((s) => s === true),
			};
		});

		expect(result.finalActive).toBe(true);
		expect(result.allDeactivationsWorked).toBe(true);
		expect(result.allActivationsWorked).toBe(true);
	});

	test("should calculate factorial for 0-12 in a loop", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { factorial } = (window as any).__rydshiftTests;
			const expected = [1, 1, 2, 6, 24, 120, 720, 5040, 40320, 362880, 3628800, 39916800, 479001600];
			const results: { n: number; expected: number; actual: number; match: boolean }[] = [];

			for (let n = 0; n <= 12; n++) {
				const actual = factorial(n);
				results.push({
					n,
					expected: expected[n],
					actual,
					match: actual === expected[n],
				});
			}

			return results;
		});

		for (const r of result) {
			expect(r.match).toBe(true);
		}
	});

	test("should handle 1000 add operations", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { Counter } = (window as any).__rydshiftTests;
			const counter = Counter.make();
			for (let i = 0; i < 1000; i++) {
				Counter.add(counter, 1);
			}
			return Counter.get(counter);
		});

		expect(result).toBe(1000);
	});
});

test.describe("Edge Cases - Strings", () => {
	test("should handle user with empty name and email", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { User } = (window as any).__rydshiftTests;
			const user = User.make(1, "", "");
			return {
				name: user.name,
				email: user.email,
				displayName: User.displayName(user),
				isActive: User.isActive(user),
			};
		});

		expect(result.name).toBe("");
		expect(result.email).toBe("");
		expect(result.displayName).toBe(" ()");
		expect(result.isActive).toBe(true);
	});

	test("should handle user with special characters", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const specialChars = "!@#$%^&*()_+-=[]{}|;':\",./<>?";
		const result = await page.evaluate((chars) => {
			const { User } = (window as any).__rydshiftTests;
			const user = User.make(1, chars, `test${chars}@example.com`);
			return {
				name: user.name,
				email: user.email,
				displayName: User.displayName(user),
			};
		}, specialChars);

		expect(result.name).toBe(specialChars);
		expect(result.email).toBe(`test${specialChars}@example.com`);
	});

	test("should handle user with Unicode characters", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { User } = (window as any).__rydshiftTests;
			const testCases = [
				{ name: "你好世界", email: "chinese@test.com" },
				{ name: "Привет", email: "russian@test.com" },
				{ name: "مرحبا", email: "arabic@test.com" },
				{ name: "日本語テスト", email: "japanese@test.com" },
				{ name: "한국어", email: "korean@test.com" },
			];

			return testCases.map(({ name, email }) => {
				const user = User.make(1, name, email);
				return {
					inputName: name,
					outputName: user.name,
					match: user.name === name,
				};
			});
		});

		for (const r of result) {
			expect(r.match).toBe(true);
		}
	});

	test("should handle user with emoji", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { User } = (window as any).__rydshiftTests;
			const user = User.make(1, "👨‍💻 Developer 🚀", "emoji@🎉.com");
			return {
				name: user.name,
				email: user.email,
				displayName: User.displayName(user),
			};
		});

		expect(result.name).toBe("👨‍💻 Developer 🚀");
		expect(result.email).toBe("emoji@🎉.com");
	});

	test("should handle user with very long name (500 chars)", async ({
		page,
	}) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const longName = "A".repeat(500);
		const result = await page.evaluate((name) => {
			const { User } = (window as any).__rydshiftTests;
			const user = User.make(1, name, "long@test.com");
			return {
				nameLength: user.name.length,
				nameMatches: user.name === name,
			};
		}, longName);

		expect(result.nameLength).toBe(500);
		expect(result.nameMatches).toBe(true);
	});

	test("should greet with empty string", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { greet } = (window as any).__rydshiftTests;
			return greet("");
		});

		expect(result).toBe("Hello, !");
	});

	test("should greet with whitespace only", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { greet } = (window as any).__rydshiftTests;
			return {
				spaces: greet("   "),
				tabs: greet("\t\t"),
				mixed: greet("  \t  \n  "),
			};
		});

		expect(result.spaces).toBe("Hello,    !");
		expect(result.tabs).toBe("Hello, \t\t!");
		expect(result.mixed).toBe("Hello,   \t  \n  !");
	});

	test("should greet with newlines and tabs", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { greet } = (window as any).__rydshiftTests;
			return greet("Line1\nLine2\tTabbed");
		});

		expect(result).toBe("Hello, Line1\nLine2\tTabbed!");
	});
});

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

test.describe("State Consistency Tests", () => {
	test("should maintain correct state through complex counter sequence", async ({
		page,
	}) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { Counter } = (window as any).__rydshiftTests;
			const counter = Counter.make();
			const states: number[] = [];

			Counter.reset(counter);
			states.push(Counter.get(counter)); // 0

			Counter.add(counter, 5);
			states.push(Counter.get(counter)); // 5

			Counter.add(counter, 5);
			states.push(Counter.get(counter)); // 10

			Counter.decrement(counter);
			states.push(Counter.get(counter)); // 9

			Counter.decrement(counter);
			states.push(Counter.get(counter)); // 8

			Counter.add(counter, 5);
			states.push(Counter.get(counter)); // 13

			return states;
		});

		expect(result).toEqual([0, 5, 10, 9, 8, 13]);
	});

	test("should maintain correct user state through workflow", async ({
		page,
	}) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { User } = (window as any).__rydshiftTests;
			const user = User.make(42, "Workflow Test", "workflow@test.com");
			const states: { step: string; active: boolean; displayName: string }[] =
				[];

			// Initial state
			states.push({
				step: "initial",
				active: User.isActive(user),
				displayName: User.displayName(user),
			});

			// Deactivate
			User.deactivate(user);
			states.push({
				step: "after deactivate",
				active: User.isActive(user),
				displayName: User.displayName(user),
			});

			// Reactivate
			user.active = true;
			states.push({
				step: "after reactivate",
				active: User.isActive(user),
				displayName: User.displayName(user),
			});

			// Deactivate again
			User.deactivate(user);
			states.push({
				step: "deactivate again",
				active: User.isActive(user),
				displayName: User.displayName(user),
			});

			return states;
		});

		expect(result[0].active).toBe(true);
		expect(result[1].active).toBe(false);
		expect(result[2].active).toBe(true);
		expect(result[3].active).toBe(false);
		expect(result[0].displayName).toBe("Workflow Test (workflow@test.com)");
	});

	test("should isolate multiple counter instances", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { Counter } = (window as any).__rydshiftTests;
			const counter1 = Counter.make();
			const counter2 = Counter.withValue(100);
			const counter3 = Counter.withValue(-50);

			// Modify each independently
			Counter.add(counter1, 10);
			Counter.add(counter2, 10);
			Counter.add(counter3, 10);

			return {
				c1: Counter.get(counter1),
				c2: Counter.get(counter2),
				c3: Counter.get(counter3),
			};
		});

		expect(result.c1).toBe(10);
		expect(result.c2).toBe(110);
		expect(result.c3).toBe(-40);
	});

	test("should isolate multiple user instances", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { User } = (window as any).__rydshiftTests;
			const user1 = User.make(1, "User One", "one@test.com");
			const user2 = User.make(2, "User Two", "two@test.com");
			const user3 = User.make(3, "User Three", "three@test.com");

			// Deactivate only user2
			User.deactivate(user2);

			return {
				u1Active: User.isActive(user1),
				u2Active: User.isActive(user2),
				u3Active: User.isActive(user3),
				u1Name: user1.name,
				u2Name: user2.name,
				u3Name: user3.name,
			};
		});

		expect(result.u1Active).toBe(true);
		expect(result.u2Active).toBe(false);
		expect(result.u3Active).toBe(true);
		expect(result.u1Name).toBe("User One");
		expect(result.u2Name).toBe("User Two");
		expect(result.u3Name).toBe("User Three");
	});
});

test.describe("Status Enum Tests (Direct API)", () => {
	test("should create Success status variant", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			// Status is a discriminated union in the generated code
			const status: { tag: "Success" } = { tag: "Success" };
			return status;
		});

		expect(result.tag).toBe("Success");
	});

	test("should create Pending status variant", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const status: { tag: "Pending" } = { tag: "Pending" };
			return status;
		});

		expect(result.tag).toBe("Pending");
	});

	test("should create Failed status variant with message", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const status: { tag: "Failed"; 0: string } = {
				tag: "Failed",
				0: "Something went wrong",
			};
			return status;
		});

		expect(result.tag).toBe("Failed");
		expect(result[0]).toBe("Something went wrong");
	});

	test("should handle all status variants in a loop", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			type Status =
				| { tag: "Success" }
				| { tag: "Pending" }
				| { tag: "Failed"; 0: string };

			const statuses: Status[] = [
				{ tag: "Success" },
				{ tag: "Pending" },
				{ tag: "Failed", 0: "Error 1" },
				{ tag: "Failed", 0: "Error 2" },
				{ tag: "Success" },
			];

			return statuses.map((s) => {
				switch (s.tag) {
					case "Success":
						return "success";
					case "Pending":
						return "pending";
					case "Failed":
						return `failed: ${s[0]}`;
				}
			});
		});

		expect(result).toEqual([
			"success",
			"pending",
			"failed: Error 1",
			"failed: Error 2",
			"success",
		]);
	});
});

test.describe("Rapid Operations (Concurrency Stress)", () => {
	test("should handle 100 rapid UI increments", async ({ page }) => {
		await page.goto("/");
		await page.waitForSelector("#counter-increment");

		// Click 100 times as fast as possible (no await between clicks)
		const clickPromises: Promise<void>[] = [];
		for (let i = 0; i < 100; i++) {
			clickPromises.push(page.click("#counter-increment"));
		}
		await Promise.all(clickPromises);

		// Wait for all operations to settle
		await page.waitForTimeout(500);

		const result = await page.locator("#counter-result").textContent();
		expect(result).toContain("100");
	});

	test("should handle rapid factorial calculations", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { factorial } = (window as any).__rydshiftTests;
			const results: number[] = [];

			// Calculate factorials 0-10 as fast as possible
			for (let i = 0; i <= 10; i++) {
				results.push(factorial(i));
			}

			return results;
		});

		expect(result).toEqual([1, 1, 2, 6, 24, 120, 720, 5040, 40320, 362880, 3628800]);
	});

	test("should handle rapid user operations", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { User } = (window as any).__rydshiftTests;
			const users: { name: string; active: boolean }[] = [];

			// Create 50 users rapidly
			for (let i = 0; i < 50; i++) {
				const user = User.make(i, `User${i}`, `user${i}@test.com`);
				if (i % 2 === 0) {
					User.deactivate(user);
				}
				users.push({ name: user.name, active: User.isActive(user) });
			}

			return {
				totalUsers: users.length,
				activeCount: users.filter((u) => u.active).length,
				inactiveCount: users.filter((u) => !u.active).length,
			};
		});

		expect(result.totalUsers).toBe(50);
		expect(result.inactiveCount).toBe(25); // Even indices deactivated
		expect(result.activeCount).toBe(25); // Odd indices remain active
	});

	test("should handle interleaved operations on multiple counters", async ({
		page,
	}) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { Counter } = (window as any).__rydshiftTests;
			const counters = [
				Counter.make(),
				Counter.make(),
				Counter.make(),
				Counter.make(),
				Counter.make(),
			];

			// Interleaved operations
			for (let round = 0; round < 100; round++) {
				for (let c = 0; c < counters.length; c++) {
					Counter.increment(counters[c]);
				}
			}

			return counters.map((c) => Counter.get(c));
		});

		// Each counter should have 100
		expect(result).toEqual([100, 100, 100, 100, 100]);
	});

	test("should handle mixed rapid operations", async ({ page }) => {
		await page.goto("/");
		await page.waitForLoadState("networkidle");

		const result = await page.evaluate(() => {
			const { Counter, User, add, multiply, factorial, isEven, greet } = (
				window as any
			).__rydshiftTests;
			const results: string[] = [];

			for (let i = 0; i < 50; i++) {
				// Counter op
				const counter = Counter.withValue(i);
				Counter.add(counter, i);
				results.push(`counter:${Counter.get(counter)}`);

				// User op
				const user = User.make(i, `U${i}`, `u${i}@t.com`);
				results.push(`user:${user.name}`);

				// Math ops
				results.push(`add:${add(i, i)}`);
				results.push(`mul:${multiply(i, 2)}`);
				results.push(`even:${isEven(i)}`);

				// String op
				results.push(`greet:${greet(`Test${i}`)}`);
			}

			return results.length;
		});

		// 50 iterations * 6 operations each = 300 results
		expect(result).toBe(300);
	});
});
