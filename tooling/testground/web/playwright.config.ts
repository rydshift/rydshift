import { defineConfig, devices } from "@playwright/test";
import { webPort } from "./port.ts";
import { webkitLaunch } from "./webkit-launch.ts";

const PAGE = `http://localhost:${webPort()}`;

export default defineConfig({
	testDir: "./e2e",
	fullyParallel: true,
	forbidOnly: true,
	reporter: "list",
	use: {
		baseURL: PAGE,
		trace: "retain-on-failure",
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
			use: { ...devices["Desktop Safari"], launchOptions: webkitLaunch() },
		},
	],
	webServer: {
		command: "deno run -A index.ts",
		url: PAGE,
		reuseExistingServer: true,
		timeout: 120 * 1000,
	},
});
