/**
 * Playwright E2E tests for the Vanilla playground: long loops and rapid repeated operations.
 *
 * These tests verify that transpiled Rust code works correctly
 * when bundled for the browser and served by `index.ts`.
 */
import { test, expect } from "@playwright/test";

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
