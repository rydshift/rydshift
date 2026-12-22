import { pathToFileURL } from "node:url";
import { describe, expect, it, vi } from "vitest";
import { writeStdout } from "../src/io/streams.ts";
import { bool, f32, f64, u16, u32, u8 } from "../src/island/codec.ts";
import { begin, call, type Island, load, send, sendChanging } from "../src/island/island.ts";
import { finish, of, option, readVariant, type Wire, writeVariant } from "../src/island/wire.ts";
import { ownedVec, vec } from "../src/island/runs.ts";
import { string, text } from "../src/island/text-wire.ts";
import type { OptionType } from "../src/option/index.ts";
import { RustPanic } from "../src/lang/panic.ts";
import { PROBE, PROBE_KEY, probe, thrown, written } from "./island-probe.ts";

/** Megabytes cross one byte at a time into a debug build of the probe, which takes seconds. */
const GROWING_TIMEOUT = 30_000;

describe("an island", () => {
	it("is loaded from the address of its file", async () => {
		const island = await load(PROBE, PROBE_KEY);
		expect(call(island, "probe_add", 40, 2)).toBe(42);
	});

	it("is one instance for every crate that loads it at one address", async () => {
		const library = await load(PROBE, PROBE_KEY);
		const dependency = await load(PROBE, "lib:dependency");
		expect(dependency.instance).toBe(library.instance);
		expect(dependency.key).toBe("lib:dependency");
	});

	it("is not loaded from an address nothing answers at", async () => {
		const missing = new URL("no-such-island.wasm", pathToFileURL(`${import.meta.dirname}/`));
		await expect(load(missing, PROBE_KEY)).rejects.toThrow();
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

	it("ends the program when it traps, as Rust aborts, with nothing dropped", async () => {
		const island = await probe();
		const aborted = vi.spyOn(process, "abort").mockImplementation(() => {
			throw new Error("the process aborted");
		});
		const streams = written(() => {
			expect(() => call(island, "probe_abort")).toThrow("the process aborted");
		});
		expect(aborted).toHaveBeenCalledTimes(1);
		aborted.mockRestore();
		expect(streams).toStrictEqual({ output: "", errors: "" });
		expect(call(island, "probe_dropped")).toBe(0);
	});

	it("carries a message that is not ASCII whole", async () => {
		const island = await probe();
		expect(thrown(() => call(island, "probe_refuse", 7))).toHaveProperty(
			"message",
			"la largeur 7 est refus\u00e9e \u2192 non",
		);
	});

	it("leaves a panic begun at a tracked call where the program called, which the island does not know", async () => {
		const island = await probe();
		expect(call(island, "probe_tracked", 4)).toBe(4);
		const panic = thrown(() => call(island, "probe_tracked", 12));
		expect(panic).toBeInstanceOf(RustPanic);
		expect(panic).toHaveProperty("message", "12 is too large");
		expect(panic).toHaveProperty("location", undefined);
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

type Row = [string, number[], OptionType<boolean>];

const row: Wire<Row> = of<Row>({
	encode(writer, value) {
		string.encode(writer, value[0]);
		ownedVec(u16).encode(writer, value[1]);
		option(bool).encode(writer, value[2]);
	},
	decode: (reader) => [string.decode(reader), ownedVec(u16).decode(reader), option(bool).decode(reader)],
});

describe("a call into an island whose values cross as bytes", () => {
	it("hands the island its arguments and reads its answer", async () => {
		const island = await probe();
		const writer = begin();
		for (const byte of [1, 2, 3]) u8.encode(writer, byte);
		const answer = send(island, "probe_reverse", writer);
		expect(Array.from(answer.bytes)).toStrictEqual([3, 2, 1]);
	});

	it("crosses values the island's own half of the codec reads and writes", async () => {
		const island = await probe();
		const rows: Row[] = [["caf\u{E9}", [1, 65535], true], ["", [], null], ["\u{1F600}", [7], false]];
		const writer = begin();
		ownedVec(row).encode(writer, rows);
		const answer = send(island, "probe_describe", writer);
		expect(ownedVec(string).decode(answer)).toStrictEqual([
			"caf\u{E9}: [1, 65535] Some(true)",
			": [] None",
			"\u{1F600}: [7] Some(false)",
		]);
		expect(ownedVec(row).decode(answer)).toStrictEqual([
			["CAF\u{C9}", [2, 65534], true],
			["", [], null],
			["\u{1F600}", [14], false],
		]);
		finish(answer);
	});

	it("reads an answer the island had to grow its memory for", async () => {
		const island = await probe();
		const before = island.instance.memory.buffer.byteLength;
		const count = 3 * 1024 * 1024;
		const writer = begin();
		u32.encode(writer, count);
		const answer = send(island, "probe_fill", writer);
		expect(island.instance.memory.buffer.byteLength).toBeGreaterThan(before);
		expect(answer.bytes.length).toBe(count);
		expect(answer.bytes[0]).toBe(0);
		expect(answer.bytes[250]).toBe(250);
		expect(answer.bytes[251]).toBe(0);
		expect(answer.bytes[count - 1]).toBe((count - 1) % 251);
	}, GROWING_TIMEOUT);

	it("hands over arguments the island has to grow its memory for", async () => {
		const island = await probe();
		const before = island.instance.memory.buffer.byteLength;
		const length = 3 * 1024 * 1024;
		const writer = begin();
		for (let index = 0; index < length; index += 1) u8.encode(writer, index % 256);
		const answer = send(island, "probe_reverse", writer);
		expect(island.instance.memory.buffer.byteLength).toBeGreaterThan(before);
		expect(answer.bytes.length).toBe(length);
		expect(answer.bytes[0]).toBe((length - 1) % 256);
		expect(answer.bytes[length - 1]).toBe(0);
	}, GROWING_TIMEOUT);

	it("is a failure and no panic when the island cannot read its arguments", async () => {
		const island = await probe();
		const refused = thrown(() => send(island, "probe_refuse_bytes", begin()));
		expect(refused).not.toBeInstanceOf(RustPanic);
		expect(refused).toHaveProperty("message", "the probe reads none of its 0 bytes");
		const malformed = thrown(() => send(island, "probe_fill", begin()));
		expect(malformed).not.toBeInstanceOf(RustPanic);
		expect(malformed).toHaveProperty("message", "the island was handed arguments it cannot read: the bytes end inside a value");
	});

	it("throws a panic as the panic it is, and the island answers again after it", async () => {
		const island = await probe();
		const streams = written(() => {
			const panic = thrown(() => send(island, "probe_divide_bytes", begin()));
			expect(panic).toBeInstanceOf(RustPanic);
			expect(panic).toHaveProperty("message", "attempt to divide by zero");
		});
		expect(streams.output).toBe("guard dropped\n");
		const writer = begin();
		u8.encode(writer, 9);
		expect(Array.from(send(island, "probe_divide_bytes", writer).bytes)).toStrictEqual([1, 100]);
	});
});

type Shape =
	| "Empty"
	| { readonly tag: "Circle"; 0: number }
	| { readonly tag: "Rectangle"; width: number; height: number };

/** The codec of an enum as the compiler writes one: the variant's number, then its fields. */
const shape: Wire<Shape> = of<Shape>({
	encode(writer, value) {
		if (value === "Empty") {
			writeVariant(writer, 0);
		} else if (value.tag === "Circle") {
			writeVariant(writer, 1);
			f64.encode(writer, value[0]);
		} else {
			writeVariant(writer, 2);
			f32.encode(writer, value.width);
			f32.encode(writer, value.height);
		}
	},
	decode(reader) {
		const variant = readVariant(reader);
		if (variant === 0) return "Empty";
		if (variant === 1) return { tag: "Circle", 0: f64.decode(reader) };
		if (variant === 2) return { tag: "Rectangle", width: f32.decode(reader), height: f32.decode(reader) };
		throw new Error(`the island's answer names variant ${variant} of an enum that has three`);
	},
});

describe("an enum that crosses to an island", () => {
	it("is the number of its variant and the variant's fields", async () => {
		const island = await probe();
		const writer = begin();
		ownedVec(shape).encode(writer, ["Empty", { tag: "Circle", 0: 1.5 }, { tag: "Rectangle", width: 2, height: 0.5 }]);
		f32.encode(writer, 4);
		const answer = send(island, "probe_scale", writer);
		expect(ownedVec(shape).decode(answer)).toStrictEqual([
			"Empty",
			{ tag: "Circle", 0: 6 },
			{ tag: "Rectangle", width: 8, height: 2 },
		]);
		finish(answer);
	});

	it("is refused by the island when it names a variant the enum does not have", async () => {
		const island = await probe();
		const writer = begin();
		u32.encode(writer, 1);
		writeVariant(writer, 9);
		const refused = thrown(() => send(island, "probe_scale", writer));
		expect(refused).not.toBeInstanceOf(RustPanic);
		expect(refused).toHaveProperty("message", "the island was handed arguments it cannot read: the enum has no variant 9");
	});
});

describe("a call that lends an island what it borrows", () => {
	it("hands over each value the parameter borrows, however the parameter borrows it", async () => {
		const island = await probe();
		const place: Wire<[string, number]> = of<[string, number]>({
			encode(writer, value) {
				text.encode(writer, value[0]);
				u8.encode(writer, value[1]);
			},
			decode: (reader) => [text.decode(reader), u8.decode(reader)],
		});
		const labelled = (name: string, numbers: number[], marked: OptionType<boolean>, at: [string, number]): string => {
			const writer = begin();
			text.encode(writer, name);
			vec(u16).encode(writer, numbers);
			option(bool).encode(writer, marked);
			place.encode(writer, at);
			const answer = send(island, "probe_label", writer);
			const value = string.decode(answer);
			finish(answer);
			return value;
		};
		expect(labelled("caf\u{E9}", [1, 2], true, ["here", 7])).toBe("caf\u{E9} [1, 2] Some(true) (\"here\", 7)");
		expect(labelled("", [], null, ["", 0])).toBe(" [] None (\"\", 0)");
	});
});

describe("a call that lends an island a struct or an enum that borrows", () => {
	it("hands over what each field borrows, and the variant", async () => {
		const island = await probe();
		const writeRules = (writer: ReturnType<typeof begin>, names: number[], message: OptionType<string>): void => {
			vec(u16).encode(writer, names);
			option(text).encode(writer, message);
		};
		const described = (named: OptionType<[string, number[], OptionType<string>]>, names: number[], message: OptionType<string>): string => {
			const writer = begin();
			if (named === null) {
				writeVariant(writer, 0);
			} else {
				writeVariant(writer, 1);
				text.encode(writer, named[0]);
				writeRules(writer, named[1], named[2]);
			}
			writeRules(writer, names, message);
			const answer = send(island, "probe_described", writer);
			const value = string.decode(answer);
			finish(answer);
			return value;
		};
		expect(described(["n\u{E9}", [1, 2], "m"], [], null)).toBe(
			"Named(\"n\u{E9}\", Rules { names: [1, 2], message: Some(\"m\") }) Rules { names: [], message: None }",
		);
		expect(described(null, [3], "x")).toBe("Empty Rules { names: [3], message: Some(\"x\") }");
	});
});

describe("a call that lends an island a value to change", () => {
	/** `push_checked` of the probe, as the compiler binds it. */
	function pushChecked(island: Island, numbers: number[], value: number, name: string): number {
		const writer = begin();
		ownedVec(u8).encode(writer, numbers);
		u8.encode(writer, value);
		text.encode(writer, name);
		const answer = sendChanging(island, "probe_push_checked", writer, (changed) => {
			const back = ownedVec(u8).decode(changed);
			numbers.length = 0;
			numbers.push(...back);
		});
		const length = u32.decode(answer);
		finish(answer);
		return length;
	}

	it("changes what was lent, and gives the function's answer after it", async () => {
		const island = await probe();
		const numbers = [1, 2];
		expect(pushChecked(island, numbers, 3, "three")).toBe(3);
		expect(numbers).toStrictEqual([1, 2, 3]);
		expect(pushChecked(island, numbers, 4, "four")).toBe(4);
		expect(numbers).toStrictEqual([1, 2, 3, 4]);
	});

	it("changes what was lent when the function panics after changing it", async () => {
		const island = await probe();
		const numbers = [1];
		const panic = thrown(() => pushChecked(island, numbers, 200, "caf\u{E9}"));
		expect(panic).toBeInstanceOf(RustPanic);
		expect(panic).toHaveProperty("message", "caf\u{E9} is too large at 200");
		expect(numbers).toStrictEqual([1, 200]);
		// The island answers again after it.
		expect(pushChecked(island, numbers, 5, "five")).toBe(3);
		expect(numbers).toStrictEqual([1, 200, 5]);
	});

	it("leaves what was lent alone when the island could not read its arguments", async () => {
		const island = await probe();
		let read = false;
		const failure = thrown(() => sendChanging(island, "probe_push_checked", begin(), () => {
			read = true;
		}));
		expect(failure).not.toBeInstanceOf(RustPanic);
		expect(failure).toHaveProperty("message", "the island was handed arguments it cannot read: the bytes end inside a value");
		expect(read).toBe(false);
	});

	it("changes a slice in place", async () => {
		const island = await probe();
		const writer = begin();
		vec(u16).encode(writer, [1, 2, 3]);
		let back: number[] = [];
		const answer = sendChanging(island, "probe_reverse_lent", writer, (changed) => {
			back = vec(u16).decode(changed);
		});
		finish(answer);
		expect(back).toStrictEqual([3, 2, 1]);
	});
});
