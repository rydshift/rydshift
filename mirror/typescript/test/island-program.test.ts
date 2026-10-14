import { describe, expect, it } from "vitest";
import { call, claim, load } from "../src/island/island.ts";
import { PROBE, PROBE_KEY } from "./island-probe.ts";

// The program's island is the runtime's for as long as it runs, so these run in order.
describe("the island of a program", () => {
	it("is the binary's, and a library that loads its own after it gets the binary's", async () => {
		const binary = await claim(PROBE, PROBE_KEY);
		// The library's own island is never read: there is none at this address.
		const library = await load(new URL("no-such-island.wasm", PROBE), PROBE_KEY);
		expect(library.instance).toBe(binary.instance);
		expect(call(library, "probe_add", 40, 2)).toBe(42);
	});

	it("is claimed once", async () => {
		await expect(claim(PROBE, PROBE_KEY)).rejects.toThrow("a program has one island, and `probe` claimed it second");
	});
});
