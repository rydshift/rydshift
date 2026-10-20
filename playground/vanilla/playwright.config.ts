import { defineConfig, devices } from "@playwright/test";
import { playgroundPort } from "./port.ts";

const PLAYGROUND = `http://localhost:${playgroundPort()}`;

export default defineConfig({
	testDir: "./e2e",
	fullyParallel: true,
	forbidOnly: !!process.env.CI,
	retries: process.env.CI ? 2 : 0,
	workers: process.env.CI ? 1 : undefined,
	reporter: "html",
	use: {
		baseURL: PLAYGROUND,
		trace: "on-first-retry",
	},
	projects: [
		{
			name: "chromium",
			use: { ...devices["Desktop Chrome"] },
		},
		{
			name: "firefox",
			use: { ...devices["Desktop Firefox"] },
		},
		{
			name: "webkit",
			use: { ...devices["Desktop Safari"] },
		},
	],
	webServer: {
		command: "deno run -A --watch index.ts",
		url: PLAYGROUND,
		reuseExistingServer: !process.env.CI,
		timeout: 120 * 1000,
	},
});
