import { describe, expect, it } from "vitest";
import { RustPanic } from "../src/lang/panic.ts";
import type { DynType as DynValue } from "../src/lang/index.ts";
import type { Debug } from "../src/lang/traits.ts";
import { UNREAD_IDENTITY } from "./layouts.ts";
import {
	Formatter,
	type FormatSpec,
	debugHex as debugHexFormatter,
	pad as padFormatter,
	toString as toStringFormatter,
	writeStrFormatter,
} from "../src/fmt/fmt.ts";
import {
	arg,
	compose,
	count,
	type PlaceholderSpec,
} from "../src/fmt/arguments.ts";
import {
	debugList as debugListFormatter,
	debugStruct as debugStructFormatter,
	debugStructField1Finish as debugStructField1FinishFormatter,
	entriesDebugList,
	fieldDebugStruct,
	finishDebugList,
	finishDebugStruct,
} from "../src/fmt/builders.ts";
import { assertFailed, format } from "../src/fmt/text.ts";
import { Dyn, Str, I32 } from "../src/index.ts";
import { newRc } from "../src/rc/rc.ts";
import { fromKind, getMut, getRef, type IoError, textError } from "../src/io/error.ts";
import { ref } from "../src/lang/ref.ts";

const baseSpec: FormatSpec = {
	fill: " ", align: null, sign: null, alternate: false, zeroPad: false,
	width: null, precision: null, debugHex: null,
};

function placeholder(overrides: Partial<PlaceholderSpec> = {}): PlaceholderSpec {
	return {
		arg: 0, fill: " ", align: null, sign: null, alternate: false, zeroPad: false,
		width: null, precision: null, debugHex: null, ...overrides,
	};
}

describe("trait objects", () => {
	it("tells a dyn Any's value apart by the identity of its type", () => {
		const object = { data: 41, layout: undefined, vtable: { typeId: "u32" } };
		expect(Dyn.holds<number>(object.data, object.vtable, "u32")).toBe(true);
		expect(Dyn.holds<string>(object.data, object.vtable, "String")).toBe(false);
	});

	it("borrows a dyn Any's value-like value mutably, writing into the object", () => {
		const object = { data: 41, layout: undefined, vtable: { typeId: "u32" } };
		const borrowed = Dyn.downcastMut<number>(object, "u32");
		expect(borrowed).not.toBeNull();
		if (borrowed !== null) borrowed.v += 1;
		expect(object.data).toBe(42);
		expect(Dyn.downcastMut<string>(object, "String")).toBeNull();
	});

	it("tells a dyn Error's value apart by the identity it keeps with its layout", () => {
		const object = { data: 41, layout: { size: 4, align: 4, copy: true, freeze: true, dropFree: true, name: "u32", identity: "u32" }, vtable: {} };
		expect(Dyn.holdsError<number>(object.data, object.layout, "u32")).toBe(true);
		expect(Dyn.holdsError<string>(object.data, object.layout, "String")).toBe(false);
	});

	it("borrows a dyn Error's value-like value mutably, writing into the object", () => {
		const object = { data: 41, layout: { size: 4, align: 4, copy: true, freeze: true, dropFree: true, name: "u32", identity: "u32" }, vtable: {} };
		const borrowed = Dyn.downcastErrorMut<number>(object, "u32");
		expect(borrowed).not.toBeNull();
		if (borrowed !== null) borrowed.v += 1;
		expect(object.data).toBe(42);
		expect(Dyn.downcastErrorMut<string>(object, "String")).toBeNull();
	});

	it("lends the custom error of an io::Error as the object it holds, which a downcast changes in place", () => {
		let error: IoError = textError("InvalidData", "bad");
		const place = ref(() => error, (value: IoError) => { error = value; });
		expect(getMut(place)).not.toBeNull();
		expect(getMut(place)).toBe(getRef(error));
		let plain: IoError = fromKind("NotFound");
		expect(getMut(ref(() => plain, (value: IoError) => { plain = value; }))).toBeNull();
	});

	it("refuses to downcast an error whose type only an island knows", () => {
		const kept = { size: 4, align: 4, copy: true, freeze: true, dropFree: true, name: "u32", identity: null };
		expect(() => Dyn.holdsError(1, kept, "u32")).toThrow("whose type only the island knows");
		expect(() => Dyn.holdsError(1, undefined, "u32")).toThrow("without the layout of its value");
	});

	it("drops the value a trait object owns through its vtable, once per call", () => {
		const dropped: unknown[] = [];
		const owning = { data: "owned", layout: undefined, vtable: { [Dyn.DROP_GLUE]: (data: unknown) => dropped.push(data) } };
		Dyn.drop(owning);
		expect(dropped).toEqual(["owned"]);
	});

	it("drops nothing for a trait object made from a reference, or for another value", () => {
		expect(Dyn.drop({ data: 1, layout: undefined, vtable: {} })).toBeUndefined();
		expect(Dyn.drop({ data: 1, layout: undefined, vtable: { [Dyn.DROP_GLUE]: 3 } })).toBeUndefined();
		expect(Dyn.drop(null)).toBeUndefined();
		expect(Dyn.drop("text")).toBeUndefined();
	});

	it("drops a trait object behind its last shared pointer", () => {
		const dropped: unknown[] = [];
		const owning = {
			data: newRc("shared"),
			layout: undefined,
			vtable: { [Dyn.DROP_GLUE]: (data: unknown) => dropped.push(data) },
		};
		expect(Dyn.isWrappedRc(owning)).toBe(true);
		Dyn.dropWrappedRc(owning);
		expect(dropped).toEqual(["shared"]);
	});
});

