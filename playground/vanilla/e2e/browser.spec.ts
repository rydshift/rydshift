/**
 * Playwright E2E tests for the vanilla playground's Browser card: the page wired by the Rust
 * crate through `rydshift::web`, its listeners, timers, fetch, storage and feature detection.
 */
import { expect, test } from "@playwright/test";
import { openPage } from "./hooks.ts";

test.describe("Browser card", () => {
	test("a listener counts clicks until its guard is dropped", async ({ page }) => {
		await openPage(page);
		await page.locator("#ping").click();
		await page.locator("#ping").click();
		await expect(page.locator("#ping-result")).toHaveText("Pings: 2");

		await page.locator("#ping-detach").click();
		await expect(page.locator("#ping-status")).toHaveText("Listener removed");
		await page.locator("#ping").click();
		// A click handled after the ping's shows the ping's click was handled too.
		await page.locator("#counter-increment").click();
		await expect(page.locator("#counter-result")).toHaveText("Counter: 1");
		await expect(page.locator("#ping-result")).toHaveText("Pings: 2");
	});

	test("a timeout fires, and dropping its guard cancels it", async ({ page }) => {
		await openPage(page);
		await page.locator("#timer-start").click();
		await expect(page.locator("#timer-result")).toHaveText("Timer: fired");

		await page.locator("#timer-start").click();
		await page.locator("#timer-cancel").click();
		await expect(page.locator("#timer-result")).toHaveText("Timer: cancelled");
		// Past the timer's 200 milliseconds, it has still not fired.
		await page.waitForTimeout(600);
		await expect(page.locator("#timer-result")).toHaveText("Timer: cancelled");
	});

	test("fetch is awaited in a task on the event loop", async ({ page }) => {
		await openPage(page);
		await page.locator("#fetch-run").click();
		await expect(page.locator("#fetch-result")).toHaveText(
			'Fetched 200: {"status":"ok","message":"API is working"}',
		);
	});

	test("a crate's async fn gives the page's script a promise", async ({ page }) => {
		await openPage(page);
		await page.locator("#promise-run").click();
		await expect(page.locator("#promise-result")).toHaveText(
			'Awaited: {"status":"ok","message":"API is working"}',
		);
		await page.locator("#promise-method").click();
		await expect(page.locator("#promise-result")).toHaveText(
			'Promise: 7 with {"status":"ok","message":"API is working"}',
		);
	});

	test("a note is kept in storage across a reload", async ({ page }) => {
		await page.goto("/");
		await expect(page.locator("#note-result")).toHaveText("Saved: nothing");
		await page.locator("#note").fill("remember this");
		await page.locator("#note-save").click();
		await expect(page.locator("#note-result")).toHaveText("Saved: remember this");

		await page.reload();
		await expect(page.locator("#note-result")).toHaveText("Saved: remember this");

		await page.locator("#note-clear").click();
		await expect(page.locator("#note-result")).toHaveText("Saved: nothing");
		await page.reload();
		await expect(page.locator("#note-result")).toHaveText("Saved: nothing");
	});

	test("an exception the platform throws is an error the program handles", async ({ page }) => {
		await openPage(page);
		await page.locator("#tag-create").click();
		await expect(page.locator("#tag-result")).toHaveText("Created <li>");
		await expect(page.locator("#tag-list li")).toHaveText("A <li> made by Rust");

		await page.locator("#tag-name").fill("not a name");
		await page.locator("#tag-create").click();
		await expect(page.locator("#tag-result")).toHaveText("Error: InvalidCharacterError is not an element's name");
		await expect(page.locator("#tag-list li")).toHaveCount(1);
	});

	test("a feature is usable where the engine ships it, and its fallback runs elsewhere", async ({ page, browserName }) => {
		await page.goto("/");
		// EyeDropper ships in Blink alone.
		if (browserName === "chromium") {
			await expect(page.locator("#eye-dropper-result")).toHaveText("EyeDropper: available");
			await expect(page.locator("#pick-color")).toBeEnabled();
		} else {
			await expect(page.locator("#eye-dropper-result")).toHaveText("EyeDropper: missing");
			await expect(page.locator("#pick-color")).toBeDisabled();
		}
		// Web Share ships in every engine, on some platforms only.
		const shares = await page.evaluate(() => "share" in navigator);
		await expect(page.locator("#share-result")).toHaveText(shares ? "Web Share: available" : "Web Share: missing");
		await expect(page.locator("#share")).toBeEnabled({ enabled: shares });
	});

	test("an option only some engines read is detected without running the operation", async ({ page, browserName }) => {
		await page.goto("/");
		// browser-compat-data: `CSSStyleSheet`'s `baseURL` in Gecko and WebKit, `animate`'s
		// `rangeStart` in Blink and WebKit. Detecting either makes nothing: no animation runs.
		const baseUrl = browserName === "chromium" ? "not taken" : "taken";
		const rangeStart = browserName === "firefox" ? "not taken" : "taken";
		await expect(page.locator("#options-result")).toHaveText(`baseURL: ${baseUrl}, rangeStart: ${rangeStart}, animations: 0`);
	});

	test("a worker runs a function of the crate, with messages both ways", async ({ page }) => {
		await openPage(page);
		await page.locator("#worker-text").fill("rust in a worker now");
		await page.locator("#worker-count").click();
		await expect(page.locator("#worker-result")).toHaveText("Worker counted 5 words");

		await page.locator("#worker-text").fill("again");
		await page.locator("#worker-count").click();
		await expect(page.locator("#worker-result")).toHaveText("Worker counted 1 word");
	});

	test("a worker's messages are copies its side goes on changing as the original would be", async ({ page }) => {
		await openPage(page);
		await page.locator("#ledger-send").click();
		await expect(page.locator("#ledger-result")).toHaveText(
			"3 shelves, 4 items, gears at 9,9: true; keys a,b,c; queue [0, 1, 3]; seen 2: true; top Some(10); hits 3; notes noted!; span empty true; limit <7; label docks; waited 2s; order Greater; corners 3 from Some(Point { x: -1, y: 0 }); shape circle of radius 1.5",
		);
	});

	test("a worker is sent iterators part way along, the functions they call and a closure", async ({ page }) => {
		await openPage(page);
		await page.locator("#crossing-send").click();
		await expect(page.locator("#crossing-result")).toHaveText(
			'mapped [6, 9, 12]; filtered [10, 15, 20]; powers [2, 4, 8, 16, 32, 64]; escaped \\tb\\"c; components srv|data|archive.tar; difference [3, 5]; wrapped Some(7); lazy made lazily; chunks [[3, 4], [5, 6]] [7]; words ["beta", "gamma", "delta"]; scaled 42; doubled 42 true; offset 15; squared 81',
		);
	});

	test("a panic in a handler is reported and ends the program", async ({ page }) => {
		const logged: string[] = [];
		page.on("console", (message) => {
			if (message.type() === "error") logged.push(message.text());
		});
		await openPage(page);
		await page.locator("#counter-increment").click();
		await expect(page.locator("#counter-result")).toHaveText("Counter: 1");

		await page.locator("#panic-button").click();
		await expect.poll(() => logged.join("\n")).toContain("the panic button was pressed");

		// The program has ended: no handler runs Rust code again.
		await page.locator("#counter-increment").click();
		await page.locator("#ping").click();
		await expect(page.locator("#counter-result")).toHaveText("Counter: 1");
		await expect(page.locator("#ping-result")).toHaveText("Pings: 0");
	});
});
