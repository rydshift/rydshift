/**
 * Playwright E2E tests for the Vanilla playground: string edge cases.
 *
 * These tests verify that transpiled Rust code works correctly
 * when bundled for the browser and served by `index.ts`.
 */
import { test, expect } from "@playwright/test";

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
