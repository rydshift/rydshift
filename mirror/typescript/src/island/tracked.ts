import type { Location } from "../lang/location.ts";

/** Where the program called each `#[track_caller]` island function whose call is running. */
const sites: Location[] = [];

/**
 * Runs `call`, the call of an island function that tracks its caller, which the program made at
 * `at`: a panic the island locates at its own call of the function began there.
 */
export function tracked<T>(at: Location, call: () => T): T {
	sites.push(at);
	try {
		return call();
	} finally {
		sites.pop();
	}
}

/** Where the program called the innermost tracked island function whose call is running. */
export function trackedSite(): Location | undefined {
	return sites.at(-1);
}
