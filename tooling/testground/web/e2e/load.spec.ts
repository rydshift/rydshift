/**
 * The page loads: the bundle, the runtime it imports as a package, the island and the workers
 * start, and nothing reports an error.
 */
import { expect, test } from "@playwright/test";
import { openPage } from "./hooks.ts";

test("loads with no console errors", async ({ page }) => {
	const errors: string[] = [];
	page.on("console", (message) => {
		if (message.type() === "error") errors.push(message.text());
	});
	page.on("pageerror", (error) => errors.push(error.message));

	await openPage(page);
	await expect(page).toHaveTitle("Rydshift web testground");
	await expect(page.locator("#test-results")).toContainText("0 failed");
	expect(errors).toEqual([]);
});
