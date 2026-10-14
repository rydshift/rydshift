import { pathToFileURL } from "node:url";
import { describe, expect, it } from "vitest";
import { call, claim, load } from "../src/island/island.ts";

/** A crate with islands written by hand, built for the island target by `build:island-probe`. */
const PROBE = process.env.RYDSHIFT_ISLAND_PROBE
	?? new URL("../../../target/wasm32-wasip1/debug/mirror_island_probe.wasm", import.meta.url);

const location = typeof PROBE === "string" ? pathToFileURL(PROBE) : PROBE;

// The program's island is the runtime's for as long as it runs, so these run in order.
describe("the island of a program", () => {
	it("is the binary's, and a library that loads its own after it gets the binary's", async () => {
		const binary = await claim(location, "probe");
		// The library's own island is never read: there is none at this address.
		const library = await load(new URL("no-such-island.wasm", location), "probe");
		expect(library.instance).toBe(binary.instance);
		expect(call(library, "probe_add", 40, 2)).toBe(42);
	});

	it("is claimed once", async () => {
		await expect(claim(location, "probe")).rejects.toThrow("a program has one island, and `probe` claimed it second");
	});
});
