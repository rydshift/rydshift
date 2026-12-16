import { describe, expect, it } from "vitest";
import { Formatter, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import { finish as finishHasher, writeIsize } from "../src/hash/hash.ts";
import { DefaultHasher } from "../src/hash/sip.ts";
import { DebugStderr, DebugStderrLock, DebugStdout, DebugStdoutLock } from "../src/io/streams.ts";
import { layoutOfValue } from "../src/lang/dyn.ts";
import type { Debug, Display } from "../src/lang/traits.ts";
import { HashIntErrorKind, kindOf, ParseIntError } from "../src/num/integer/errors.ts";
import { DebugLayoutError, DisplayLayoutError, PartialEqLayoutError } from "../src/slice/sort/layout-debug.ts";
import type { SortLayout } from "../src/slice/sort/layout.ts";
import { measuring } from "../src/slice/sort/measure.ts";
import { fromSizeAlign } from "../src/slice/sort/rust-layout.ts";
import { SliceMut } from "../src/vec/slice-mut.ts";

function written<T>(value: T, record: Debug<T> | Display<T>, alternate = false): string {
	const formatter = new Formatter({ ...new Formatter().spec, alternate });
	record.fmt(value, formatter);
	return toStringFormatter(formatter);
}

const unsized: SortLayout = {
	size: 0,
	align: 1,
	copy: false,
	freeze: true,
	dropFree: true,
	name: "Wrap<dyn Debug>",
	identity: null,
};

// Each case is a value rustc measures with `size_of_val` and `align_of_val`, on a 64-bit target.
describe("the measure of a value of an unsized type generic code is handed", () => {
	it("lays an object's layout after the fields before it", () => {
		// `Wrap { turns: u8, value: dyn Debug }` made of a `u64`.
		const measure = measuring(["value"], [[1, 1, 0]], "object");
		expect(measure({ turns: 1, value: { layout: { size: 8, align: 8 } } })).toEqual({ size: 16, align: 8 });
		expect(layoutOfValue({ ...unsized, measure }, { turns: 1, value: { layout: { size: 1, align: 1 } } }))
			.toMatchObject({ size: 2, align: 1, name: "Wrap<dyn Debug>" });
	});

	it("counts a slice's elements, a view of an array too", () => {
		// `Wrap { turns: u8, value: [u32] }` of three, and of two through a view.
		const measure = measuring(["value"], [[1, 1, 0]], { size: 4, align: 4 });
		expect(measure({ turns: 1, value: [1, 2, 3] })).toEqual({ size: 16, align: 4 });
		expect(measure({ turns: 1, value: new SliceMut([1, 2, 3], 1, 3) })).toEqual({ size: 12, align: 4 });
	});

	it("reads text and bytes by their length, and a tuple by its position", () => {
		expect(measuring([], [], "text")("héllo")).toEqual({ size: 6, align: 1 });
		expect(measuring([], [], "bytes")([104, 105])).toEqual({ size: 2, align: 1 });
		// `(u16, Wrap<str>)`, its tail `Wrap`'s, through a cell that holds it as itself.
		const nested = measuring([1, null, "value"], [[2, 2, 0], [1, 1, 0]], "text");
		expect(nested([7, { turns: 1, value: "abc" }])).toEqual({ size: 6, align: 2 });
	});

	it("refuses a value without the part its type holds", () => {
		expect(() => measuring(["value"], [], "object")(3)).toThrow("without the part its type holds");
		expect(() => measuring([], [], "object")({})).toThrow("without the layout it was made of");
	});
});

describe("Layout::from_size_align", () => {
	it("refuses an alignment not a power of two and a size past isize::MAX rounded up", () => {
		expect(fromSizeAlign(8, 0)).toEqual({ ok: false, error: undefined });
		expect(fromSizeAlign(8, 3)).toEqual({ ok: false, error: undefined });
		expect(fromSizeAlign(9223372036854775807n, 1)).toEqual({ ok: true, value: { size: 9223372036854775807n, align: 1 } });
		expect(fromSizeAlign(9223372036854775800n, 8)).toEqual({ ok: true, value: { size: 9223372036854775800n, align: 8 } });
		expect(fromSizeAlign(9223372036854775801n, 8)).toEqual({ ok: false, error: undefined });
		expect(fromSizeAlign(18446744073709551615n, 1)).toEqual({ ok: false, error: undefined });
		expect(fromSizeAlign(12, 4)).toEqual({ ok: true, value: { size: 12, align: 4 } });
	});

	it("writes its error as Rust does", () => {
		expect(written(undefined, DebugLayoutError)).toBe("LayoutError");
		expect(written(undefined, DisplayLayoutError)).toBe("invalid parameters to Layout::from_size_align");
		expect(PartialEqLayoutError.eq(undefined, undefined)).toBe(true);
	});
});

describe("IntErrorKind", () => {
	it("hashes a kind as its discriminant", () => {
		const hashed = new DefaultHasher();
		HashIntErrorKind.hash("NegOverflow", hashed);
		const expected = new DefaultHasher();
		writeIsize(expected, 3);
		expect(finishHasher(hashed)).toBe(finishHasher(expected));
		expect(kindOf(new ParseIntError("Zero"))).toBe("Zero");
	});
});

describe("the standard streams' Debug", () => {
	it("writes each as a struct of no fields shown", () => {
		expect(written(undefined, DebugStdout)).toBe("Stdout { .. }");
		expect(written(undefined, DebugStderrLock)).toBe("StderrLock { .. }");
		expect(written(undefined, DebugStdoutLock, true)).toBe("StdoutLock { .. }");
		expect(written(undefined, DebugStderr)).toBe("Stderr { .. }");
	});
});
