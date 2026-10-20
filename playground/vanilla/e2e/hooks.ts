/**
 * What the specs that call the generated functions from JavaScript stand on: the functions the
 * page's script hands over, and a page opened once it has.
 */
import type { Page } from "@playwright/test";
import type { add, byteAt, byteCounts, checksum, Counter, factorial, greet, isEven, multiply, User } from "../generated/index.ts";

/** How a self-test of the page's script ended. */
type Outcome = { readonly name: string; readonly passed: boolean; readonly reason?: string };

/** What running a function gave, or what it threw. */
type Attempt = { readonly value: unknown } | { readonly name: string; readonly message: string } | { readonly thrown: string };

declare global {
	interface Window {
		/** The generated functions, which `public/app.js` hands over once the module has loaded. */
		__rydshiftTests: {
			User: typeof User;
			Counter: typeof Counter;
			add: typeof add;
			multiply: typeof multiply;
			factorial: typeof factorial;
			isEven: typeof isEven;
			greet: typeof greet;
			checksum: typeof checksum;
			byteAt: typeof byteAt;
			byteCounts: typeof byteCounts;
			runTests: () => { outcomes: Outcome[]; passed: number; failed: number };
		};
		/** What `run` gave, or the name and message of the error it threw. */
		__attempt: (run: () => unknown) => Attempt;
	}
}

/** Opens the page, and waits until its script has handed over the generated functions. */
export async function openPage(page: Page): Promise<void> {
	await page.addInitScript(() => {
		window.__attempt = (run) => {
			try {
				return { value: run() };
			} catch (error) {
				return error instanceof Error ? { name: error.name, message: error.message } : { thrown: String(error) };
			}
		};
	});
	await page.goto("/");
	await page.waitForFunction(() => "__rydshiftTests" in window);
}
