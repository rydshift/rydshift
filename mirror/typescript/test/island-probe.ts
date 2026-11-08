import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { vi } from "vitest";
import { instantiate, Island } from "../src/island/island.ts";

/** A crate with islands written by hand, built for the island target by `build:island-probe`. */
export const PROBE: URL = process.env.RYDSHIFT_ISLAND_PROBE === undefined
	? new URL("../../../target/wasm64-wasip1/debug/mirror_island_probe.wasm", import.meta.url)
	: pathToFileURL(process.env.RYDSHIFT_ISLAND_PROBE);

/** The key the probe's crate exports its support under. */
export const PROBE_KEY = "probe";

export async function probe(): Promise<Island> {
	return new Island(await instantiate(readFileSync(PROBE)), PROBE_KEY);
}

/** What the program writes to its two streams while `run` runs. */
/** What the runtime handed a stream: its text, or its bytes as UTF-8. */
export function decoded(text: string | Uint8Array): string {
	return typeof text === "string" ? text : new TextDecoder().decode(text);
}

export function written(run: () => void): { output: string; errors: string } {
	const streams = { output: "", errors: "" };
	const output = vi.spyOn(process.stdout, "write").mockImplementation((text) => {
		streams.output += decoded(text);
		return true;
	});
	const errors = vi.spyOn(process.stderr, "write").mockImplementation((text) => {
		streams.errors += decoded(text);
		return true;
	});
	try {
		run();
	} finally {
		output.mockRestore();
		errors.mockRestore();
	}
	return streams;
}

/** What `run` throws. */
export function thrown(run: () => void): unknown {
	try {
		run();
	} catch (error) {
		return error;
	}
	throw new Error("nothing was thrown");
}
