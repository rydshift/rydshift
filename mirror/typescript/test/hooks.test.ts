import { describe, expect, it } from "vitest";
import { at, DebugLocation, DisplayLocation } from "../src/lang/location.ts";
import { LITERAL, panic, type PanicHookInfo, RustPanic, setHook, takeHook } from "../src/lang/panic.ts";
import { catchUnwind, hookLocation, hookPayloadAsStr } from "../src/lang/unwind.ts";
import { Formatter, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import type { Debug } from "../src/lang/traits.ts";

const IDENTITIES = {
	literal: "str",
	formatted: "String",
	literalLayout: { size: 16, align: 8, copy: true, freeze: true, dropFree: true, name: "&str", identity: null },
	formattedLayout: { size: 24, align: 8, copy: false, freeze: true, dropFree: false, name: "alloc::string::String", identity: null },
};

function rendered<T>(value: T, record: Debug<T>): string {
	const formatter = new Formatter();
	record.fmt(value, formatter);
	return toStringFormatter(formatter);
}

describe("panic hooks", () => {
	it("hands a hook the panic's message and location as the panic begins", () => {
		const seen: string[] = [];
		const previous = takeHook();
		setHook((info: PanicHookInfo) => {
			const location = hookLocation(info);
			const text = hookPayloadAsStr(info, IDENTITIES);
			seen.push(`${text === null ? "?" : String(text)} at ${location === null ? "?" : rendered(location, DisplayLocation)}`);
			return undefined;
		});
		const caught = catchUnwind(() => panic("boom", LITERAL, "report", at("src/lib.rs", 4, 9)), IDENTITIES);
		setHook(previous);
		expect(caught.ok).toBe(false);
		expect(seen).toEqual(["boom at src/lib.rs:4:9"]);
	});

	it("runs no hook for a panic resumed, which the hook saw as it began", () => {
		const seen: string[] = [];
		setHook(() => {
			seen.push("hooked");
			return undefined;
		});
		expect(() => panic("again", LITERAL, "silent")).toThrow(RustPanic);
		takeHook();
		expect(seen).toEqual([]);
	});

	it("gives back the default hook once taken, leaving it installed", () => {
		const custom = () => undefined;
		setHook(custom);
		expect(takeHook()).toBe(custom);
		expect(takeHook()).not.toBe(custom);
	});
});

describe("Location", () => {
	it("writes Rust's Display and Debug", () => {
		const location = at("src/main.rs", 12, 5);
		expect(rendered(location, DisplayLocation)).toBe("src/main.rs:12:5");
		expect(rendered(location, DebugLocation)).toBe('Location { file: "src/main.rs", line: 12, column: 5 }');
	});
});
