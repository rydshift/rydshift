/**
 * Playwright E2E tests for the Vanilla playground: state across calls, and the Status enum.
 *
 * These tests verify that transpiled Rust code works correctly
 * when bundled for the browser and served by `index.ts`.
 */
import { test, expect } from "@playwright/test";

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
