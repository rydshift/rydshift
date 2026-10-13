/**
 * Playwright E2E tests for the Vanilla playground: the page and its controls.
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
