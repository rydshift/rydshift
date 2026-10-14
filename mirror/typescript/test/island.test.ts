import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { describe, expect, it, vi } from "vitest";
import { writeStdout } from "../src/io/io.ts";
import { call, instantiate, load, type Island } from "../src/island/island.ts";
import { RustPanic } from "../src/lang/panic.ts";

/** A crate with islands written by hand, built for the island target by `build:island-probe`. */
const PROBE = process.env.RYDSHIFT_ISLAND_PROBE
	?? new URL("../../../target/wasm32-wasip1/debug/mirror_island_probe.wasm", import.meta.url);

function probe(): Promise<Island> {
	return instantiate(readFileSync(PROBE));
}

/** What the program writes to its two streams while `run` runs. */
function written(run: () => void): { output: string; errors: string } {
	const streams = { output: "", errors: "" };
	const output = vi.spyOn(process.stdout, "write").mockImplementation((text) => {
		streams.output += String(text);
		return true;
	});
	const errors = vi.spyOn(process.stderr, "write").mockImplementation((text) => {
		streams.errors += String(text);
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
function thrown(run: () => void): unknown {
	try {
		run();
	} catch (error) {
		return error;
	}
	throw new Error("nothing was thrown");
}

describe("an island", () => {
	it("is loaded from the address of its file", async () => {
		const island = await load(typeof PROBE === "string" ? pathToFileURL(PROBE) : PROBE);
		expect(call(island, "probe_add", 40, 2)).toBe(42);
	});

	it("is not loaded from an address nothing answers at", async () => {
		const missing = new URL("no-such-island.wasm", pathToFileURL(`${import.meta.dirname}/`));
		await expect(load(missing)).rejects.toThrow();
	});

	it("gives back what a call returns, at every width", async () => {
		const island = await probe();
		expect(call(island, "probe_add", 40, 2)).toBe(42);
		expect(call(island, "probe_negate_wide", 2n ** 62n)).toBe(-(2n ** 62n));
		expect(call(island, "probe_halve", 5)).toBe(2.5);
	});

	it("throws a panic as the panic it is, with its message", async () => {
		const island = await probe();
		const panic = written(() => {
			const error = thrown(() => call(island, "probe_divide", 1, 0));
			expect(error).toBeInstanceOf(RustPanic);
			expect(error).toHaveProperty("message", "attempt to divide by zero");
		});
		// The island reports the panic to its caller and prints nothing of it itself.
		expect(panic.errors).toBe("");
	});

	it("unwinds through the island on a panic and stays usable", async () => {
		const island = await probe();
		written(() => {
			expect(call(island, "probe_dropped")).toBe(0);
			expect(() => call(island, "probe_divide", 1, 0)).toThrow(RustPanic);
			expect(call(island, "probe_dropped")).toBe(1);
			expect(() => call(island, "probe_divide", 9, 0)).toThrow(RustPanic);
			expect(call(island, "probe_dropped")).toBe(2);
			expect(call(island, "probe_divide", 9, 3)).toBe(3);
			expect(call(island, "probe_dropped")).toBe(3);
		});
	});

	it("carries a message that is not ASCII whole", async () => {
		const island = await probe();
		expect(thrown(() => call(island, "probe_refuse", 7))).toHaveProperty(
			"message",
			"la largeur 7 est refus\u00e9e \u2192 non",
		);
	});

	it("writes where the program writes, in the order things were written", async () => {
		const island = await probe();
		const streams = written(() => {
			writeStdout("a ");
			call(island, "probe_say", 3);
			writeStdout(" c\n");
		});
		expect(streams.output).toBe("a out 3 c\n");
		expect(streams.errors).toBe("err 3");
	});

	it("puts together a character written in two parts", async () => {
		const island = await probe();
		const streams = written(() => expect(call(island, "probe_split_character")).toBe(0));
		expect(streams.output).toBe("\u00e9\n");
	});

	it("fails a call that wrote what is not text, and not as a panic", async () => {
		const island = await probe();
		const error = thrown(() => call(island, "probe_write_invalid"));
		expect(error).toBeInstanceOf(Error);
		expect(error).not.toBeInstanceOf(RustPanic);
		expect(error).toHaveProperty("message", expect.stringContaining("could not flush stdout"));
	});

	it("hands its caller what the program's own output threw", async () => {
		const island = await probe();
		const gone = new Error("the output is gone");
		const errors = vi.spyOn(process.stderr, "write").mockImplementation(() => {
			throw gone;
		});
		try {
			expect(thrown(() => call(island, "probe_say", 5))).toBe(gone);
		} finally {
			errors.mockRestore();
		}
		// What the island left waiting on standard output is still the program's to finish.
		expect(written(() => writeStdout("\n")).output).toBe("out 5\n");
	});

	it("says which function it does not have", async () => {
		const island = await probe();
		expect(() => call(island, "probe_absent")).toThrow("the island has no function `probe_absent`");
	});
});
