import { describe, expect, it } from "vitest";
import { at } from "../src/lang/location.ts";
import { Formatter, toString as toStringFormatter, writeStrFormatter } from "../src/fmt/fmt.ts";
import { panicArguments } from "../src/fmt/text.ts";
import { owning } from "../src/lang/closure.ts";
import { DROP_GLUE } from "../src/lang/dyn.ts";
import { LITERAL, panic } from "../src/lang/panic.ts";
import type { Debug } from "../src/lang/traits.ts";
import {
	AssertUnwindSafe,
	catchUnwind,
	DebugAssertUnwindSafe,
	DefaultAssertUnwindSafe,
	panicAny,
	resumeUnwind,
	type PayloadObject,
} from "../src/lang/unwind.ts";
import type { ResultType } from "../src/result/index.ts";
import type { SortLayout } from "../src/slice/sort/layout.ts";
import { RustString } from "../src/string/rust-string.ts";
import { atMainThreadEnd, endPanickedMainThread } from "../src/process/main-thread-end.ts";

const LITERAL_LAYOUT: SortLayout = { size: 16, align: 8, copy: true, freeze: true, dropFree: true, name: "&str", identity: null };
const FORMATTED_LAYOUT: SortLayout = { size: 24, align: 8, copy: false, freeze: true, dropFree: false, name: "alloc::string::String", identity: null };
const IDENTITIES = { literal: "a".repeat(32), formatted: "b".repeat(32), literalLayout: LITERAL_LAYOUT, formattedLayout: FORMATTED_LAYOUT };
/** Where the panics these tests begin are said to begin. */
const HERE = at("src/lib.rs", 1, 1);
const NUMBER = "c".repeat(32);
/** The layout of a `u32` payload, which the payload's object keeps. */
const NUMBER_LAYOUT: SortLayout = { size: 4, align: 4, copy: true, freeze: true, dropFree: true, name: "u32", identity: null };

function caught<R>(result: ResultType<R, PayloadObject>): PayloadObject {
	if (result.ok) throw new Error("the call returned where it should have panicked");
	return result.error;
}

describe("catch_unwind", () => {
	it("gives what the call gives", () => {
		expect(catchUnwind(() => 4, IDENTITIES)).toStrictEqual({ ok: true, value: 4 });
	});

	it("gives a literal message as a `&'static str` and a formatted one as a `String`", () => {
		const literal = caught(catchUnwind(() => panic("plain", LITERAL), IDENTITIES));
		expect(literal.data).toBe("plain");
		expect(literal.vtable.typeId).toBe(IDENTITIES.literal);
		const formatted = caught(catchUnwind(() => panic("formatted 3"), IDENTITIES));
		expect(formatted.vtable.typeId).toBe(IDENTITIES.formatted);
	});

	// `size_of_val` of the payload reads the layout of the text it holds, on the target.
	it("keeps the layout of a message's `&'static str` or `String` on the payload", () => {
		const literal = caught(catchUnwind(() => panic("plain", LITERAL), IDENTITIES));
		expect(literal.layout).toBe(LITERAL_LAYOUT);
		const formatted = caught(catchUnwind(() => panic("formatted 3"), IDENTITIES));
		expect(formatted.layout).toBe(FORMATTED_LAYOUT);
	});

	it("tells a template that formats nothing from one that does, as `Arguments::as_str` does", () => {
		const plain = caught(catchUnwind(() => panicArguments({ pieces: ["plain"], args: [] }), IDENTITIES));
		expect(plain.vtable.typeId).toBe(IDENTITIES.literal);
		const render = (formatter: Formatter) => writeStrFormatter(formatter, "3");
		const filled = caught(catchUnwind(
			() => panicArguments({ pieces: ["formatted ", ""], args: [{ kind: "render", render, spec: null }] }),
			IDENTITIES,
		));
		expect(filled.data).toBe("formatted 3");
		expect(filled.vtable.typeId).toBe(IDENTITIES.formatted);
	});

	it("drops what the closure owns as its call ends, however it ends", () => {
		const dropped: string[] = [];
		catchUnwind(owning(() => 1, () => dropped.push("returned")), IDENTITIES);
		catchUnwind(owning(() => panic("boom"), () => dropped.push("panicked")), IDENTITIES);
		expect(dropped).toEqual(["returned", "panicked"]);
	});

	it("lets what is not a panic pass", () => {
		expect(() => catchUnwind(() => { throw new Error("not Rust's"); }, IDENTITIES)).toThrow("not Rust's");
	});
});

describe("panic_any and resume_unwind", () => {
	it("carry the value, its identity and its glue, and a resumed payload is the same object", () => {
		const glue = (value: number) => value;
		const first = caught(catchUnwind(() => panicAny(7, NUMBER, IDENTITIES, HERE, NUMBER_LAYOUT, glue), IDENTITIES));
		expect(first.data).toBe(7);
		expect(first.vtable.typeId).toBe(NUMBER);
		expect(first.vtable.Any.typeId).toBe(NUMBER);
		expect(first.vtable[DROP_GLUE]).toBe(glue);
		expect(first.layout).toBe(NUMBER_LAYOUT);
		const second = caught(catchUnwind(() => resumeUnwind(first, IDENTITIES), IDENTITIES));
		expect(second).toBe(first);
	});

	it("report a value as `Box<dyn Any>` and text as itself", () => {
		const value = catchUnwind(() => panicAny(7, NUMBER, IDENTITIES, HERE, NUMBER_LAYOUT), IDENTITIES);
		expect(value.ok).toBe(false);
		expect(() => panicAny(7, NUMBER, IDENTITIES, HERE, NUMBER_LAYOUT)).toThrow("Box<dyn Any>");
		expect(() => panicAny("said", IDENTITIES.literal, IDENTITIES, HERE, NUMBER_LAYOUT)).toThrow("said");
	});

	it("report a `String` as its text, whether the program holds it as text or as an object", () => {
		expect(() => panicAny("held", IDENTITIES.formatted, IDENTITIES, HERE, FORMATTED_LAYOUT)).toThrow("held");
		const object = new RustString("an object", 9, 16);
		expect(() => panicAny(object, IDENTITIES.formatted, IDENTITIES, HERE, FORMATTED_LAYOUT)).toThrow("an object");
		expect(() => panicAny(object, NUMBER, IDENTITIES, HERE, FORMATTED_LAYOUT)).toThrow("Box<dyn Any>");
	});
});

describe("AssertUnwindSafe", () => {
	const NumberDebug: Debug<number> = { fmt: (value, formatter) => writeStrFormatter(formatter, String(value)) };

	it("is written as Rust writes it, and its default holds the default of what it holds", () => {
		const formatter = new Formatter();
		DebugAssertUnwindSafe(NumberDebug).fmt(new AssertUnwindSafe(9), formatter);
		expect(toStringFormatter(formatter)).toBe("AssertUnwindSafe(9)");
		expect(DefaultAssertUnwindSafe({ default: () => 0 }).default()[0]).toBe(0);
	});
});

describe("a panic that ends the main thread", () => {
	it("drops its payload, then the main thread's values", () => {
		const ended: string[] = [];
		atMainThreadEnd(() => {
			ended.push("thread local");
		});
		try {
			panicAny(8, NUMBER, IDENTITIES, HERE, NUMBER_LAYOUT, (value: number) => ended.push(`payload ${String(value)}`));
		} catch (error: unknown) {
			endPanickedMainThread(error);
		}
		expect(ended).toEqual(["payload 8", "thread local"]);
	});
});