describe("formatting", () => {
	it("stores renderers and counts directly and reuses default arguments", () => {
		const rendered = arg("text", (value, formatter) => writeStrFormatter(formatter, value));
		const counted = count(4);
		expect(rendered.kind).toBe("render");
		if (rendered.kind === "render") expect(typeof rendered.render).toBe("function");
		expect(counted).toEqual({ kind: "count", count: 4 });

		const args = [rendered];
		const composed = compose(["", ""], args, [placeholder()]);
		expect(composed.args).toBe(args);
		expect(format(composed)).toBe("text");
	});

	it("pads strings and sign-aware integral parts", () => {
		const text = new Formatter({ ...baseSpec, fill: ".", align: "center", width: 6, precision: 3 });
		padFormatter(text, "hello");
		expect(toStringFormatter(text)).toBe(".hel..");

		const integer = new Formatter({ ...baseSpec, sign: "+", alternate: true, zeroPad: true, width: 8 });
		I32.LowerHex.fmt(42, integer);
		expect(toStringFormatter(integer)).toBe("+0x0002a");
	});

	it("composes repeated, reordered, and dynamically-sized arguments", () => {
		const source = [arg("hello", (value, formatter) => padFormatter(formatter, value)), count(7), count(3)];
		const argumentsValue = compose(
			["<", "> <", "> <", ">"],
			source,
			[
				placeholder({ fill: ".", align: "center", width: { arg: 1 }, precision: { arg: 2 } }),
				placeholder({ align: "right", width: 7 }),
				placeholder({ align: "left", width: 7 }),
			],
		);
		expect(format(argumentsValue)).toBe("<..hel..> <  hello> <hello  >");
	});

	it("passes sign, alternate, zero-pad, and debug-hex specs to records", () => {
		const integerArguments = compose(
			["", " ", ""],
			[arg(42, I32.LowerHex.fmt), arg(-7, I32.Display.fmt)],
			[
				placeholder({ arg: 0, sign: "+", alternate: true, zeroPad: true, width: 8 }),
				placeholder({ arg: 1, zeroPad: true, width: 4 }),
			],
		);
		expect(format(integerArguments)).toBe("+0x0002a -007");

		const debugHex = compose(
			["", ""],
			[arg("ignored", (_value, formatter) => writeStrFormatter(formatter, debugHexFormatter(formatter) ?? "none"))],
			[placeholder({ debugHex: "upper" })],
		);
		expect(format(debugHex)).toBe("upper");
	});

	it("builds compact and PadAdapter-style pretty Debug output", () => {
		const compact = new Formatter();
		finishDebugStruct(fieldDebugStruct(fieldDebugStruct(debugStructFormatter(compact, "Point"), "x", 1, I32.Debug), "name", "a", Str.Debug));
		expect(toStringFormatter(compact)).toBe('Point { x: 1, name: "a" }');

		const pretty = new Formatter({ ...baseSpec, alternate: true });
		const innerDebug = {
			fmt: (values: readonly number[], formatter: Formatter) => finishDebugList(entriesDebugList(debugListFormatter(formatter), values, I32.Debug)),
		};
		finishDebugStruct(fieldDebugStruct(debugStructFormatter(pretty, "Outer"), "values", [1, 2], innerDebug));
		expect(toStringFormatter(pretty)).toBe("Outer {\n    values: [\n        1,\n        2,\n    ],\n}");
	});

	it("formats dynamic Debug values used by derived helpers", () => {
		const layout = { size: 4, align: 4, copy: true, freeze: true, dropFree: true, name: "i32", identity: UNREAD_IDENTITY };
		const dynamic: DynValue<{ readonly Debug: Debug<number> }> = { data: 9, layout, vtable: { Debug: I32.Debug } };
		const formatter = new Formatter();
		debugStructField1FinishFormatter(formatter, "Nine", "value", dynamic);
		expect(toStringFormatter(formatter)).toBe("Nine { value: 9 }");
		const forwarded = new Formatter();
		Dyn.Debug.fmt(dynamic, forwarded);
		expect(toStringFormatter(forwarded)).toBe("9");
	});

	it("formats a trait object behind a wrapper through its own vtable", () => {
		const held: DynValue<{ readonly Debug: Debug<number> }, { readonly held: unknown }> = {
			data: { held: 9 },
			layout: { size: 4, align: 4, copy: true, freeze: true, dropFree: true, name: "i32", identity: UNREAD_IDENTITY },
			vtable: { Debug: I32.Debug },
		};
		const record = Dyn.wrapped("Debug", (inner) => ({
			fmt: (wrapper: { readonly held: unknown }, formatter: Formatter) => inner.fmt(wrapper.held, formatter),
		}));
		const formatter = new Formatter();
		record.fmt(held, formatter);
		expect(toStringFormatter(formatter)).toBe("9");
	});

	it("matches assert_failed_inner panic messages", () => {
		const message = compose(["numbers differ: ", ""], [arg(3, I32.Display.fmt)], [placeholder()]);
		let actual = "";
		try {
			assertFailed("Eq", 1, 2, message, I32.Debug, I32.Debug);
		} catch (error: unknown) {
			if (error instanceof RustPanic) actual = error.message;
		}
		expect(actual).toBe("assertion `left == right` failed: numbers differ: 3\n  left: 1\n right: 2");

		let matchMessage = "";
		try {
			assertFailed("Match", "value", "Some(_)", null, Str.Debug, Str.Display);
		} catch (error: unknown) {
			if (error instanceof RustPanic) matchMessage = error.message;
		}
		expect(matchMessage).toBe('assertion `left matches right` failed\n  left: "value"\n right: Some(_)');
	});
});
